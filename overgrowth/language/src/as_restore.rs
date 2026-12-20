//! Altered Rust implementation of AngelScript 2.32 as_restore.cpp.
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
const AS_C_READER_MODULE: usize = 0;
const AS_C_READER_STREAM: usize = 8;
const AS_C_READER_ENGINE: usize = 16;
const AS_C_READER_USED_TYPE_IDS: usize = 32;
const AS_C_READER_USED_TYPES: usize = 64;
const AS_C_READER_USED_FUNCTIONS: usize = 96;
const AS_C_READER_USED_GLOBAL_PROPERTIES: usize = 128;
const AS_C_READER_USED_STRING_CONSTANTS: usize = 160;
const AS_C_READER_SAVED_FUNCTIONS: usize = 192;
const AS_C_READER_SAVED_DATA_TYPES: usize = 224;
const AS_C_READER_SAVED_STRINGS: usize = 256;
const AS_C_READER_ADJUST_BY_POS: usize = 288;
const AS_C_READER_ADJUST_NEGATIVE_STACK_BY_POS: usize = 320;
const AS_C_READER_USED_OBJECT_PROPERTIES: usize = 352;
const AS_C_READER_EXISTING_SHARED: usize = 384;
const AS_C_READER_DONT_TRANSLATE: usize = 448;
const AS_C_READER_LIST_ADJUSTERS: usize = 512;
const AS_C_READER_ERROR: usize = 25;
const AS_C_READER_BYTES_READ: usize = 28;
const AS_C_MODULE_SCRIPT_FUNCTIONS: usize = 96;
const AS_C_SCRIPT_FUNCTION_SCRIPT_DATA: usize = 320;
const SCRIPT_FUNCTION_DATA_BYTE_CODE: usize = 0;
const AS_C_MODULE_SCRIPT_GLOBALS: usize = 344;
const AS_C_SCRIPT_ENGINE_EP: usize = 5592;
const INIT_GLOBAL_VARS_AFTER_BUILD: usize = 12;
const AS_C_READER_NO_DEBUG_INFO: usize = 24;
const AS_C_SCRIPT_ENGINE_STRING_FACTORY: usize = 1576;
const AS_C_SCRIPT_ENGINE_DEFER_VALIDATION_OF_TEMPLATE_TYPES: usize = 2176;
const AS_C_MODULE_ENUM_TYPES: usize = 536;
const AS_C_SCRIPT_ENGINE_SHARED_SCRIPT_TYPES: usize = 4240;
const AS_C_TYPE_INFO_NAME: usize = 8;
const AS_C_TYPE_INFO_NAME_SPACE: usize = 32;
const AS_C_TYPE_INFO_FLAGS: usize = 48;
const AS_C_TYPE_INFO_MODULE: usize = 72;
const AS_C_MODULE_EXTERNAL_TYPES: usize = 632;
const AS_C_MODULE_CLASS_TYPES: usize = 504;
const AS_C_MODULE_FUNC_DEFS: usize = 600;
const AS_C_SCRIPT_FUNCTION_MODULE: usize = 32;
const AS_C_SCRIPT_FUNCTION_FUNCDEF_TYPE: usize = 288;
const AS_C_SCRIPT_ENGINE_FUNC_DEFS: usize = 4304;
const AS_C_FUNCDEF_TYPE_FUNCDEF: usize = 120;
const AS_C_FUNCDEF_TYPE_PARENT_CLASS: usize = 128;
const AS_C_OBJECT_TYPE_CHILD_FUNC_DEFS: usize = 288;
const AS_C_SCRIPT_FUNCTION_NAME: usize = 72;
const AS_C_MODULE_TYPE_DEFS: usize = 568;
const DISALLOW_GLOBAL_VARS: usize = 34;
const AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS: usize = 1928;
const AS_C_MODULE_EXTERNAL_FUNCTIONS: usize = 664;
const AS_C_SCRIPT_FUNCTION_ID: usize = 268;
const AS_C_MODULE_GLOBAL_FUNCTIONS: usize = 128;
const AS_C_MODULE_BIND_INFORMATIONS: usize = 280;
const S_BIND_INFO_IMPORTED_FUNCTION_SIGNATURE: usize = 0;
const AS_C_SCRIPT_ENGINE_FREE_IMPORTED_FUNCTION_IDXS: usize = 2056;
const AS_C_SCRIPT_ENGINE_IMPORTED_FUNCTIONS: usize = 2024;
const S_BIND_INFO_IMPORT_FROM_MODULE: usize = 8;
const S_BIND_INFO_BOUND_FUNCTION_ID: usize = 32;
const AS_C_OBJECT_TYPE_BEH: usize = 320;
const AS_S_TYPE_BEHAVIOUR_TEMPLATE_CALLBACK: usize = 36;
const AS_C_SCRIPT_FUNCTION_SYS_FUNC_INTF: usize = 336;
const AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES: usize = 448;
const AS_C_SCRIPT_FUNCTION_FUNC_TYPE: usize = 272;
const AS_C_SCRIPT_FUNCTION_OBJECT_TYPE: usize = 256;
const AS_C_SCRIPT_FUNCTION_NAME_SPACE: usize = 280;
const AS_S_TYPE_BEHAVIOUR_CONSTRUCTORS: usize = 96;
const AS_C_SCRIPT_FUNCTION_RETURN_TYPE: usize = 96;
const AS_S_TYPE_BEHAVIOUR_FACTORIES: usize = 64;
const AS_S_TYPE_BEHAVIOUR_LIST_FACTORY: usize = 4;
const AS_S_TYPE_BEHAVIOUR_DESTRUCT: usize = 20;
const AS_C_SCRIPT_ENGINE_REGISTERED_GLOBAL_FUNCS: usize = 1360;
const AS_C_SCRIPT_ENGINE_NAME_SPACES: usize = 5256;
const AS_C_OBJECT_TYPE_METHODS: usize = 152;
const AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES: usize = 120;
const AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS: usize = 184;
const AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS: usize = 216;
const AS_C_SCRIPT_FUNCTION_DONT_CLEAN_UP_ON_EXCEPTION: usize = 328;
const AS_C_SCRIPT_ENGINE_GC: usize = 4432;
const AS_C_SCRIPT_ENGINE_FUNCTION_BEHAVIOURS: usize = 624;
const SCRIPT_FUNCTION_DATA_VARIABLE_SPACE: usize = 32;
const SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_POS: usize = 72;
const SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_TYPES: usize = 40;
const SCRIPT_FUNCTION_DATA_OBJ_VARIABLES_ON_HEAP: usize = 104;
const SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_INFO: usize = 112;
const AS_S_OBJECT_VARIABLE_INFO_PROGRAM_POS: usize = 0;
const AS_S_OBJECT_VARIABLE_INFO_VARIABLE_OFFSET: usize = 4;
const AS_S_OBJECT_VARIABLE_INFO_OPTION: usize = 8;
const SCRIPT_FUNCTION_DATA_LINE_NUMBERS: usize = 192;
const SCRIPT_FUNCTION_DATA_SECTION_IDXS: usize = 232;
const SCRIPT_FUNCTION_DATA_VARIABLES: usize = 160;
const AS_S_SCRIPT_VARIABLE_DECLARED_AT_PROGRAM_POS: usize = 52;
const AS_S_SCRIPT_VARIABLE_STACK_OFFSET: usize = 48;
const AS_S_SCRIPT_VARIABLE_NAME: usize = 0;
const AS_S_SCRIPT_VARIABLE_TYPE: usize = 24;
const SCRIPT_FUNCTION_DATA_SCRIPT_SECTION_IDX: usize = 224;
const SCRIPT_FUNCTION_DATA_DECLARED_AT: usize = 228;
const AS_C_SCRIPT_FUNCTION_PARAMETER_NAMES: usize = 152;
const AS_C_SCRIPT_FUNCTION_VF_TABLE_IDX: usize = 332;
const AS_C_TYPE_INFO_SIZE: usize = 40;
const AS_C_SCRIPT_ENGINE_SCRIPT_TYPE_BEHAVIOURS: usize = 136;
const AS_S_TYPE_BEHAVIOUR_CONSTRUCT: usize = 12;
const AS_S_TYPE_BEHAVIOUR_FACTORY: usize = 0;
const AS_S_TYPE_BEHAVIOUR_ADDREF: usize = 28;
const AS_S_TYPE_BEHAVIOUR_RELEASE: usize = 32;
const AS_S_TYPE_BEHAVIOUR_GC_ENUM_REFERENCES: usize = 52;
const AS_S_TYPE_BEHAVIOUR_GC_GET_FLAG: usize = 48;
const AS_S_TYPE_BEHAVIOUR_GC_GET_REF_COUNT: usize = 40;
const AS_S_TYPE_BEHAVIOUR_GC_RELEASE_ALL_REFERENCES: usize = 56;
const AS_S_TYPE_BEHAVIOUR_GC_SET_FLAG: usize = 44;
const AS_S_TYPE_BEHAVIOUR_COPY: usize = 24;
const AS_S_TYPE_BEHAVIOUR_GET_WEAK_REF_FLAG: usize = 60;
const AS_C_ENUM_TYPE_ENUM_VALUES: usize = 120;
const AS_S_ENUM_VALUE_NAME: usize = 0;
const AS_S_ENUM_VALUE_VALUE: usize = 24;
const AS_C_TYPEDEF_TYPE_ALIAS_FOR_TYPE: usize = 120;
const AS_C_OBJECT_TYPE_DERIVED_FROM: usize = 248;
const AS_C_OBJECT_TYPE_INTERFACES: usize = 184;
const AS_C_OBJECT_TYPE_INTERFACE_VFT_OFFSETS: usize = 216;
const AS_C_OBJECT_TYPE_VIRTUAL_FUNCTION_TABLE: usize = 256;
const AS_C_SCRIPT_ENGINE_TEMPLATE_SUB_TYPES: usize = 1704;
const AS_C_SCRIPT_ENGINE_REGISTERED_GLOBAL_PROPS: usize = 1208;
const AS_C_GLOBAL_PROPERTY_TYPE: usize = 24;
const AS_C_OBJECT_TYPE_PROPERTIES: usize = 120;
const AS_C_OBJECT_PROPERTY_NAME: usize = 0;
const S_OBJ_PROP_OBJ_TYPE: usize = 0;
const S_OBJ_PROP_PROP: usize = 8;
const AS_C_OBJECT_PROPERTY_BYTE_OFFSET: usize = 48;
const AS_C_OBJECT_PROPERTY_COMPOSITE_OFFSET: usize = 56;
const AS_C_OBJECT_PROPERTY_IS_COMPOSITE_INDIRECT: usize = 60;
const S_LIST_ADJUSTER_STACK: usize = 0;
const S_LIST_ADJUSTER_READER: usize = 32;
const S_LIST_ADJUSTER_ALLOC_MEM_BC: usize = 40;
const S_LIST_ADJUSTER_MAX_OFFSET: usize = 48;
const S_LIST_ADJUSTER_PATTERN_TYPE: usize = 56;
const S_LIST_ADJUSTER_REPEAT_COUNT: usize = 64;
const S_LIST_ADJUSTER_LAST_OFFSET: usize = 68;
const S_LIST_ADJUSTER_NEXT_OFFSET: usize = 72;
const S_LIST_ADJUSTER_NEXT_TYPE_ID: usize = 88;
const AS_C_TYPE_INFO_ENGINE: usize = 64;
const AS_C_SCRIPT_FUNCTION_LIST_PATTERN: usize = 312;
const AS_S_LIST_PATTERN_NODE_NEXT: usize = 16;
const S_LIST_ADJUSTER_PATTERN_NODE: usize = 80;
const S_LIST_ADJUSTER_LAST_ADJUSTED_OFFSET: usize = 76;
const AS_S_LIST_PATTERN_NODE_TYPE: usize = 8;
const AS_S_LIST_PATTERN_DATA_TYPE_NODE_DATA_TYPE: usize = 24;
const S_INFO_REPEAT_COUNT: usize = 0;
const S_INFO_START_NODE: usize = 8;
const SCRIPT_FUNCTION_DATA_STACK_NEEDED: usize = 144;
const AS_C_WRITER_MODULE: usize = 0;
const AS_C_WRITER_STREAM: usize = 8;
const AS_C_WRITER_ENGINE: usize = 16;
const AS_C_WRITER_STRIP_DEBUG_INFO: usize = 24;
const AS_C_WRITER_ERROR: usize = 25;
const AS_C_WRITER_BYTES_WRITTEN: usize = 28;
const AS_C_WRITER_USED_TYPE_IDS: usize = 32;
const AS_C_WRITER_USED_TYPES: usize = 64;
const AS_C_WRITER_USED_FUNCTIONS: usize = 96;
const AS_C_WRITER_USED_GLOBAL_PROPERTIES: usize = 128;
const AS_C_WRITER_USED_STRING_CONSTANTS: usize = 160;
const AS_C_WRITER_STRING_TO_INDEX_MAP: usize = 192;
const AS_C_WRITER_SAVED_FUNCTIONS: usize = 256;
const AS_C_WRITER_SAVED_DATA_TYPES: usize = 288;
const AS_C_WRITER_SAVED_STRINGS: usize = 320;
const AS_C_WRITER_STRING_TO_ID_MAP: usize = 352;
const AS_C_WRITER_ADJUST_STACK_BY_POS: usize = 432;
const AS_C_WRITER_ADJUST_NEGATIVE_STACK_BY_POS: usize = 464;
const AS_C_WRITER_BYTECODE_NBR_BY_POS: usize = 496;
const AS_C_WRITER_USED_OBJECT_PROPERTIES: usize = 528;
const AS_C_WRITER_LIST_ADJUSTERS: usize = 560;
const AS_S_MAP_NODE_VALUE: usize = 40;
const AS_S_NAME_SPACE_NAME: usize = 0;
const AS_C_SCRIPT_ENGINE_SCRIPT_SECTION_NAMES: usize = 4336;
const AS_S_MAP_NODE_VALUE_2: usize = 56;
const AS_C_GLOBAL_PROPERTY_NAME: usize = 0;
const AS_C_GLOBAL_PROPERTY_NAME_SPACE: usize = 56;
const AS_C_OBJECT_PROPERTY_TYPE: usize = 24;
const AS_C_OBJECT_PROPERTY_IS_PRIVATE: usize = 61;
const AS_C_OBJECT_PROPERTY_IS_PROTECTED: usize = 62;
const AS_C_OBJECT_PROPERTY_IS_INHERITED: usize = 63;
const AS_C_SCRIPT_ENGINE_VAR_ADDRESS_MAP: usize = 1864;
const S_LIST_ADJUSTER_PATTERN_TYPE_2: usize = 32;
const S_LIST_ADJUSTER_STACK_2: usize = 0;
const S_LIST_ADJUSTER_REPEAT_COUNT_2: usize = 40;
const S_LIST_ADJUSTER_ENTRIES: usize = 56;
const S_LIST_ADJUSTER_LAST_OFFSET_2: usize = 60;
const S_LIST_ADJUSTER_NEXT_OFFSET_2: usize = 64;
const S_LIST_ADJUSTER_NEXT_TYPE_ID_2: usize = 68;
const S_LIST_ADJUSTER_PATTERN_NODE_2: usize = 48;
const S_INFO_REPEAT_COUNT_2: usize = 0;
const S_INFO_START_NODE_2: usize = 8;
const AS_C_GLOBAL_PROPERTY_REAL_ADDRESS: usize = 64;
const S_OBJ_PROP_OBJ_TYPE_2: usize = 0;
const S_OBJ_PROP_PROP_2: usize = 8;
const AS_MSGTYPE_ERROR: u32 = 0u32;
const AS_ERROR: i32 = -1i32;
const AS_OUT_OF_MEMORY: i32 = -27i32;
const AS_OBJ_ENUM: u32 = 67108864u32;
const AS_OBJ_TEMPLATE: u32 = 64u32;
const AS_OBJ_GC: u32 = 4u32;
const AS_FUNC_SCRIPT: i32 = 1i32;
const AS_SUCCESS: i32 = 0i32;
const AS_FUNC_DUMMY: i32 = -1i32;
const AS_FUNC_IMPORTED: i32 = 5i32;
const AS_FUNC_FUNCDEF: i32 = 4i32;
const AS_OBJ_INIT: u32 = 1u32;
const AS_OBJ_UNINIT: u32 = 0u32;
const AS_BLOCK_BEGIN: u32 = 2u32;
const AS_BLOCK_END: u32 = 3u32;
const AS_FUNC_VIRTUAL: i32 = 3i32;
const AS_FUNC_INTERFACE: i32 = 2i32;
const AS_OBJ_FUNCDEF: u32 = 16777216u32;
const AS_OBJ_REF: u32 = 1u32;
const AS_OBJ_VALUE: u32 = 2u32;
const AS_OBJ_SCRIPT_OBJECT: u32 = 2097152u32;
const AS_OBJ_SHARED: u32 = 4194304u32;
const AS_OBJ_TYPEDEF: u32 = 268435456u32;
const AS_TM_INREF: u32 = 1u32;
const TT_IDENTIFIER: u32 = 5u32;
const AS_BCTYPE_NO_ARG: u32 = 1u32;
const AS_BCTYPE_W_ARG: u32 = 2u32;
const AS_BCTYPE_W_W_ARG: u32 = 3u32;
const AS_BCTYPE_R_W_ARG: u32 = 11u32;
const AS_BCTYPE_R_W_DW_ARG: u32 = 5u32;
const AS_BCTYPE_W_W_DW_ARG: u32 = 12u32;
const AS_BCTYPE_W_DW_ARG: u32 = 18u32;
const AS_BCTYPE_DW_ARG: u32 = 4u32;
const AS_BCTYPE_DW_DW_ARG: u32 = 7u32;
const AS_BCTYPE_W_W_R_W_R_W_ARG: u32 = 8u32;
const AS_BCTYPE_W_W_R_W_ARG: u32 = 10u32;
const AS_BCTYPE_R_W_R_W_ARG: u32 = 14u32;
const AS_BCTYPE_W_W_W_ARG: u32 = 15u32;
const AS_BCTYPE_W_W_R_W_DW_ARG: u32 = 13u32;
const AS_BCTYPE_R_W_W_DW_ARG: u32 = 19u32;
const AS_BCTYPE_QW_ARG: u32 = 6u32;
const AS_BCTYPE_QW_DW_ARG: u32 = 16u32;
const AS_BCTYPE_R_W_QW_ARG: u32 = 17u32;
const AS_BCTYPE_W_W_QW_ARG: u32 = 9u32;
const AS_BCTYPE_R_W_DW_DW_ARG: u32 = 20u32;
const AS_BC_REFCPY: u32 = 69u32;
const AS_BC_REF_CPY_V: u32 = 186u32;
const AS_BC_OBJTYPE: u32 = 75u32;
const AS_BC_TYPEID: u32 = 76u32;
const AS_BC_CAST: u32 = 144u32;
const AS_BC_ADD_SI: u32 = 79u32;
const AS_BC_LOAD_THIS_R: u32 = 178u32;
const AS_BC_LOAD_R_OBJ_R: u32 = 184u32;
const AS_BC_LOAD_V_OBJ_R: u32 = 185u32;
const AS_OBJ_LIST_PATTERN: u32 = 33554432u32;
const AS_BC_COPY: u32 = 46u32;
const AS_TYPEID_OBJHANDLE: u32 = 1073741824u32;
const AS_BC_RET: u32 = 10u32;
const AS_BC_CALL: u32 = 9u32;
const AS_BC_CALLINTF: u32 = 139u32;
const AS_BC_CALLSYS: u32 = 61u32;
const AS_BC_THISCALL1: u32 = 200u32;
const AS_BC_FUNC_PTR: u32 = 177u32;
const AS_BC_ALLOC: u32 = 64u32;
const AS_BC_STR: u32 = 60u32;
const AS_BC_CALLBND: u32 = 62u32;
const AS_BC_PGA: u32 = 98u32;
const AS_BC_PSH_G_PTR: u32 = 1u32;
const AS_BC_LDG: u32 = 96u32;
const AS_BC_PSH_G4: u32 = 7u32;
const AS_BC_LD_G_RD_R4: u32 = 8u32;
const AS_BC_CPY_GTO_V4: u32 = 87u32;
const AS_BC_CPY_VTO_G4: u32 = 84u32;
const AS_BC_SET_G4: u32 = 136u32;
const AS_BC_JMP: u32 = 11u32;
const AS_BC_JZ: u32 = 12u32;
const AS_BC_JNZ: u32 = 13u32;
const AS_BC_J_LOW_Z: u32 = 187u32;
const AS_BC_J_LOW_NZ: u32 = 188u32;
const AS_BC_JS: u32 = 14u32;
const AS_BC_JNS: u32 = 15u32;
const AS_BC_JP: u32 = 16u32;
const AS_BC_JNP: u32 = 17u32;
const AS_BC_ALLOC_MEM: u32 = 189u32;
const AS_BC_FREE: u32 = 65u32;
const AS_BC_SET_LIST_SIZE: u32 = 190u32;
const AS_BC_PSH_LIST_ELMNT: u32 = 191u32;
const AS_BC_SET_LIST_TYPE: u32 = 192u32;
const AS_BC_GETREF: u32 = 72u32;
const AS_BC_GETOBJ: u32 = 68u32;
const AS_BC_GETOBJREF: u32 = 71u32;
const AS_BC_CHK_NULL_S: u32 = 173u32;
const AS_LPT_REPEAT: u32 = 0u32;
const AS_LPT_REPEAT_SAME: u32 = 1u32;
const AS_LPT_TYPE: u32 = 4u32;
const TT_QUESTION: u32 = 59u32;
const AS_LPT_START: u32 = 2u32;
const AS_LPT_END: u32 = 3u32;
const AS_BC_CALL_PTR: u32 = 176u32;
const AS_BC_JMPP: u32 = 57u32;
const AS_TM_NONE: u32 = 0u32;
const AS_OBJ_TEMPLATE_SUBTYPE: u32 = 134217728u32;
const AS_BC_JIT_ENTRY: u32 = 175u32;
const AS_BC_RDS_PTR: u32 = 49u32;
mod ffi {
    use super::Ptr;
    unsafe extern "C" {
        #[link_name = "_ZN13asCObjectTypeC1EP15asCScriptEngine"]
        pub(super) fn init_as_c_object_type(object: Ptr, a0: Ptr);
        #[link_name = "_ZN17asCScriptFunctionC1EP15asCScriptEngineP9asCModule11asEFuncType"]
        pub(super) fn init_as_c_script_function(object: Ptr, a0: Ptr, a1: Ptr, a2: i32);
        #[link_name = "_ZN19asCGarbageCollector19AddScriptObjectToGCEPvP13asCObjectType"]
        pub(super) fn as_c_garbage_collector_add_script_object_to_gc(
            object: Ptr,
            a0: Ptr,
            a1: Ptr,
        ) -> i32;
        #[link_name = "_ZN14asCFuncdefTypeC1EP15asCScriptEngineP17asCScriptFunction"]
        pub(super) fn init_as_c_funcdef_type(object: Ptr, a0: Ptr, a1: Ptr);
    }
}
// asCReader::asCReader
#[unsafe(export_name = "_ZN9asCReaderC1EP9asCModuleP15asIBinaryStreamP15asCScriptEngine")]
pub(crate) unsafe extern "C" fn initialize_as_c_reader_as_c_reader(
    this: Ptr,
    mut module: Ptr,
    mut stream: Ptr,
    mut engine: Ptr,
) {
    unsafe {
        *this.add(AS_C_READER_MODULE).cast::<Ptr>() = module;
        *this.add(AS_C_READER_STREAM).cast::<Ptr>() = stream;
        *this.add(AS_C_READER_ENGINE).cast::<Ptr>() = engine;
        array::init(this.add(AS_C_READER_USED_TYPE_IDS));
        array::init(this.add(AS_C_READER_USED_TYPES));
        array::init(this.add(AS_C_READER_USED_FUNCTIONS));
        array::init(this.add(AS_C_READER_USED_GLOBAL_PROPERTIES));
        array::init(this.add(AS_C_READER_USED_STRING_CONSTANTS));
        array::init(this.add(AS_C_READER_SAVED_FUNCTIONS));
        array::init(this.add(AS_C_READER_SAVED_DATA_TYPES));
        array::init(this.add(AS_C_READER_SAVED_STRINGS));
        array::init(this.add(AS_C_READER_ADJUST_BY_POS));
        array::init(this.add(AS_C_READER_ADJUST_NEGATIVE_STACK_BY_POS));
        array::init(this.add(AS_C_READER_USED_OBJECT_PROPERTIES));
        super::map::Map::<Ptr, bool>::init(this.add(AS_C_READER_EXISTING_SHARED));
        super::map::Map::<Ptr, bool>::init(this.add(AS_C_READER_DONT_TRANSLATE));
        array::init(this.add(AS_C_READER_LIST_ADJUSTERS));
        *this.add(AS_C_READER_ERROR).cast::<bool>() = false;
        *this.add(AS_C_READER_BYTES_READ).cast::<u32>() = (0i32 as u32);
    }
}
#[unsafe(export_name = "_ZN9asCReaderC2EP9asCModuleP15asIBinaryStreamP15asCScriptEngine")]
unsafe extern "C" fn base_initialize_as_c_reader_as_c_reader(
    this: Ptr,
    mut module: Ptr,
    mut stream: Ptr,
    mut engine: Ptr,
) {
    unsafe { initialize_as_c_reader_as_c_reader(this, module, stream, engine) }
}

// asCReader::ReadData
#[unsafe(export_name = "_ZN9asCReader8ReadDataEPvj")]
pub(crate) unsafe extern "C" fn as_c_reader_read_data(
    this: Ptr,
    mut data: Ptr,
    mut size: u32,
) -> i32 {
    unsafe {
        let mut ret: i32 = 0i32;
        {
            let mut n: i32 = (size.wrapping_sub(1i32 as u32) as i32);
            while ((ret >= 0i32) && (n >= 0i32)) {
                {
                    ret = super::dispatch::i_binary_stream_read(
                        *this.add(AS_C_READER_STREAM).cast::<Ptr>(),
                        data.wrapping_offset(n as isize),
                        (1i32 as u32),
                    );
                }
                n = n.wrapping_sub(1i32);
            }
        }
        if (ret < 0i32) {
            self::as_c_reader_error(this, c_text(c"Unexpected end of file"));
        }
        {
            let place = this.add(AS_C_READER_BYTES_READ);
            *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(size);
        };
        ret
    }
}

// asCReader::Read
#[unsafe(export_name = "_ZN9asCReader4ReadEPb")]
pub(crate) unsafe extern "C" fn as_c_reader_read(
    this: Ptr,
    mut was_debug_info_stripped: Ptr,
) -> i32 {
    unsafe {
        // Before starting the load, make sure that
        // any existing resources have been freed
        super::as_module::as_c_module_internal_reset(*this.add(AS_C_READER_MODULE).cast::<Ptr>());
        // Call the inner method to do the actual loading
        let mut r: i32 = self::as_c_reader_read_inner(this);
        if (r < 0i32) {
            // Make sure none of the loaded functions attempt to release
            // references that have not yet been increased
            let mut i: u32 = 0u32;
            {
                i = (0i32 as u32);
                while (i < array::get_length(
                    (*this.add(AS_C_READER_MODULE).cast::<Ptr>()).add(AS_C_MODULE_SCRIPT_FUNCTIONS),
                )) {
                    {
                        if (!(super::map::Map::<Ptr, bool>::find(
                            this.add(AS_C_READER_DONT_TRANSLATE),
                            null_mut::<u8>(),
                            array::Array::<Ptr>::at(
                                (*this.add(AS_C_READER_MODULE).cast::<Ptr>())
                                    .add(AS_C_MODULE_SCRIPT_FUNCTIONS),
                                i,
                            ),
                        ))) {
                            if (!(*((*(array::Array::<Ptr>::at(
                                (*this.add(AS_C_READER_MODULE).cast::<Ptr>())
                                    .add(AS_C_MODULE_SCRIPT_FUNCTIONS),
                                i,
                            ))
                            .cast::<Ptr>())
                            .add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA))
                            .cast::<Ptr>())
                            .is_null())
                            {
                                array::Array::<u32>::set_length(
                                    (*((*(array::Array::<Ptr>::at(
                                        (*this.add(AS_C_READER_MODULE).cast::<Ptr>())
                                            .add(AS_C_MODULE_SCRIPT_FUNCTIONS),
                                        i,
                                    ))
                                    .cast::<Ptr>())
                                    .add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA))
                                    .cast::<Ptr>())
                                    .add(SCRIPT_FUNCTION_DATA_BYTE_CODE),
                                    (0i32 as u32),
                                );
                            }
                        }
                    }
                    i = i.wrapping_add(1u32);
                }
            }
            let mut it_storage = std::pin::pin!(Storage::<16>::new(None));
            let it = it_storage.create(|dst| {
                super::symbols::list(
                    dst,
                    (*this.add(AS_C_READER_MODULE).cast::<Ptr>()).add(AS_C_MODULE_SCRIPT_GLOBALS),
                );
            });
            while super::symbols::valid(it) {
                {
                    if (!(super::as_globalproperty::as_c_global_property_get_init_func(
                        super::symbols::current(it),
                    ))
                    .is_null())
                    {
                        if (!(*((super::as_globalproperty::as_c_global_property_get_init_func(
                            super::symbols::current(it),
                        ))
                        .add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA))
                        .cast::<Ptr>())
                        .is_null())
                        {
                            array::Array::<u32>::set_length(
                                (*((super::as_globalproperty::as_c_global_property_get_init_func(
                                    super::symbols::current(it),
                                ))
                                .add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA))
                                .cast::<Ptr>())
                                .add(SCRIPT_FUNCTION_DATA_BYTE_CODE),
                                (0i32 as u32),
                            );
                        }
                    }
                }
                super::symbols::next(it, 0i32);
            }
            super::as_module::as_c_module_internal_reset(
                *this.add(AS_C_READER_MODULE).cast::<Ptr>(),
            );
        } else {
            // Init system functions properly
            super::as_scriptengine::as_c_script_engine_prepare_engine(
                *this.add(AS_C_READER_ENGINE).cast::<Ptr>(),
            );
            // Initialize the global variables (unless requested not to)
            if (*(((*this.add(AS_C_READER_ENGINE).cast::<Ptr>()).add(AS_C_SCRIPT_ENGINE_EP))
                .add(INIT_GLOBAL_VARS_AFTER_BUILD))
            .cast::<bool>())
            {
                r = super::dispatch::c_module_reset_global_vars(
                    *this.add(AS_C_READER_MODULE).cast::<Ptr>(),
                    null_mut::<u8>(),
                );
            }
            if (!was_debug_info_stripped.is_null()) {
                *was_debug_info_stripped.cast::<bool>() =
                    *this.add(AS_C_READER_NO_DEBUG_INFO).cast::<bool>();
            }
        }
        // Clean up the loaded string constants
        {
            let mut n: u32 = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_READER_USED_STRING_CONSTANTS))) {
                {
                    super::dispatch::i_string_factory_release_string_constant(
                        *((*this.add(AS_C_READER_ENGINE).cast::<Ptr>())
                            .add(AS_C_SCRIPT_ENGINE_STRING_FACTORY))
                        .cast::<Ptr>(),
                        *(array::Array::<Ptr>::at(this.add(AS_C_READER_USED_STRING_CONSTANTS), n))
                            .cast::<Ptr>(),
                    );
                }
                n = n.wrapping_add(1u32);
            }
        }
        array::Array::<Ptr>::set_length(this.add(AS_C_READER_USED_STRING_CONSTANTS), (0i32 as u32));
        r
    }
}

// asCReader::Error
#[unsafe(export_name = "_ZN9asCReader5ErrorEPKc")]
pub(crate) unsafe extern "C" fn as_c_reader_error(this: Ptr, mut msg: Ptr) -> i32 {
    unsafe {
        // Don't write if it has already been reported an error earlier
        if (!(*this.add(AS_C_READER_ERROR).cast::<bool>())) {
            let mut str_value_storage =
                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
            let str_value = str_value_storage.create(|dst| {
                super::as_string::init(dst);
            });
            super::as_string::format_unsigned(
                str_value,
                msg,
                *this.add(AS_C_READER_BYTES_READ).cast::<u32>(),
            );
            super::dispatch::c_script_engine_write_message(
                *this.add(AS_C_READER_ENGINE).cast::<Ptr>(),
                c_text(c""),
                0i32,
                0i32,
                AS_MSGTYPE_ERROR,
                super::as_string::address(str_value),
            );
            *this.add(AS_C_READER_ERROR).cast::<bool>() = true;
        }
        AS_ERROR
    }
}

// asCReader::ReadInner
#[unsafe(export_name = "_ZN9asCReader9ReadInnerEv")]
pub(crate) unsafe extern "C" fn as_c_reader_read_inner(this: Ptr) -> i32 {
    unsafe {
        *((*this.add(AS_C_READER_ENGINE).cast::<Ptr>())
            .add(AS_C_SCRIPT_ENGINE_DEFER_VALIDATION_OF_TEMPLATE_TYPES))
        .cast::<bool>() = true;
        let mut i: u64 = 0u64;
        let mut count: u64 = 0u64;
        let mut func: Ptr = null_mut::<u8>();
        // Read the flag as 1 byte even on platforms with 4byte booleans
        *this.add(AS_C_READER_NO_DEBUG_INFO).cast::<bool>() =
            ((if (self::as_c_reader_read_encoded_u_int(this) != 0u32) {
                1i32
            } else {
                0i32
            }) != 0i32);
        // Read enums
        count = (self::as_c_reader_read_encoded_u_int(this) as u64);
        array::Array::<Ptr>::allocate(
            (*this.add(AS_C_READER_MODULE).cast::<Ptr>()).add(AS_C_MODULE_ENUM_TYPES),
            (count as u32),
            false,
        );
        {
            i = (0i32 as u64);
            while ((i < count) && !(*this.add(AS_C_READER_ERROR).cast::<bool>())) {
                {
                    let mut et: Ptr = {
                        let placement = as_memory::allocate(152u64);
                        super::dynamic::make_enum(
                            placement,
                            *this.add(AS_C_READER_ENGINE).cast::<Ptr>(),
                        );
                        placement
                    };
                    if et.is_null() {
                        *this.add(AS_C_READER_ERROR).cast::<bool>() = true;
                        return AS_OUT_OF_MEMORY;
                    }
                    let mut is_external: bool = false;
                    self::as_c_reader_read_type_declaration(
                        this,
                        et,
                        1i32,
                        (&raw mut is_external).cast::<u8>(),
                    );
                    // If the type is shared then we should use the original if it exists
                    let mut shared_exists: bool = false;
                    if super::as_typeinfo::as_c_type_info_is_shared(et) {
                        {
                            let mut n: u32 = (0i32 as u32);
                            'cycle_2: while (n < array::get_length(
                                (*this.add(AS_C_READER_ENGINE).cast::<Ptr>())
                                    .add(AS_C_SCRIPT_ENGINE_SHARED_SCRIPT_TYPES),
                            )) {
                                {
                                    let mut t: Ptr = *(array::Array::<Ptr>::at(
                                        (*this.add(AS_C_READER_ENGINE).cast::<Ptr>())
                                            .add(AS_C_SCRIPT_ENGINE_SHARED_SCRIPT_TYPES),
                                        n,
                                    ))
                                    .cast::<Ptr>();
                                    if ((((!t.is_null()
                                        && super::as_typeinfo::as_c_type_info_is_shared(t))
                                        && super::as_string::eq(
                                            t.add(AS_C_TYPE_INFO_NAME),
                                            et.add(AS_C_TYPE_INFO_NAME),
                                        ))
                                        && (*t.add(AS_C_TYPE_INFO_NAME_SPACE).cast::<Ptr>()
                                            == *et.add(AS_C_TYPE_INFO_NAME_SPACE).cast::<Ptr>()))
                                        && ((*t.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>()
                                            & AS_OBJ_ENUM)
                                            != 0u32))
                                    {
                                        {
                                            let mut tmp: Ptr = et;
                                            super::dynamic::release_enum(et);
                                            as_memory::release(tmp);
                                        }
                                        et = super::as_typeinfo::cast_to_enum_type(t);
                                        shared_exists = true;
                                        break 'cycle_2;
                                    }
                                }
                                n = n.wrapping_add(1u32);
                            }
                        }
                    }
                    if (is_external && !shared_exists) {
                        let mut msg_storage =
                            std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                        let msg = msg_storage.create(|dst| {
                            super::as_string::init(dst);
                        });
                        super::as_string::format_name(
                            msg,
                            c_text(c"External shared entity '%s' not found"),
                            super::as_string::address(et.add(AS_C_TYPE_INFO_NAME)),
                        );
                        super::dispatch::c_script_engine_write_message(
                            *this.add(AS_C_READER_ENGINE).cast::<Ptr>(),
                            c_text(c""),
                            0i32,
                            0i32,
                            AS_MSGTYPE_ERROR,
                            super::as_string::address(msg),
                        );
                        {
                            let mut tmp_2: Ptr = et;
                            super::dynamic::release_enum(et);
                            as_memory::release(tmp_2);
                        }
                        *this.add(AS_C_READER_ERROR).cast::<bool>() = true;
                        return AS_ERROR;
                    }
                    if shared_exists {
                        {
                            let mut tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                            let mut tmp_4 = std::pin::pin!(Storage::<1>::new(None));
                            super::map::Map::<Ptr, bool>::insert(
                                this.add(AS_C_READER_EXISTING_SHARED),
                                tmp_3.put(et),
                                tmp_4.put(true),
                            );
                        }
                        super::dispatch::c_type_info_add_ref_internal(et);
                    } else {
                        if super::as_typeinfo::as_c_type_info_is_shared(et) {
                            array::Array::<Ptr>::push_last(
                                (*this.add(AS_C_READER_ENGINE).cast::<Ptr>())
                                    .add(AS_C_SCRIPT_ENGINE_SHARED_SCRIPT_TYPES),
                                (&raw mut et).cast::<u8>(),
                            );
                            super::dispatch::c_type_info_add_ref_internal(et);
                        }
                        // Set this module as the owner
                        *et.add(AS_C_TYPE_INFO_MODULE).cast::<Ptr>() =
                            *this.add(AS_C_READER_MODULE).cast::<Ptr>();
                    }
                    array::Array::<Ptr>::push_last(
                        (*this.add(AS_C_READER_MODULE).cast::<Ptr>()).add(AS_C_MODULE_ENUM_TYPES),
                        (&raw mut et).cast::<u8>(),
                    );
                    if is_external {
                        array::Array::<Ptr>::push_last(
                            (*this.add(AS_C_READER_MODULE).cast::<Ptr>())
                                .add(AS_C_MODULE_EXTERNAL_TYPES),
                            (&raw mut et).cast::<u8>(),
                        );
                    }
                    self::as_c_reader_read_type_declaration(this, et, 2i32, NULL);
                }
                i = i.wrapping_add(1u64);
            }
        }
        if (*this.add(AS_C_READER_ERROR).cast::<bool>()) {
            return AS_ERROR;
        }
        // classTypes[]
        // First restore the structure names, then the properties
        count = (self::as_c_reader_read_encoded_u_int(this) as u64);
        array::Array::<Ptr>::allocate(
            (*this.add(AS_C_READER_MODULE).cast::<Ptr>()).add(AS_C_MODULE_CLASS_TYPES),
            (count as u32),
            false,
        );
        {
            i = (0i32 as u64);
            while ((i < count) && !(*this.add(AS_C_READER_ERROR).cast::<bool>())) {
                {
                    let mut ot: Ptr = {
                        let placement = as_memory::allocate(488u64);
                        ffi::init_as_c_object_type(
                            placement,
                            *this.add(AS_C_READER_ENGINE).cast::<Ptr>(),
                        );
                        placement
                    };
                    if ot.is_null() {
                        *this.add(AS_C_READER_ERROR).cast::<bool>() = true;
                        return AS_OUT_OF_MEMORY;
                    }
                    let mut is_external_2: bool = false;
                    self::as_c_reader_read_type_declaration(
                        this,
                        ot,
                        1i32,
                        (&raw mut is_external_2).cast::<u8>(),
                    );
                    // If the type is shared, then we should use the original if it exists
                    let mut shared_exists_2: bool = false;
                    if super::as_typeinfo::as_c_type_info_is_shared(ot) {
                        {
                            let mut n_2: u32 = (0i32 as u32);
                            'cycle_4: while (n_2
                                < array::get_length(
                                    (*this.add(AS_C_READER_ENGINE).cast::<Ptr>())
                                        .add(AS_C_SCRIPT_ENGINE_SHARED_SCRIPT_TYPES),
                                ))
                            {
                                {
                                    let mut ti: Ptr = *(array::Array::<Ptr>::at(
                                        (*this.add(AS_C_READER_ENGINE).cast::<Ptr>())
                                            .add(AS_C_SCRIPT_ENGINE_SHARED_SCRIPT_TYPES),
                                        n_2,
                                    ))
                                    .cast::<Ptr>();
                                    let mut t_2: Ptr = super::as_typeinfo::cast_to_object_type(ti);
                                    if ((((!t_2.is_null()
                                        && super::as_typeinfo::as_c_type_info_is_shared(t_2))
                                        && super::as_string::eq(
                                            t_2.add(AS_C_TYPE_INFO_NAME),
                                            ot.add(AS_C_TYPE_INFO_NAME),
                                        ))
                                        && (*t_2.add(AS_C_TYPE_INFO_NAME_SPACE).cast::<Ptr>()
                                            == *ot.add(AS_C_TYPE_INFO_NAME_SPACE).cast::<Ptr>()))
                                        && ((super::as_objecttype::as_c_object_type_is_interface(
                                            t_2,
                                        ) as i32)
                                            == (super::as_objecttype::as_c_object_type_is_interface(
                                                ot,
                                            )
                                                as i32)))
                                    {
                                        {
                                            let mut tmp_5: Ptr = ot;
                                            super::dynamic::release_object_type(ot);
                                            as_memory::release(tmp_5);
                                        }
                                        ot = super::as_typeinfo::cast_to_object_type(t_2);
                                        shared_exists_2 = true;
                                        break 'cycle_4;
                                    }
                                }
                                n_2 = n_2.wrapping_add(1u32);
                            }
                        }
                    }
                    if (is_external_2 && !shared_exists_2) {
                        let mut msg_2_storage =
                            std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                        let msg_2 = msg_2_storage.create(|dst| {
                            super::as_string::init(dst);
                        });
                        super::as_string::format_name(
                            msg_2,
                            c_text(c"External shared entity '%s' not found"),
                            super::as_string::address(ot.add(AS_C_TYPE_INFO_NAME)),
                        );
                        super::dispatch::c_script_engine_write_message(
                            *this.add(AS_C_READER_ENGINE).cast::<Ptr>(),
                            c_text(c""),
                            0i32,
                            0i32,
                            AS_MSGTYPE_ERROR,
                            super::as_string::address(msg_2),
                        );
                        {
                            let mut tmp_6: Ptr = ot;
                            super::dynamic::release_object_type(ot);
                            as_memory::release(tmp_6);
                        }
                        *this.add(AS_C_READER_ERROR).cast::<bool>() = true;
                        return AS_ERROR;
                    }
                    if shared_exists_2 {
                        {
                            let mut tmp_7 = std::pin::pin!(Storage::<8>::new(None));
                            let mut tmp_8 = std::pin::pin!(Storage::<1>::new(None));
                            super::map::Map::<Ptr, bool>::insert(
                                this.add(AS_C_READER_EXISTING_SHARED),
                                tmp_7.put(ot),
                                tmp_8.put(true),
                            );
                        }
                        super::dispatch::c_type_info_add_ref_internal(ot);
                    } else {
                        if super::as_typeinfo::as_c_type_info_is_shared(ot) {
                            array::Array::<Ptr>::push_last(
                                (*this.add(AS_C_READER_ENGINE).cast::<Ptr>())
                                    .add(AS_C_SCRIPT_ENGINE_SHARED_SCRIPT_TYPES),
                                (&raw mut ot).cast::<u8>(),
                            );
                            super::dispatch::c_type_info_add_ref_internal(ot);
                        }
                        // Set this module as the owner
                        *ot.add(AS_C_TYPE_INFO_MODULE).cast::<Ptr>() =
                            *this.add(AS_C_READER_MODULE).cast::<Ptr>();
                    }
                    array::Array::<Ptr>::push_last(
                        (*this.add(AS_C_READER_MODULE).cast::<Ptr>()).add(AS_C_MODULE_CLASS_TYPES),
                        (&raw mut ot).cast::<u8>(),
                    );
                    if is_external_2 {
                        array::Array::<Ptr>::push_last(
                            (*this.add(AS_C_READER_MODULE).cast::<Ptr>())
                                .add(AS_C_MODULE_EXTERNAL_TYPES),
                            (&raw mut ot).cast::<u8>(),
                        );
                    }
                }
                i = i.wrapping_add(1u64);
            }
        }
        if (*this.add(AS_C_READER_ERROR).cast::<bool>()) {
            return AS_ERROR;
        }
        // Read func defs
        count = (self::as_c_reader_read_encoded_u_int(this) as u64);
        array::Array::<Ptr>::allocate(
            (*this.add(AS_C_READER_MODULE).cast::<Ptr>()).add(AS_C_MODULE_FUNC_DEFS),
            (count as u32),
            false,
        );
        {
            i = (0i32 as u64);
            while ((i < count) && !(*this.add(AS_C_READER_ERROR).cast::<bool>())) {
                {
                    let mut is_new: bool = false;
                    let mut is_external_3: bool = false;
                    let mut func_def: Ptr = self::as_c_reader_read_function(
                        this,
                        (&raw mut is_new).cast::<u8>(),
                        false,
                        true,
                        true,
                        (&raw mut is_external_3).cast::<u8>(),
                    );
                    if (!func_def.is_null()) {
                        *func_def.add(AS_C_SCRIPT_FUNCTION_MODULE).cast::<Ptr>() =
                            *this.add(AS_C_READER_MODULE).cast::<Ptr>();
                        let mut fdt: Ptr = *func_def
                            .add(AS_C_SCRIPT_FUNCTION_FUNCDEF_TYPE)
                            .cast::<Ptr>();
                        *fdt.add(AS_C_TYPE_INFO_MODULE).cast::<Ptr>() =
                            *this.add(AS_C_READER_MODULE).cast::<Ptr>();
                        array::Array::<Ptr>::push_last(
                            (*this.add(AS_C_READER_MODULE).cast::<Ptr>())
                                .add(AS_C_MODULE_FUNC_DEFS),
                            (&raw mut fdt).cast::<u8>(),
                        );
                        array::Array::<Ptr>::push_last(
                            (*this.add(AS_C_READER_ENGINE).cast::<Ptr>())
                                .add(AS_C_SCRIPT_ENGINE_FUNC_DEFS),
                            (&raw mut fdt).cast::<u8>(),
                        );
                        // TODO: clean up: This is also done by the builder. It should probably be moved to a method in the module
                        // Check if there is another identical funcdef from another module and if so reuse that instead
                        if super::dispatch::c_script_function_is_shared(func_def) {
                            {
                                let mut n_3: u32 = (0i32 as u32);
                                'cycle_6: while (n_3
                                    < array::get_length(
                                        (*this.add(AS_C_READER_ENGINE).cast::<Ptr>())
                                            .add(AS_C_SCRIPT_ENGINE_FUNC_DEFS),
                                    ))
                                {
                                    'body_6: {
                                        let mut f2: Ptr = *(array::Array::<Ptr>::at(
                                            (*this.add(AS_C_READER_ENGINE).cast::<Ptr>())
                                                .add(AS_C_SCRIPT_ENGINE_FUNC_DEFS),
                                            n_3,
                                        ))
                                        .cast::<Ptr>();
                                        if (f2.is_null() || (fdt == f2)) {
                                            break 'body_6;
                                        }
                                        if (!(super::dispatch::c_script_function_is_shared(
                                            *f2.add(AS_C_FUNCDEF_TYPE_FUNCDEF).cast::<Ptr>(),
                                        ))) {
                                            break 'body_6;
                                        }
                                        if (((super::as_string::eq(f2.add(AS_C_TYPE_INFO_NAME), fdt.add(AS_C_TYPE_INFO_NAME))
                                            && (*f2.add(AS_C_TYPE_INFO_NAME_SPACE).cast::<Ptr>() == *fdt.add(AS_C_TYPE_INFO_NAME_SPACE).cast::<Ptr>()))
                                            && (*f2.add(AS_C_FUNCDEF_TYPE_PARENT_CLASS).cast::<Ptr>() == *fdt.add(AS_C_FUNCDEF_TYPE_PARENT_CLASS).cast::<Ptr>()))
                                            && super::as_scriptfunction::as_c_script_function_is_signature_except_name_equal(*f2.add(AS_C_FUNCDEF_TYPE_FUNCDEF).cast::<Ptr>(), func_def))
                                        {
                                            // Replace our funcdef for the existing one
                                            *(array::Array::<Ptr>::at(
                                                (*this.add(AS_C_READER_MODULE).cast::<Ptr>()).add(AS_C_MODULE_FUNC_DEFS),
                                                (array::Array::<Ptr>::index_of(
                                                    (*this.add(AS_C_READER_MODULE).cast::<Ptr>()).add(AS_C_MODULE_FUNC_DEFS),
                                                    (&raw mut fdt).cast::<u8>(),
                                                ) as u32),
                                            ))
                                            .cast::<Ptr>() = f2;
                                            super::dispatch::c_type_info_add_ref_internal(f2);
                                            if is_external_3 {
                                                array::Array::<Ptr>::push_last(
                                                    (*this.add(AS_C_READER_MODULE).cast::<Ptr>()).add(AS_C_MODULE_EXTERNAL_TYPES),
                                                    (&raw mut f2).cast::<u8>(),
                                                );
                                            }
                                            array::Array::<Ptr>::remove_value(
                                                (*this.add(AS_C_READER_ENGINE).cast::<Ptr>()).add(AS_C_SCRIPT_ENGINE_FUNC_DEFS),
                                                (&raw mut fdt).cast::<u8>(),
                                            );
                                            *(array::Array::<Ptr>::at(
                                                this.add(AS_C_READER_SAVED_FUNCTIONS),
                                                (array::Array::<Ptr>::index_of(this.add(AS_C_READER_SAVED_FUNCTIONS), (&raw mut func_def).cast::<u8>()) as u32),
                                            ))
                                            .cast::<Ptr>() = *f2.add(AS_C_FUNCDEF_TYPE_FUNCDEF).cast::<Ptr>();
                                            if (!(*fdt.add(AS_C_FUNCDEF_TYPE_PARENT_CLASS).cast::<Ptr>()).is_null()) {
                                                *fdt.add(AS_C_FUNCDEF_TYPE_PARENT_CLASS).cast::<Ptr>() = null_mut::<u8>();
                                            }
                                            super::dispatch::c_type_info_release_internal(fdt);
                                            func_def = null_mut::<u8>();
                                            break 'cycle_6;
                                        }
                                    }
                                    n_3 = n_3.wrapping_add(1u32);
                                }
                            }
                        }
                        // Add the funcdef to the parentClass if this is a child funcdef
                        if (!func_def.is_null()
                            && !(*fdt.add(AS_C_FUNCDEF_TYPE_PARENT_CLASS).cast::<Ptr>()).is_null())
                        {
                            array::Array::<Ptr>::push_last(
                                (*fdt.add(AS_C_FUNCDEF_TYPE_PARENT_CLASS).cast::<Ptr>())
                                    .add(AS_C_OBJECT_TYPE_CHILD_FUNC_DEFS),
                                (&raw mut fdt).cast::<u8>(),
                            );
                        }
                        // Check if an external shared funcdef was really found
                        if (is_external_3 && !func_def.is_null()) {
                            let mut msg_3_storage =
                                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                            let msg_3 = msg_3_storage.create(|dst| {
                                super::as_string::init(dst);
                            });
                            super::as_string::format_name(
                                msg_3,
                                c_text(c"External shared entity '%s' not found"),
                                super::as_string::address(func_def.add(AS_C_SCRIPT_FUNCTION_NAME)),
                            );
                            super::dispatch::c_script_engine_write_message(
                                *this.add(AS_C_READER_ENGINE).cast::<Ptr>(),
                                c_text(c""),
                                0i32,
                                0i32,
                                AS_MSGTYPE_ERROR,
                                super::as_string::address(msg_3),
                            );
                            *this.add(AS_C_READER_ERROR).cast::<bool>() = true;
                            return AS_ERROR;
                        }
                    } else {
                        self::as_c_reader_error(this, c_text(c"LoadByteCode failed. The bytecode is invalid. Number of bytes read from stream: %d"));
                    }
                }
                i = i.wrapping_add(1u64);
            }
        }
        // Read interface methods
        {
            i = (0i32 as u64);
            while ((i
                < (array::get_length(
                    (*this.add(AS_C_READER_MODULE).cast::<Ptr>()).add(AS_C_MODULE_CLASS_TYPES),
                ) as u64))
                && !(*this.add(AS_C_READER_ERROR).cast::<bool>()))
            {
                {
                    if (super::as_objecttype::as_c_object_type_is_interface(
                        *(array::Array::<Ptr>::at(
                            (*this.add(AS_C_READER_MODULE).cast::<Ptr>())
                                .add(AS_C_MODULE_CLASS_TYPES),
                            (i as u32),
                        ))
                        .cast::<Ptr>(),
                    )) {
                        self::as_c_reader_read_type_declaration(
                            this,
                            *(array::Array::<Ptr>::at(
                                (*this.add(AS_C_READER_MODULE).cast::<Ptr>())
                                    .add(AS_C_MODULE_CLASS_TYPES),
                                (i as u32),
                            ))
                            .cast::<Ptr>(),
                            2i32,
                            NULL,
                        );
                    }
                }
                i = i.wrapping_add(1u64);
            }
        }
        // Read class methods and behaviours
        {
            i = (0i32 as u64);
            while ((i
                < (array::get_length(
                    (*this.add(AS_C_READER_MODULE).cast::<Ptr>()).add(AS_C_MODULE_CLASS_TYPES),
                ) as u64))
                && !(*this.add(AS_C_READER_ERROR).cast::<bool>()))
            {
                {
                    if (!(super::as_objecttype::as_c_object_type_is_interface(
                        *(array::Array::<Ptr>::at(
                            (*this.add(AS_C_READER_MODULE).cast::<Ptr>())
                                .add(AS_C_MODULE_CLASS_TYPES),
                            (i as u32),
                        ))
                        .cast::<Ptr>(),
                    ))) {
                        self::as_c_reader_read_type_declaration(
                            this,
                            *(array::Array::<Ptr>::at(
                                (*this.add(AS_C_READER_MODULE).cast::<Ptr>())
                                    .add(AS_C_MODULE_CLASS_TYPES),
                                (i as u32),
                            ))
                            .cast::<Ptr>(),
                            2i32,
                            NULL,
                        );
                    }
                }
                i = i.wrapping_add(1u64);
            }
        }
        // Read class properties
        {
            i = (0i32 as u64);
            while ((i
                < (array::get_length(
                    (*this.add(AS_C_READER_MODULE).cast::<Ptr>()).add(AS_C_MODULE_CLASS_TYPES),
                ) as u64))
                && !(*this.add(AS_C_READER_ERROR).cast::<bool>()))
            {
                {
                    if (!(super::as_objecttype::as_c_object_type_is_interface(
                        *(array::Array::<Ptr>::at(
                            (*this.add(AS_C_READER_MODULE).cast::<Ptr>())
                                .add(AS_C_MODULE_CLASS_TYPES),
                            (i as u32),
                        ))
                        .cast::<Ptr>(),
                    ))) {
                        self::as_c_reader_read_type_declaration(
                            this,
                            *(array::Array::<Ptr>::at(
                                (*this.add(AS_C_READER_MODULE).cast::<Ptr>())
                                    .add(AS_C_MODULE_CLASS_TYPES),
                                (i as u32),
                            ))
                            .cast::<Ptr>(),
                            3i32,
                            NULL,
                        );
                    }
                }
                i = i.wrapping_add(1u64);
            }
        }
        if (*this.add(AS_C_READER_ERROR).cast::<bool>()) {
            return AS_ERROR;
        }
        // Read typedefs
        count = (self::as_c_reader_read_encoded_u_int(this) as u64);
        array::Array::<Ptr>::allocate(
            (*this.add(AS_C_READER_MODULE).cast::<Ptr>()).add(AS_C_MODULE_TYPE_DEFS),
            (count as u32),
            false,
        );
        {
            i = (0i32 as u64);
            while ((i < count) && !(*this.add(AS_C_READER_ERROR).cast::<bool>())) {
                {
                    let mut td: Ptr = {
                        let placement = as_memory::allocate(144u64);
                        super::dynamic::make_typedef(
                            placement,
                            *this.add(AS_C_READER_ENGINE).cast::<Ptr>(),
                        );
                        placement
                    };
                    if td.is_null() {
                        *this.add(AS_C_READER_ERROR).cast::<bool>() = true;
                        return AS_OUT_OF_MEMORY;
                    }
                    let mut is_external_4: bool = false;
                    self::as_c_reader_read_type_declaration(
                        this,
                        td,
                        1i32,
                        (&raw mut is_external_4).cast::<u8>(),
                    );
                    *td.add(AS_C_TYPE_INFO_MODULE).cast::<Ptr>() =
                        *this.add(AS_C_READER_MODULE).cast::<Ptr>();
                    array::Array::<Ptr>::push_last(
                        (*this.add(AS_C_READER_MODULE).cast::<Ptr>()).add(AS_C_MODULE_TYPE_DEFS),
                        (&raw mut td).cast::<u8>(),
                    );
                    self::as_c_reader_read_type_declaration(this, td, 2i32, NULL);
                }
                i = i.wrapping_add(1u64);
            }
        }
        if (*this.add(AS_C_READER_ERROR).cast::<bool>()) {
            return AS_ERROR;
        }
        // scriptGlobals[]
        count = (self::as_c_reader_read_encoded_u_int(this) as u64);
        if ((count != 0u64)
            && *(((*this.add(AS_C_READER_ENGINE).cast::<Ptr>()).add(AS_C_SCRIPT_ENGINE_EP))
                .add(DISALLOW_GLOBAL_VARS))
            .cast::<bool>())
        {
            super::dispatch::c_script_engine_write_message(
                *this.add(AS_C_READER_ENGINE).cast::<Ptr>(),
                c_text(c""),
                0i32,
                0i32,
                AS_MSGTYPE_ERROR,
                c_text(c"Global variables have been disabled by the application"),
            );
            self::as_c_reader_error(this, c_text(c"LoadByteCode failed. The bytecode is invalid. Number of bytes read from stream: %d"));
        }
        super::symbols::allocate(
            (*this.add(AS_C_READER_MODULE).cast::<Ptr>()).add(AS_C_MODULE_SCRIPT_GLOBALS),
            (count as u32),
            false,
        );
        {
            i = (0i32 as u64);
            while ((i < count) && !(*this.add(AS_C_READER_ERROR).cast::<bool>())) {
                {
                    self::as_c_reader_read_global_property(this);
                }
                i = i.wrapping_add(1u64);
            }
        }
        // scriptFunctions[]
        count = (self::as_c_reader_read_encoded_u_int(this) as u64);
        {
            i = (0i32 as u64);
            'cycle_12: while ((i < count) && !(*this.add(AS_C_READER_ERROR).cast::<bool>())) {
                {
                    let mut len: u64 = (array::get_length(
                        (*this.add(AS_C_READER_MODULE).cast::<Ptr>())
                            .add(AS_C_MODULE_SCRIPT_FUNCTIONS),
                    ) as u64);
                    let mut is_new_2: bool = false;
                    let mut is_external_5: bool = false;
                    func = self::as_c_reader_read_function(
                        this,
                        (&raw mut is_new_2).cast::<u8>(),
                        true,
                        true,
                        true,
                        (&raw mut is_external_5).cast::<u8>(),
                    );
                    if func.is_null() {
                        self::as_c_reader_error(this, c_text(c"LoadByteCode failed. The bytecode is invalid. Number of bytes read from stream: %d"));
                        break 'cycle_12;
                    }
                    // Is the function shared and was it created now?
                    if (super::dispatch::c_script_function_is_shared(func)
                        && (len
                            != (array::get_length(
                                (*this.add(AS_C_READER_MODULE).cast::<Ptr>())
                                    .add(AS_C_MODULE_SCRIPT_FUNCTIONS),
                            ) as u64)))
                    {
                        // If the function already existed in another module, then
                        // we need to replace it with previously existing one
                        {
                            let mut n_4: u32 = (0i32 as u32);
                            'cycle_13: while ((n_4
                                < array::get_length(
                                    (*this.add(AS_C_READER_ENGINE).cast::<Ptr>())
                                        .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                                ))
                                && !(*this.add(AS_C_READER_ERROR).cast::<bool>()))
                            {
                                {
                                    let mut real_func: Ptr = *(array::Array::<Ptr>::at(
                                        (*this.add(AS_C_READER_ENGINE).cast::<Ptr>())
                                            .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                                        n_4,
                                    ))
                                    .cast::<Ptr>();
                                    if (((!real_func.is_null() && (real_func != func))
                                        && super::dispatch::c_script_function_is_shared(real_func))
                                        && super::as_scriptfunction::as_c_script_function_is_signature_equal(
                                            real_func, func,
                                        ))
                                    {
                                        // Replace the recently created function with the pre-existing function
                                        *(array::Array::<Ptr>::at(
                                            (*this.add(AS_C_READER_MODULE).cast::<Ptr>())
                                                .add(AS_C_MODULE_SCRIPT_FUNCTIONS),
                                            (array::get_length(
                                                (*this.add(AS_C_READER_MODULE).cast::<Ptr>())
                                                    .add(AS_C_MODULE_SCRIPT_FUNCTIONS),
                                            ))
                                            .wrapping_sub(1i32 as u32),
                                        ))
                                        .cast::<Ptr>() = real_func;
                                        super::as_scriptfunction::as_c_script_function_add_ref_internal(real_func);
                                        *(array::Array::<Ptr>::at(
                                            this.add(AS_C_READER_SAVED_FUNCTIONS),
                                            (array::get_length(
                                                this.add(AS_C_READER_SAVED_FUNCTIONS),
                                            ))
                                            .wrapping_sub(1i32 as u32),
                                        ))
                                        .cast::<Ptr>() = real_func;
                                        super::as_scriptengine::as_c_script_engine_remove_script_function(
                                            *this.add(AS_C_READER_ENGINE).cast::<Ptr>(),
                                            func,
                                        );
                                        // Insert the function in the dontTranslate array
                                        {
                                            let mut tmp_9 = std::pin::pin!(Storage::<1>::new(None));
                                            super::map::Map::<Ptr,bool>::insert(
                                                this.add(AS_C_READER_DONT_TRANSLATE),
                                                (&raw mut real_func).cast::<u8>(),
                                                tmp_9.put(true),
                                            );
                                        }
                                        if is_external_5 {
                                            array::Array::<Ptr>::push_last(
                                                (*this.add(AS_C_READER_MODULE).cast::<Ptr>())
                                                    .add(AS_C_MODULE_EXTERNAL_FUNCTIONS),
                                                (&raw mut real_func).cast::<u8>(),
                                            );
                                        }
                                        // Release the function, but make sure nothing else is released
                                        *func.add(AS_C_SCRIPT_FUNCTION_ID).cast::<i32>() = 0i32;
                                        if (!(*func
                                            .add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA)
                                            .cast::<Ptr>())
                                        .is_null())
                                        {
                                            array::Array::<u32>::set_length(
                                                (*func
                                                    .add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA)
                                                    .cast::<Ptr>())
                                                .add(SCRIPT_FUNCTION_DATA_BYTE_CODE),
                                                (0i32 as u32),
                                            );
                                        }
                                        super::as_scriptfunction::as_c_script_function_release_internal(func);
                                        func = null_mut::<u8>();
                                        break 'cycle_13;
                                    }
                                }
                                n_4 = n_4.wrapping_add(1u32);
                            }
                        }
                    }
                    // Check if an external shared func was really found
                    if (is_external_5 && !func.is_null()) {
                        let mut msg_4_storage =
                            std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                        let msg_4 = msg_4_storage.create(|dst| {
                            super::as_string::init(dst);
                        });
                        super::as_string::format_name(
                            msg_4,
                            c_text(c"External shared entity '%s' not found"),
                            super::as_string::address(func.add(AS_C_SCRIPT_FUNCTION_NAME)),
                        );
                        super::dispatch::c_script_engine_write_message(
                            *this.add(AS_C_READER_ENGINE).cast::<Ptr>(),
                            c_text(c""),
                            0i32,
                            0i32,
                            AS_MSGTYPE_ERROR,
                            super::as_string::address(msg_4),
                        );
                        *this.add(AS_C_READER_ERROR).cast::<bool>() = true;
                        return AS_ERROR;
                    }
                }
                i = i.wrapping_add(1u64);
            }
        }
        // globalFunctions[]
        count = (self::as_c_reader_read_encoded_u_int(this) as u64);
        {
            i = (0i32 as u64);
            while ((i < count) && !(*this.add(AS_C_READER_ERROR).cast::<bool>())) {
                {
                    let mut is_new_3: bool = false;
                    func = self::as_c_reader_read_function(
                        this,
                        (&raw mut is_new_3).cast::<u8>(),
                        false,
                        false,
                        true,
                        NULL,
                    );
                    if (!func.is_null()) {
                        super::symbols::put::<280, 72>(
                            (*this.add(AS_C_READER_MODULE).cast::<Ptr>())
                                .add(AS_C_MODULE_GLOBAL_FUNCTIONS),
                            func,
                        );
                    } else {
                        self::as_c_reader_error(this, c_text(c"LoadByteCode failed. The bytecode is invalid. Number of bytes read from stream: %d"));
                    }
                }
                i = i.wrapping_add(1u64);
            }
        }
        if (*this.add(AS_C_READER_ERROR).cast::<bool>()) {
            return AS_ERROR;
        }
        // bindInformations[]
        count = (self::as_c_reader_read_encoded_u_int(this) as u64);
        array::Array::<Ptr>::allocate(
            (*this.add(AS_C_READER_MODULE).cast::<Ptr>()).add(AS_C_MODULE_BIND_INFORMATIONS),
            (count as u32),
            false,
        );
        {
            i = (0i32 as u64);
            'cycle_15: while ((i < count) && !(*this.add(AS_C_READER_ERROR).cast::<bool>())) {
                {
                    let mut info: Ptr = {
                        let placement = as_memory::allocate(40u64);
                        super::records::named::<40, 8>(placement);
                        placement
                    };
                    if info.is_null() {
                        *this.add(AS_C_READER_ERROR).cast::<bool>() = true;
                        return AS_OUT_OF_MEMORY;
                    }
                    let mut is_new_4: bool = false;
                    *info
                        .add(S_BIND_INFO_IMPORTED_FUNCTION_SIGNATURE)
                        .cast::<Ptr>() = self::as_c_reader_read_function(
                        this,
                        (&raw mut is_new_4).cast::<u8>(),
                        false,
                        false,
                        true,
                        NULL,
                    );
                    if (*info
                        .add(S_BIND_INFO_IMPORTED_FUNCTION_SIGNATURE)
                        .cast::<Ptr>())
                    .is_null()
                    {
                        self::as_c_reader_error(this, c_text(c"LoadByteCode failed. The bytecode is invalid. Number of bytes read from stream: %d"));
                        break 'cycle_15;
                    }
                    if (array::get_length(
                        (*this.add(AS_C_READER_ENGINE).cast::<Ptr>())
                            .add(AS_C_SCRIPT_ENGINE_FREE_IMPORTED_FUNCTION_IDXS),
                    ) != 0u32)
                    {
                        let mut id: i32 = array::Array::<i32>::pop_last(
                            (*this.add(AS_C_READER_ENGINE).cast::<Ptr>())
                                .add(AS_C_SCRIPT_ENGINE_FREE_IMPORTED_FUNCTION_IDXS),
                        );
                        *((*info
                            .add(S_BIND_INFO_IMPORTED_FUNCTION_SIGNATURE)
                            .cast::<Ptr>())
                        .add(AS_C_SCRIPT_FUNCTION_ID))
                        .cast::<i32>() = 1073741824i32.wrapping_add(id);
                        *(array::Array::<Ptr>::at(
                            (*this.add(AS_C_READER_ENGINE).cast::<Ptr>())
                                .add(AS_C_SCRIPT_ENGINE_IMPORTED_FUNCTIONS),
                            (id as u32),
                        ))
                        .cast::<Ptr>() = info;
                    } else {
                        *((*info
                            .add(S_BIND_INFO_IMPORTED_FUNCTION_SIGNATURE)
                            .cast::<Ptr>())
                        .add(AS_C_SCRIPT_FUNCTION_ID))
                        .cast::<i32>() = ((1073741824i32 as u32).wrapping_add(array::get_length(
                            (*this.add(AS_C_READER_ENGINE).cast::<Ptr>())
                                .add(AS_C_SCRIPT_ENGINE_IMPORTED_FUNCTIONS),
                        )) as i32);
                        array::Array::<Ptr>::push_last(
                            (*this.add(AS_C_READER_ENGINE).cast::<Ptr>())
                                .add(AS_C_SCRIPT_ENGINE_IMPORTED_FUNCTIONS),
                            (&raw mut info).cast::<u8>(),
                        );
                    }
                    self::as_c_reader_read_string(this, info.add(S_BIND_INFO_IMPORT_FROM_MODULE));
                    *info.add(S_BIND_INFO_BOUND_FUNCTION_ID).cast::<i32>() = 1i32.wrapping_neg();
                    array::Array::<Ptr>::push_last(
                        (*this.add(AS_C_READER_MODULE).cast::<Ptr>())
                            .add(AS_C_MODULE_BIND_INFORMATIONS),
                        (&raw mut info).cast::<u8>(),
                    );
                }
                i = i.wrapping_add(1u64);
            }
        }
        if (*this.add(AS_C_READER_ERROR).cast::<bool>()) {
            return AS_ERROR;
        }
        // usedTypes[]
        count = (self::as_c_reader_read_encoded_u_int(this) as u64);
        array::Array::<Ptr>::allocate(this.add(AS_C_READER_USED_TYPES), (count as u32), false);
        {
            i = (0i32 as u64);
            while ((i < count) && !(*this.add(AS_C_READER_ERROR).cast::<bool>())) {
                {
                    let mut ti_2: Ptr = self::as_c_reader_read_type_info(this);
                    array::Array::<Ptr>::push_last(
                        this.add(AS_C_READER_USED_TYPES),
                        (&raw mut ti_2).cast::<u8>(),
                    );
                }
                i = i.wrapping_add(1u64);
            }
        }
        // usedTypeIds[]
        if (!(*this.add(AS_C_READER_ERROR).cast::<bool>())) {
            self::as_c_reader_read_used_type_ids(this);
        }
        // usedFunctions[]
        if (!(*this.add(AS_C_READER_ERROR).cast::<bool>())) {
            self::as_c_reader_read_used_functions(this);
        }
        // usedGlobalProperties[]
        if (!(*this.add(AS_C_READER_ERROR).cast::<bool>())) {
            self::as_c_reader_read_used_global_props(this);
        }
        // usedStringConstants[]
        if (!(*this.add(AS_C_READER_ERROR).cast::<bool>())) {
            self::as_c_reader_read_used_string_constants(this);
        }
        // usedObjectProperties
        if (!(*this.add(AS_C_READER_ERROR).cast::<bool>())) {
            self::as_c_reader_read_used_object_props(this);
        }
        // Validate the template types
        if (!(*this.add(AS_C_READER_ERROR).cast::<bool>())) {
            {
                i = (0i32 as u64);
                while ((i < (array::get_length(this.add(AS_C_READER_USED_TYPES)) as u64))
                    && !(*this.add(AS_C_READER_ERROR).cast::<bool>()))
                {
                    'body_17: {
                        let mut ot_2: Ptr = super::as_typeinfo::cast_to_object_type(
                            *(array::Array::<Ptr>::at(
                                this.add(AS_C_READER_USED_TYPES),
                                (i as u32),
                            ))
                            .cast::<Ptr>(),
                        );
                        if ((ot_2.is_null()
                            || !((*ot_2.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>()
                                & AS_OBJ_TEMPLATE)
                                != 0u32))
                            || !(*ot_2
                                .add(AS_C_OBJECT_TYPE_BEH)
                                .add(AS_S_TYPE_BEHAVIOUR_TEMPLATE_CALLBACK)
                                .cast::<i32>()
                                != 0i32))
                        {
                            break 'body_17;
                        }
                        let mut dont_garbage_collect: bool = false;
                        let mut callback: Ptr = *(array::Array::<Ptr>::at(
                            (*this.add(AS_C_READER_ENGINE).cast::<Ptr>())
                                .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                            (*ot_2
                                .add(AS_C_OBJECT_TYPE_BEH)
                                .add(AS_S_TYPE_BEHAVIOUR_TEMPLATE_CALLBACK)
                                .cast::<i32>() as u32),
                        ))
                        .cast::<Ptr>();
                        if (!(super::as_scriptengine::as_c_script_engine_call_global_function_ret_bool(
                            *this.add(AS_C_READER_ENGINE).cast::<Ptr>(),
                            ot_2,
                            (&raw mut dont_garbage_collect).cast::<u8>(),
                            *callback
                                .add(AS_C_SCRIPT_FUNCTION_SYS_FUNC_INTF)
                                .cast::<Ptr>(),
                            callback,
                        ))) {
                            let mut sub_storage =
                                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                            let sub = sub_storage.create(|dst| {
                                super::as_datatype::format_local(
                                    dst,
                                    array::Array::<array::DataType>::at(
                                        ot_2.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES),
                                        (0i32 as u32),
                                    ),
                                    *ot_2.add(AS_C_TYPE_INFO_NAME_SPACE).cast::<Ptr>(),
                                );
                            });
                            {
                                let mut n_5: u32 = (1i32 as u32);
                                while (n_5
                                    < array::get_length(
                                        ot_2.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES),
                                    ))
                                {
                                    {
                                        super::as_string::append_c(sub, c_text(c","));
                                        {
                                            let mut tmp_10 = std::pin::pin!(Storage::<24>::new(
                                                Some(as_string::destroy)
                                            ));
                                            super::as_string::append_string(
                                                sub,
                                                tmp_10.create(|dst| {
                                                    super::as_datatype::format_local(
                                                        dst,
                                                        array::Array::<array::DataType>::at(
                                                            ot_2.add(
                                                                AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES,
                                                            ),
                                                            n_5,
                                                        ),
                                                        *ot_2
                                                            .add(AS_C_TYPE_INFO_NAME_SPACE)
                                                            .cast::<Ptr>(),
                                                    );
                                                }),
                                            );
                                        }
                                    }
                                    n_5 = n_5.wrapping_add(1u32);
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
                                super::as_string::address(ot_2.add(AS_C_TYPE_INFO_NAME)),
                                super::as_string::address(sub),
                            );
                            super::dispatch::c_script_engine_write_message(
                                *this.add(AS_C_READER_ENGINE).cast::<Ptr>(),
                                c_text(c""),
                                0i32,
                                0i32,
                                AS_MSGTYPE_ERROR,
                                super::as_string::address(str_value),
                            );
                            self::as_c_reader_error(this, c_text(c"LoadByteCode failed. The bytecode is invalid. Number of bytes read from stream: %d"));
                        } else {
                            // If the callback said this template instance won't be garbage collected then remove the flag
                            if dont_garbage_collect {
                                {
                                    let place = ot_2.add(AS_C_TYPE_INFO_FLAGS);
                                    *place.cast::<u32>() =
                                        (*place.cast::<u32>() & (!(AS_OBJ_GC as i32) as u32));
                                };
                            }
                        }
                    }
                    i = i.wrapping_add(1u64);
                }
            }
        }
        *((*this.add(AS_C_READER_ENGINE).cast::<Ptr>())
            .add(AS_C_SCRIPT_ENGINE_DEFER_VALIDATION_OF_TEMPLATE_TYPES))
        .cast::<bool>() = false;
        if (*this.add(AS_C_READER_ERROR).cast::<bool>()) {
            return AS_ERROR;
        }
        // Update the loaded bytecode to point to the correct types, property offsets,
        // function ids, etc. This is basically a linking stage.
        {
            i = (0i32 as u64);
            while ((i
                < (array::get_length(
                    (*this.add(AS_C_READER_MODULE).cast::<Ptr>()).add(AS_C_MODULE_SCRIPT_FUNCTIONS),
                ) as u64))
                && !(*this.add(AS_C_READER_ERROR).cast::<bool>()))
            {
                {
                    if (*((*(array::Array::<Ptr>::at(
                        (*this.add(AS_C_READER_MODULE).cast::<Ptr>())
                            .add(AS_C_MODULE_SCRIPT_FUNCTIONS),
                        (i as u32),
                    ))
                    .cast::<Ptr>())
                    .add(AS_C_SCRIPT_FUNCTION_FUNC_TYPE))
                    .cast::<i32>()
                        == AS_FUNC_SCRIPT)
                    {
                        self::as_c_reader_translate_function(
                            this,
                            *(array::Array::<Ptr>::at(
                                (*this.add(AS_C_READER_MODULE).cast::<Ptr>())
                                    .add(AS_C_MODULE_SCRIPT_FUNCTIONS),
                                (i as u32),
                            ))
                            .cast::<Ptr>(),
                        );
                    }
                }
                i = i.wrapping_add(1u64);
            }
        }
        let mut glob_it_storage = std::pin::pin!(Storage::<16>::new(None));
        let glob_it = glob_it_storage.create(|dst| {
            super::symbols::list(
                dst,
                (*this.add(AS_C_READER_MODULE).cast::<Ptr>()).add(AS_C_MODULE_SCRIPT_GLOBALS),
            );
        });
        while (super::symbols::valid(glob_it) && !(*this.add(AS_C_READER_ERROR).cast::<bool>())) {
            let mut init_func: Ptr = super::as_globalproperty::as_c_global_property_get_init_func(
                super::symbols::current(glob_it),
            );
            if (!init_func.is_null()) {
                self::as_c_reader_translate_function(this, init_func);
            }
            super::symbols::next(glob_it, 0i32);
        }
        if (*this.add(AS_C_READER_ERROR).cast::<bool>()) {
            return AS_ERROR;
        }
        // Add references for all functions (except for the pre-existing shared code)
        {
            i = (0i32 as u64);
            while (i
                < (array::get_length(
                    (*this.add(AS_C_READER_MODULE).cast::<Ptr>()).add(AS_C_MODULE_SCRIPT_FUNCTIONS),
                ) as u64))
            {
                {
                    if (!(super::map::Map::<Ptr, bool>::find(
                        this.add(AS_C_READER_DONT_TRANSLATE),
                        null_mut::<u8>(),
                        array::Array::<Ptr>::at(
                            (*this.add(AS_C_READER_MODULE).cast::<Ptr>())
                                .add(AS_C_MODULE_SCRIPT_FUNCTIONS),
                            (i as u32),
                        ),
                    ))) {
                        super::as_scriptfunction::as_c_script_function_add_references(
                            *(array::Array::<Ptr>::at(
                                (*this.add(AS_C_READER_MODULE).cast::<Ptr>())
                                    .add(AS_C_MODULE_SCRIPT_FUNCTIONS),
                                (i as u32),
                            ))
                            .cast::<Ptr>(),
                        );
                    }
                }
                i = i.wrapping_add(1u64);
            }
        }
        {
            let mut tmp_11 = std::pin::pin!(Storage::<16>::new(None));
            super::symbols::assign(
                glob_it,
                tmp_11.create(|dst| {
                    super::symbols::list(
                        dst,
                        (*this.add(AS_C_READER_MODULE).cast::<Ptr>())
                            .add(AS_C_MODULE_SCRIPT_GLOBALS),
                    );
                }),
            );
        }
        while super::symbols::valid(glob_it) {
            let mut init_func_2: Ptr = super::as_globalproperty::as_c_global_property_get_init_func(
                super::symbols::current(glob_it),
            );
            if (!init_func_2.is_null()) {
                super::as_scriptfunction::as_c_script_function_add_references(init_func_2);
            }
            super::symbols::next(glob_it, 0i32);
        }
        (if *this.add(AS_C_READER_ERROR).cast::<bool>() {
            AS_ERROR
        } else {
            AS_SUCCESS
        })
    }
}

// asCReader::ReadUsedStringConstants
#[unsafe(export_name = "_ZN9asCReader23ReadUsedStringConstantsEv")]
pub(crate) unsafe extern "C" fn as_c_reader_read_used_string_constants(this: Ptr) {
    unsafe {
        let mut str_value_storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
        let str_value = str_value_storage.create(|dst| {
            super::as_string::init(dst);
        });
        let mut count: u32 = 0u32;
        count = self::as_c_reader_read_encoded_u_int(this);
        if ((count > (0i32 as u32))
            && (*((*this.add(AS_C_READER_ENGINE).cast::<Ptr>())
                .add(AS_C_SCRIPT_ENGINE_STRING_FACTORY))
            .cast::<Ptr>())
            .is_null())
        {
            self::as_c_reader_error(
                this,
                c_text(c"Strings are not recognized by the application"),
            );
            return;
        }
        array::Array::<Ptr>::allocate(this.add(AS_C_READER_USED_STRING_CONSTANTS), count, false);
        {
            let mut i: u32 = (0i32 as u32);
            while (i < count) {
                {
                    self::as_c_reader_read_string(this, str_value);
                    {
                        let mut tmp = std::pin::pin!(Storage::<8>::new(None));
                        array::Array::<Ptr>::push_last(
                            this.add(AS_C_READER_USED_STRING_CONSTANTS),
                            tmp.put(super::dispatch::i_string_factory_get_string_constant(
                                *((*this.add(AS_C_READER_ENGINE).cast::<Ptr>())
                                    .add(AS_C_SCRIPT_ENGINE_STRING_FACTORY))
                                .cast::<Ptr>(),
                                super::as_string::address(str_value),
                                (super::as_string::length(str_value) as u32),
                            )),
                        );
                    }
                }
                i = i.wrapping_add(1u32);
            }
        }
    }
}

// asCReader::ReadUsedFunctions
#[unsafe(export_name = "_ZN9asCReader17ReadUsedFunctionsEv")]
pub(crate) unsafe extern "C" fn as_c_reader_read_used_functions(this: Ptr) {
    unsafe {
        let mut count: u32 = 0u32;
        count = self::as_c_reader_read_encoded_u_int(this);
        array::Array::<Ptr>::set_length(this.add(AS_C_READER_USED_FUNCTIONS), count);
        if (array::get_length(this.add(AS_C_READER_USED_FUNCTIONS)) != count) {
            // Out of memory
            *this.add(AS_C_READER_ERROR).cast::<bool>() = true;
            return;
        }
        super::records::fill(
            array::address_of(this.add(AS_C_READER_USED_FUNCTIONS)),
            0i32,
            8u64.wrapping_mul(count as u64),
        );
        {
            let mut n: u32 = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_READER_USED_FUNCTIONS))) {
                {
                    let mut c: i8 = 0i8;
                    // Is the function from the module or the application?
                    self::as_c_reader_read_data(this, (&raw mut c).cast::<u8>(), (1i32 as u32));
                    if ((c as i32) == (110i8 as i32)) {
                        // Null function pointer
                        *(array::Array::<Ptr>::at(this.add(AS_C_READER_USED_FUNCTIONS), n))
                            .cast::<Ptr>() = null_mut::<u8>();
                    } else {
                        let mut func_storage = std::pin::pin!(Storage::<344>::new(Some(
                            super::dynamic::release_function
                        )));
                        let func = func_storage.create(|dst| {
                            ffi::init_as_c_script_function(
                                dst,
                                *this.add(AS_C_READER_ENGINE).cast::<Ptr>(),
                                (if ((c as i32) == (109i8 as i32)) {
                                    *this.add(AS_C_READER_MODULE).cast::<Ptr>()
                                } else {
                                    null_mut::<u8>()
                                }),
                                AS_FUNC_DUMMY,
                            );
                        });
                        let mut parent_class: Ptr = null_mut::<u8>();
                        self::as_c_reader_read_function_signature(
                            this,
                            func,
                            (&raw mut parent_class).cast::<u8>(),
                        );
                        if (*this.add(AS_C_READER_ERROR).cast::<bool>()) {
                            *func.add(AS_C_SCRIPT_FUNCTION_FUNC_TYPE).cast::<i32>() = AS_FUNC_DUMMY;
                            return;
                        }
                        // Find the correct function
                        if ((c as i32) == (109i8 as i32)) {
                            if (*func.add(AS_C_SCRIPT_FUNCTION_FUNC_TYPE).cast::<i32>()
                                == AS_FUNC_IMPORTED)
                            {
                                {
                                    let mut i: u32 = (0i32 as u32);
                                    'cycle_2: while (i < array::get_length(
                                        (*this.add(AS_C_READER_MODULE).cast::<Ptr>())
                                            .add(AS_C_MODULE_BIND_INFORMATIONS),
                                    )) {
                                        'body_2: {
                                            let mut f: Ptr = *((*(array::Array::<Ptr>::at(
                                                (*this.add(AS_C_READER_MODULE).cast::<Ptr>())
                                                    .add(AS_C_MODULE_BIND_INFORMATIONS),
                                                i,
                                            ))
                                            .cast::<Ptr>())
                                            .add(S_BIND_INFO_IMPORTED_FUNCTION_SIGNATURE))
                                            .cast::<Ptr>();
                                            if ((((*func
                                                .add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE)
                                                .cast::<Ptr>()
                                                != *f
                                                    .add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE)
                                                    .cast::<Ptr>())
                                                || (*func
                                                    .add(AS_C_SCRIPT_FUNCTION_FUNC_TYPE)
                                                    .cast::<i32>()
                                                    != *f
                                                        .add(AS_C_SCRIPT_FUNCTION_FUNC_TYPE)
                                                        .cast::<i32>()))
                                                || (*func
                                                    .add(AS_C_SCRIPT_FUNCTION_NAME_SPACE)
                                                    .cast::<Ptr>()
                                                    != *f
                                                        .add(AS_C_SCRIPT_FUNCTION_NAME_SPACE)
                                                        .cast::<Ptr>()))
                                                || !super::as_scriptfunction::as_c_script_function_is_signature_equal(
                                                    func, f,
                                                ))
                                            {
                                                break 'body_2;
                                            }
                                            *(array::Array::<Ptr>::at(
                                                this.add(AS_C_READER_USED_FUNCTIONS),
                                                n,
                                            ))
                                            .cast::<Ptr>() = f;
                                            break 'cycle_2;
                                        }
                                        i = i.wrapping_add(1u32);
                                    }
                                }
                            } else {
                                if (*func.add(AS_C_SCRIPT_FUNCTION_FUNC_TYPE).cast::<i32>()
                                    == AS_FUNC_FUNCDEF)
                                {
                                    let mut funcs: Ptr =
                                        (*this.add(AS_C_READER_MODULE).cast::<Ptr>())
                                            .add(AS_C_MODULE_FUNC_DEFS);
                                    {
                                        let mut i_2: u32 = (0i32 as u32);
                                        'cycle_3: while (i_2 < array::get_length(funcs)) {
                                            'body_3: {
                                                let mut f_2: Ptr =
                                                    *((*array::Array::<Ptr>::at(funcs, i_2)
                                                        .cast::<Ptr>())
                                                    .add(AS_C_FUNCDEF_TYPE_FUNCDEF))
                                                    .cast::<Ptr>();
                                                if (((f_2.is_null() || super::as_string::ne(func.add(AS_C_SCRIPT_FUNCTION_NAME), f_2.add(AS_C_SCRIPT_FUNCTION_NAME)))
                                                    || !super::as_scriptfunction::as_c_script_function_is_signature_except_name_and_object_type_equal(func, f_2))
                                                    || (*((*array::Array::<Ptr>::at(funcs, i_2).cast::<Ptr>()).add(AS_C_FUNCDEF_TYPE_PARENT_CLASS)).cast::<Ptr>()
                                                        != parent_class))
                                                {
                                                    break 'body_3;
                                                }

                                                *(array::Array::<Ptr>::at(
                                                    this.add(AS_C_READER_USED_FUNCTIONS),
                                                    n,
                                                ))
                                                .cast::<Ptr>() = f_2;
                                                break 'cycle_3;
                                            }
                                            i_2 = i_2.wrapping_add(1u32);
                                        }
                                    }
                                } else {
                                    // TODO: optimize: Global functions should be searched for in module->globalFunctions
                                    // TODO: optimize: funcdefs should be searched for in module->funcDefs
                                    // TODO: optimize: object methods should be searched for directly in the object type
                                    {
                                        let mut i_3: u32 = (0i32 as u32);
                                        'cycle_4: while (i_3
                                            < array::get_length(
                                                (*this.add(AS_C_READER_MODULE).cast::<Ptr>())
                                                    .add(AS_C_MODULE_SCRIPT_FUNCTIONS),
                                            ))
                                        {
                                            'body_4: {
                                                let mut f_3: Ptr = *(array::Array::<Ptr>::at(
                                                    (*this.add(AS_C_READER_MODULE).cast::<Ptr>())
                                                        .add(AS_C_MODULE_SCRIPT_FUNCTIONS),
                                                    i_3,
                                                ))
                                                .cast::<Ptr>();
                                                if ((((*func.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>()
                                                    != *f_3.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>())
                                                    || (*func.add(AS_C_SCRIPT_FUNCTION_FUNC_TYPE).cast::<i32>() != *f_3.add(AS_C_SCRIPT_FUNCTION_FUNC_TYPE).cast::<i32>()))
                                                    || (*func.add(AS_C_SCRIPT_FUNCTION_NAME_SPACE).cast::<Ptr>() != *f_3.add(AS_C_SCRIPT_FUNCTION_NAME_SPACE).cast::<Ptr>()))
                                                    || !super::as_scriptfunction::as_c_script_function_is_signature_equal(func, f_3))
                                                {
                                                    break 'body_4;
                                                }
                                                *(array::Array::<Ptr>::at(
                                                    this.add(AS_C_READER_USED_FUNCTIONS),
                                                    n,
                                                ))
                                                .cast::<Ptr>() = f_3;
                                                break 'cycle_4;
                                            }
                                            i_3 = i_3.wrapping_add(1u32);
                                        }
                                    }
                                }
                            }
                        } else {
                            if ((c as i32) == (115i8 as i32)) {
                                // Look for shared entities in the engine, as they may not necessarily be part
                                // of the scope of the module if they have been inhereted from other modules.
                                if (*func.add(AS_C_SCRIPT_FUNCTION_FUNC_TYPE).cast::<i32>()
                                    == AS_FUNC_FUNCDEF)
                                {
                                    let mut funcs_2: Ptr =
                                        (*this.add(AS_C_READER_ENGINE).cast::<Ptr>())
                                            .add(AS_C_SCRIPT_ENGINE_FUNC_DEFS);
                                    {
                                        let mut i_4: u32 = (0i32 as u32);
                                        'cycle_5: while (i_4 < array::get_length(funcs_2)) {
                                            'body_5: {
                                                let mut f_4: Ptr =
                                                    *((*array::Array::<Ptr>::at(funcs_2, i_4)
                                                        .cast::<Ptr>())
                                                    .add(AS_C_FUNCDEF_TYPE_FUNCDEF))
                                                    .cast::<Ptr>();
                                                if (((f_4.is_null() || super::as_string::ne(func.add(AS_C_SCRIPT_FUNCTION_NAME), f_4.add(AS_C_SCRIPT_FUNCTION_NAME)))
                                                    || !super::as_scriptfunction::as_c_script_function_is_signature_except_name_and_object_type_equal(func, f_4))
                                                    || (*((*array::Array::<Ptr>::at(funcs_2, i_4).cast::<Ptr>()).add(AS_C_FUNCDEF_TYPE_PARENT_CLASS)).cast::<Ptr>()
                                                        != parent_class))
                                                {
                                                    break 'body_5;
                                                }

                                                *(array::Array::<Ptr>::at(
                                                    this.add(AS_C_READER_USED_FUNCTIONS),
                                                    n,
                                                ))
                                                .cast::<Ptr>() = f_4;
                                                break 'cycle_5;
                                            }
                                            i_4 = i_4.wrapping_add(1u32);
                                        }
                                    }
                                } else {
                                    {
                                        let mut i_5: u32 = (0i32 as u32);
                                        'cycle_6: while (i_5
                                            < array::get_length(
                                                (*this.add(AS_C_READER_ENGINE).cast::<Ptr>())
                                                    .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                                            ))
                                        {
                                            'body_6: {
                                                let mut f_5: Ptr = *(array::Array::<Ptr>::at(
                                                    (*this.add(AS_C_READER_ENGINE).cast::<Ptr>())
                                                        .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                                                    i_5,
                                                ))
                                                .cast::<Ptr>();
                                                if (((((f_5.is_null() || !super::dispatch::c_script_function_is_shared(f_5))
                                                    || (*func.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>()
                                                        != *f_5.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>()))
                                                    || (*func.add(AS_C_SCRIPT_FUNCTION_FUNC_TYPE).cast::<i32>() != *f_5.add(AS_C_SCRIPT_FUNCTION_FUNC_TYPE).cast::<i32>()))
                                                    || (*func.add(AS_C_SCRIPT_FUNCTION_NAME_SPACE).cast::<Ptr>() != *f_5.add(AS_C_SCRIPT_FUNCTION_NAME_SPACE).cast::<Ptr>()))
                                                    || !super::as_scriptfunction::as_c_script_function_is_signature_equal(func, f_5))
                                                {
                                                    break 'body_6;
                                                }
                                                *(array::Array::<Ptr>::at(
                                                    this.add(AS_C_READER_USED_FUNCTIONS),
                                                    n,
                                                ))
                                                .cast::<Ptr>() = f_5;
                                                break 'cycle_6;
                                            }
                                            i_5 = i_5.wrapping_add(1u32);
                                        }
                                    }
                                }
                            } else {
                                if (*func.add(AS_C_SCRIPT_FUNCTION_FUNC_TYPE).cast::<i32>()
                                    == AS_FUNC_FUNCDEF)
                                {
                                    // This is a funcdef (registered or shared)
                                    let mut funcs_3: Ptr =
                                        (*this.add(AS_C_READER_ENGINE).cast::<Ptr>())
                                            .add(AS_C_SCRIPT_ENGINE_FUNC_DEFS);
                                    {
                                        let mut i_6: u32 = (0i32 as u32);
                                        'cycle_7: while (i_6 < array::get_length(funcs_3)) {
                                            'body_7: {
                                                let mut f_6: Ptr =
                                                    *((*array::Array::<Ptr>::at(funcs_3, i_6)
                                                        .cast::<Ptr>())
                                                    .add(AS_C_FUNCDEF_TYPE_FUNCDEF))
                                                    .cast::<Ptr>();
                                                if (((f_6.is_null() || super::as_string::ne(func.add(AS_C_SCRIPT_FUNCTION_NAME), f_6.add(AS_C_SCRIPT_FUNCTION_NAME)))
                                                    || !super::as_scriptfunction::as_c_script_function_is_signature_except_name_and_object_type_equal(func, f_6))
                                                    || (*((*array::Array::<Ptr>::at(funcs_3, i_6).cast::<Ptr>()).add(AS_C_FUNCDEF_TYPE_PARENT_CLASS)).cast::<Ptr>()
                                                        != parent_class))
                                                {
                                                    break 'body_7;
                                                }

                                                *(array::Array::<Ptr>::at(
                                                    this.add(AS_C_READER_USED_FUNCTIONS),
                                                    n,
                                                ))
                                                .cast::<Ptr>() = f_6;
                                                break 'cycle_7;
                                            }
                                            i_6 = i_6.wrapping_add(1u32);
                                        }
                                    }
                                } else {
                                    if ((*(super::as_string::at(
                                        func.add(AS_C_SCRIPT_FUNCTION_NAME),
                                        (0i32 as u64),
                                    ))
                                    .cast::<i8>() as i32)
                                        == (36i8 as i32))
                                    {
                                        if (super::as_string::eq_c(
                                            func.add(AS_C_SCRIPT_FUNCTION_NAME),
                                            c_text(c"$beh0"),
                                        ) && !(*func
                                            .add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE)
                                            .cast::<Ptr>())
                                        .is_null())
                                        {
                                            // This is a class constructor, so we can search directly in the object type's constructors
                                            {
                                                let mut i_7: u32 = (0i32 as u32);
                                                'cycle_8: while (i_7
                                                    < array::get_length(
                                                        ((*func
                                                            .add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE)
                                                            .cast::<Ptr>())
                                                        .add(AS_C_OBJECT_TYPE_BEH))
                                                        .add(AS_S_TYPE_BEHAVIOUR_CONSTRUCTORS),
                                                    ))
                                                {
                                                    'body_8: {
                                                        let mut f_7: Ptr = *(array::Array::<Ptr>::at(
                                                            (*this.add(AS_C_READER_ENGINE).cast::<Ptr>()).add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                                                            (*(array::Array::<i32>::at(
                                                                ((*func.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>()).add(AS_C_OBJECT_TYPE_BEH))
                                                                    .add(AS_S_TYPE_BEHAVIOUR_CONSTRUCTORS),
                                                                i_7,
                                                            ))
                                                            .cast::<i32>() as u32),
                                                        ))
                                                        .cast::<Ptr>();
                                                        if (f_7.is_null() || !super::as_scriptfunction::as_c_script_function_is_signature_except_name_and_object_type_equal(func, f_7)) {
                                                            break 'body_8;
                                                        }
                                                        *(array::Array::<Ptr>::at(
                                                            this.add(AS_C_READER_USED_FUNCTIONS),
                                                            n,
                                                        ))
                                                        .cast::<Ptr>() = f_7;
                                                        break 'cycle_8;
                                                    }
                                                    i_7 = i_7.wrapping_add(1u32);
                                                }
                                            }
                                        } else {
                                            if (super::as_string::eq_c(
                                                func.add(AS_C_SCRIPT_FUNCTION_NAME),
                                                c_text(c"$fact"),
                                            ) || super::as_string::eq_c(
                                                func.add(AS_C_SCRIPT_FUNCTION_NAME),
                                                c_text(c"$beh3"),
                                            )) {
                                                // This is a factory (or stub), so look for the function in the return type's factories
                                                let mut obj_type: Ptr =
                                                    super::as_typeinfo::cast_to_object_type(
                                                        super::as_datatype::info(
                                                            func.add(
                                                                AS_C_SCRIPT_FUNCTION_RETURN_TYPE,
                                                            ),
                                                        ),
                                                    );
                                                if (!obj_type.is_null()) {
                                                    {
                                                        let mut i_8: u32 = (0i32 as u32);
                                                        'cycle_9: while (i_8
                                                            < array::get_length(
                                                                obj_type
                                                                    .add(AS_C_OBJECT_TYPE_BEH)
                                                                    .add(
                                                                    AS_S_TYPE_BEHAVIOUR_FACTORIES,
                                                                ),
                                                            ))
                                                        {
                                                            'body_9: {
                                                                let mut f_8: Ptr = *(array::Array::<Ptr>::at(
                                                                    (*this.add(AS_C_READER_ENGINE).cast::<Ptr>()).add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                                                                    (*(array::Array::<i32>::at(obj_type.add(AS_C_OBJECT_TYPE_BEH).add(AS_S_TYPE_BEHAVIOUR_FACTORIES), i_8))
                                                                        .cast::<i32>() as u32),
                                                                ))
                                                                .cast::<Ptr>();
                                                                if (f_8.is_null() || !super::as_scriptfunction::as_c_script_function_is_signature_except_name_and_object_type_equal(func, f_8)) {
                                                                    break 'body_9;
                                                                }
                                                                *(array::Array::<Ptr>::at(
                                                                    this.add(
                                                                        AS_C_READER_USED_FUNCTIONS,
                                                                    ),
                                                                    n,
                                                                ))
                                                                .cast::<Ptr>() = f_8;
                                                                break 'cycle_9;
                                                            }
                                                            i_8 = i_8.wrapping_add(1u32);
                                                        }
                                                    }
                                                }
                                            } else {
                                                if (super::as_string::eq_c(
                                                    func.add(AS_C_SCRIPT_FUNCTION_NAME),
                                                    c_text(c"$list"),
                                                )) {
                                                    // listFactory is used for both factory is global and returns a handle and constructor that is a method
                                                    let mut obj_type_2: Ptr = (if !(*func
                                                        .add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE)
                                                        .cast::<Ptr>())
                                                    .is_null()
                                                    {
                                                        *func
                                                            .add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE)
                                                            .cast::<Ptr>()
                                                    } else {
                                                        super::as_typeinfo::cast_to_object_type(
                                                            super::as_datatype::info(func.add(
                                                                AS_C_SCRIPT_FUNCTION_RETURN_TYPE,
                                                            )),
                                                        )
                                                    });
                                                    if (!obj_type_2.is_null()) {
                                                        let mut f_9: Ptr = *(array::Array::<Ptr>::at(
                                                            (*this.add(AS_C_READER_ENGINE).cast::<Ptr>()).add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                                                            (*obj_type_2.add(AS_C_OBJECT_TYPE_BEH).add(AS_S_TYPE_BEHAVIOUR_LIST_FACTORY).cast::<i32>() as u32),
                                                        ))
                                                        .cast::<Ptr>();
                                                        if (!f_9.is_null() && super::as_scriptfunction::as_c_script_function_is_signature_except_name_and_object_type_equal(func, f_9)) {
                                                            *(array::Array::<Ptr>::at(this.add(AS_C_READER_USED_FUNCTIONS), n)).cast::<Ptr>() = f_9;
                                                        }
                                                    }
                                                } else {
                                                    if (super::as_string::eq_c(
                                                        func.add(AS_C_SCRIPT_FUNCTION_NAME),
                                                        c_text(c"$beh2"),
                                                    )) {
                                                        // This is a destructor, so check the object type's destructor
                                                        let mut obj_type_3: Ptr = *func
                                                            .add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE)
                                                            .cast::<Ptr>();
                                                        if (!obj_type_3.is_null()) {
                                                            let mut f_10: Ptr = *(array::Array::<Ptr>::at(
                                                                (*this.add(AS_C_READER_ENGINE).cast::<Ptr>()).add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                                                                (*obj_type_3.add(AS_C_OBJECT_TYPE_BEH).add(AS_S_TYPE_BEHAVIOUR_DESTRUCT).cast::<i32>() as u32),
                                                            ))
                                                            .cast::<Ptr>();
                                                            if (!f_10.is_null() && super::as_scriptfunction::as_c_script_function_is_signature_except_name_and_object_type_equal(func, f_10)) {
                                                                *(array::Array::<Ptr>::at(this.add(AS_C_READER_USED_FUNCTIONS), n)).cast::<Ptr>() = f_10;
                                                            }
                                                        }
                                                    } else {
                                                        if (super::as_string::eq_c(
                                                            func.add(AS_C_SCRIPT_FUNCTION_NAME),
                                                            c_text(c"$beh4"),
                                                        )) {
                                                            // This is a list factory, so check the return type's list factory
                                                            let mut obj_type_4: Ptr =
                                                                super::as_typeinfo::cast_to_object_type(super::as_datatype::info(func.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE)));
                                                            if (!obj_type_4.is_null()) {
                                                                let mut f_11: Ptr = *(array::Array::<Ptr>::at(
                                                                    (*this.add(AS_C_READER_ENGINE).cast::<Ptr>()).add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                                                                    (*obj_type_4.add(AS_C_OBJECT_TYPE_BEH).add(AS_S_TYPE_BEHAVIOUR_LIST_FACTORY).cast::<i32>() as u32),
                                                                ))
                                                                .cast::<Ptr>();
                                                                if (!f_11.is_null() && super::as_scriptfunction::as_c_script_function_is_signature_except_name_and_object_type_equal(func, f_11)) {
                                                                    *(array::Array::<Ptr>::at(this.add(AS_C_READER_USED_FUNCTIONS), n)).cast::<Ptr>() = f_11;
                                                                }
                                                            }
                                                        } else {
                                                            if (super::as_string::eq_c(
                                                                func.add(AS_C_SCRIPT_FUNCTION_NAME),
                                                                c_text(c"$dlgte"),
                                                            )) {
                                                                // This is the delegate factory
                                                                let mut f_12: Ptr = {
                                                                    let mut tmp = std::pin::pin!(
                                                                        Storage::<24>::new(Some(
                                                                            as_string::destroy
                                                                        ))
                                                                    );
                                                                    super::symbols::first(
                                                                        (*this.add(AS_C_READER_ENGINE).cast::<Ptr>()).add(AS_C_SCRIPT_ENGINE_REGISTERED_GLOBAL_FUNCS),
                                                                        *(array::Array::<Ptr>::at(
                                                                            (*this.add(AS_C_READER_ENGINE).cast::<Ptr>()).add(AS_C_SCRIPT_ENGINE_NAME_SPACES),
                                                                            (0i32 as u32),
                                                                        ))
                                                                        .cast::<Ptr>(),
                                                                        tmp.create(|dst| {
                                                                            super::as_string::from_c(dst, c_text(c"$dlgte"));
                                                                        }),
                                                                    )
                                                                };

                                                                *(array::Array::<Ptr>::at(
                                                                    this.add(
                                                                        AS_C_READER_USED_FUNCTIONS,
                                                                    ),
                                                                    n,
                                                                ))
                                                                .cast::<Ptr>() = f_12;
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    } else {
                                        if (*func
                                            .add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE)
                                            .cast::<Ptr>())
                                        .is_null()
                                        {
                                            // This is a global function
                                            let mut funcs_4: Ptr = super::symbols::indexes(
                                                (*this.add(AS_C_READER_ENGINE).cast::<Ptr>()).add(
                                                    AS_C_SCRIPT_ENGINE_REGISTERED_GLOBAL_FUNCS,
                                                ),
                                                *func
                                                    .add(AS_C_SCRIPT_FUNCTION_NAME_SPACE)
                                                    .cast::<Ptr>(),
                                                func.add(AS_C_SCRIPT_FUNCTION_NAME),
                                            );
                                            {
                                                let mut i_9: u32 = (0i32 as u32);
                                                'cycle_10: while (i_9 < array::get_length(funcs_4))
                                                {
                                                    'body_10: {
                                                        let mut f_13: Ptr = super::symbols::get(
                                                            (*this.add(AS_C_READER_ENGINE).cast::<Ptr>()).add(AS_C_SCRIPT_ENGINE_REGISTERED_GLOBAL_FUNCS),
                                                            *array::Array::<u32>::at(funcs_4, i_9).cast::<u32>(),
                                                        );
                                                        if (f_13.is_null() || !super::as_scriptfunction::as_c_script_function_is_signature_except_name_and_object_type_equal(func, f_13)) {
                                                            break 'body_10;
                                                        }
                                                        *(array::Array::<Ptr>::at(
                                                            this.add(AS_C_READER_USED_FUNCTIONS),
                                                            n,
                                                        ))
                                                        .cast::<Ptr>() = f_13;
                                                        break 'cycle_10;
                                                    }
                                                    i_9 = i_9.wrapping_add(1u32);
                                                }
                                            }
                                        } else {
                                            if (!(*func
                                                .add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE)
                                                .cast::<Ptr>())
                                            .is_null())
                                            {
                                                // It is a class member, so we can search directly in the object type's members
                                                // TODO: virtual function is different that implemented method
                                                {
                                                    let mut i_10: u32 = (0i32 as u32);
                                                    'cycle_11: while (i_10 < array::get_length(
                                                        (*func
                                                            .add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE)
                                                            .cast::<Ptr>())
                                                        .add(AS_C_OBJECT_TYPE_METHODS),
                                                    )) {
                                                        'body_11: {
                                                            let mut f_14: Ptr = *(array::Array::<Ptr>::at(
                                                                (*this.add(AS_C_READER_ENGINE).cast::<Ptr>()).add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                                                                (*(array::Array::<i32>::at(
                                                                    (*func.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>()).add(AS_C_OBJECT_TYPE_METHODS),
                                                                    i_10,
                                                                ))
                                                                .cast::<i32>() as u32),
                                                            ))
                                                            .cast::<Ptr>();
                                                            if (f_14.is_null() || !super::as_scriptfunction::as_c_script_function_is_signature_equal(func, f_14)) {
                                                                break 'body_11;
                                                            }
                                                            *(array::Array::<Ptr>::at(
                                                                this.add(
                                                                    AS_C_READER_USED_FUNCTIONS,
                                                                ),
                                                                n,
                                                            ))
                                                            .cast::<Ptr>() = f_14;
                                                            break 'cycle_11;
                                                        }
                                                        i_10 = i_10.wrapping_add(1u32);
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                                if (*(array::Array::<Ptr>::at(
                                    this.add(AS_C_READER_USED_FUNCTIONS),
                                    n,
                                ))
                                .cast::<Ptr>())
                                .is_null()
                                {
                                    // TODO: clean up: This part of the code should never happen. All functions should
                                    // be found in the above logic. The only valid reason to come here
                                    // is if the bytecode is wrong and the function doesn't exist anyway.
                                    // This loop is kept temporarily until we can be certain all scenarios
                                    // are covered.
                                    {
                                        let mut i_11: u32 = (0i32 as u32);
                                        'cycle_12: while (i_11
                                            < array::get_length(
                                                (*this.add(AS_C_READER_ENGINE).cast::<Ptr>())
                                                    .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                                            ))
                                        {
                                            'body_12: {
                                                let mut f_15: Ptr = *(array::Array::<Ptr>::at(
                                                    (*this.add(AS_C_READER_ENGINE).cast::<Ptr>())
                                                        .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                                                    i_11,
                                                ))
                                                .cast::<Ptr>();
                                                if (((f_15.is_null()
                                                    || (*func.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>()
                                                        != *f_15.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>()))
                                                    || (*func.add(AS_C_SCRIPT_FUNCTION_NAME_SPACE).cast::<Ptr>() != *f_15.add(AS_C_SCRIPT_FUNCTION_NAME_SPACE).cast::<Ptr>()))
                                                    || !super::as_scriptfunction::as_c_script_function_is_signature_equal(func, f_15))
                                                {
                                                    break 'body_12;
                                                }
                                                *(array::Array::<Ptr>::at(
                                                    this.add(AS_C_READER_USED_FUNCTIONS),
                                                    n,
                                                ))
                                                .cast::<Ptr>() = f_15;
                                                break 'cycle_12;
                                            }
                                            i_11 = i_11.wrapping_add(1u32);
                                        }
                                    }
                                }
                            }
                        }
                        // Set the type to dummy so it won't try to release the id
                        *func.add(AS_C_SCRIPT_FUNCTION_FUNC_TYPE).cast::<i32>() = AS_FUNC_DUMMY;
                        if (*(array::Array::<Ptr>::at(this.add(AS_C_READER_USED_FUNCTIONS), n))
                            .cast::<Ptr>())
                        .is_null()
                        {
                            self::as_c_reader_error(this, c_text(c"LoadByteCode failed. The bytecode is invalid. Number of bytes read from stream: %d"));
                            return;
                        }
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
    }
}

// asCReader::ReadFunctionSignature
#[unsafe(export_name = "_ZN9asCReader21ReadFunctionSignatureEP17asCScriptFunctionPP13asCObjectType")]
pub(crate) unsafe extern "C" fn as_c_reader_read_function_signature(
    this: Ptr,
    mut func: Ptr,
    mut parent_class: Ptr,
) {
    unsafe {
        let mut i: u32 = 0u32;
        let mut count: u32 = 0u32;
        let mut dt_storage = std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
        let dt = dt_storage.create(|dst| {
            super::as_datatype::init(dst);
        });
        let mut num: i32 = 0i32;
        self::as_c_reader_read_string(this, func.add(AS_C_SCRIPT_FUNCTION_NAME));
        if (super::as_string::eq_c(func.add(AS_C_SCRIPT_FUNCTION_NAME), c_text(c"$dlgte"))) {
            // It's not necessary to read anymore, everything is known
            let mut f: Ptr = {
                let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                super::symbols::first(
                    (*this.add(AS_C_READER_ENGINE).cast::<Ptr>())
                        .add(AS_C_SCRIPT_ENGINE_REGISTERED_GLOBAL_FUNCS),
                    *(array::Array::<Ptr>::at(
                        (*this.add(AS_C_READER_ENGINE).cast::<Ptr>())
                            .add(AS_C_SCRIPT_ENGINE_NAME_SPACES),
                        (0i32 as u32),
                    ))
                    .cast::<Ptr>(),
                    tmp.create(|dst| {
                        super::as_string::from_c(dst, c_text(c"$dlgte"));
                    }),
                )
            };

            super::as_datatype::as_c_data_type_assign(
                func.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE),
                f.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE),
            );
            array::Array::<array::DataType>::assign(
                func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                f.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
            );
            array::Array::<u32>::assign(
                func.add(AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS),
                f.add(AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS),
            );
            *func.add(AS_C_SCRIPT_FUNCTION_FUNC_TYPE).cast::<i32>() =
                *f.add(AS_C_SCRIPT_FUNCTION_FUNC_TYPE).cast::<i32>();
            array::Array::<Ptr>::assign(
                func.add(AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS),
                f.add(AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS),
            );
            *func.add(AS_C_SCRIPT_FUNCTION_NAME_SPACE).cast::<Ptr>() =
                *f.add(AS_C_SCRIPT_FUNCTION_NAME_SPACE).cast::<Ptr>();
            return;
        }
        self::as_c_reader_read_data_type(this, func.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE));
        count = self::as_c_reader_read_encoded_u_int(this);
        if (count > (256i32 as u32)) {
            // Too many arguments, must be something wrong in the file
            self::as_c_reader_error(this, c_text(c"LoadByteCode failed. The bytecode is invalid. Number of bytes read from stream: %d"));
            return;
        }
        array::Array::<array::DataType>::allocate(
            func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
            count,
            false,
        );
        {
            i = (0i32 as u32);
            while (i < count) {
                {
                    self::as_c_reader_read_data_type(this, dt);
                    array::Array::<array::DataType>::push_last(
                        func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                        dt,
                    );
                }
                i = i.wrapping_add(1u32);
            }
        }
        array::Array::<u32>::set_length(
            func.add(AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS),
            array::get_length(func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES)),
        );
        if (array::get_length(func.add(AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS))
            != array::get_length(func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES)))
        {
            // Out of memory
            *this.add(AS_C_READER_ERROR).cast::<bool>() = true;
            return;
        }
        super::records::fill(
            array::address_of(func.add(AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS)),
            0i32,
            4u64.wrapping_mul(
                (array::get_length(func.add(AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS)) as u64),
            ),
        );
        count = self::as_c_reader_read_encoded_u_int(this);
        if (count > array::get_length(func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES))) {
            // Cannot be more than the number of arguments
            self::as_c_reader_error(this, c_text(c"LoadByteCode failed. The bytecode is invalid. Number of bytes read from stream: %d"));
            return;
        }
        {
            i = (0i32 as u32);
            while (i < count) {
                {
                    num = (self::as_c_reader_read_encoded_u_int(this) as i32);
                    *(array::Array::<u32>::at(func.add(AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS), i))
                        .cast::<u32>() = (num as u32);
                }
                i = i.wrapping_add(1u32);
            }
        }
        *func.add(AS_C_SCRIPT_FUNCTION_FUNC_TYPE).cast::<i32>() =
            (self::as_c_reader_read_encoded_u_int(this) as i32);
        // Read the default args, from last to first
        count = self::as_c_reader_read_encoded_u_int(this);
        if (count > array::get_length(func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES))) {
            // Cannot be more than the number of arguments
            self::as_c_reader_error(this, c_text(c"LoadByteCode failed. The bytecode is invalid. Number of bytes read from stream: %d"));
            return;
        }
        if (count != 0u32) {
            array::Array::<Ptr>::set_length(
                func.add(AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS),
                array::get_length(func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES)),
            );
            if (array::get_length(func.add(AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS))
                != array::get_length(func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES)))
            {
                // Out of memory
                *this.add(AS_C_READER_ERROR).cast::<bool>() = true;
                return;
            }
            super::records::fill(
                array::address_of(func.add(AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS)),
                0i32,
                8u64.wrapping_mul(
                    (array::get_length(func.add(AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS)) as u64),
                ),
            );
            {
                i = (0i32 as u32);
                while (i < count) {
                    {
                        let mut str_value: Ptr = {
                            let placement = as_memory::allocate(24u64);
                            super::as_string::init(placement);
                            placement
                        };
                        if str_value.is_null() {
                            // Out of memory
                            *this.add(AS_C_READER_ERROR).cast::<bool>() = true;
                            return;
                        }
                        *(array::Array::<Ptr>::at(
                            func.add(AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS),
                            ((array::get_length(func.add(AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS)))
                                .wrapping_sub(1i32 as u32))
                            .wrapping_sub(i),
                        ))
                        .cast::<Ptr>() = str_value;
                        self::as_c_reader_read_string(this, str_value);
                    }
                    i = i.wrapping_add(1u32);
                }
            }
        }
        *func.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>() =
            super::as_typeinfo::cast_to_object_type(self::as_c_reader_read_type_info(this));
        if (!(*func.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>()).is_null()) {
            super::dispatch::c_type_info_add_ref_internal(
                *func.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>(),
            );
            let mut b: u8 = 0u8;
            self::as_c_reader_read_data(this, (&raw mut b).cast::<u8>(), (1i32 as u32));
            super::as_scriptfunction::set_trait::<4>(func, ((b as i32) & 1i32) != 0i32);
            super::as_scriptfunction::set_trait::<8>(func, ((b as i32) & 2i32) != 0i32);
            super::as_scriptfunction::set_trait::<16>(func, ((b as i32) & 4i32) != 0i32);
            *func.add(AS_C_SCRIPT_FUNCTION_NAME_SPACE).cast::<Ptr>() = *(array::Array::<Ptr>::at(
                (*this.add(AS_C_READER_ENGINE).cast::<Ptr>()).add(AS_C_SCRIPT_ENGINE_NAME_SPACES),
                (0i32 as u32),
            ))
            .cast::<Ptr>();
        } else {
            if (*func.add(AS_C_SCRIPT_FUNCTION_FUNC_TYPE).cast::<i32>() == AS_FUNC_FUNCDEF) {
                let mut b_2: u8 = 0u8;
                self::as_c_reader_read_data(this, (&raw mut b_2).cast::<u8>(), (1i32 as u32));
                if ((b_2 as i32) == (110i8 as i32)) {
                    let mut ns_storage =
                        std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                    let ns = ns_storage.create(|dst| {
                        super::as_string::init(dst);
                    });
                    self::as_c_reader_read_string(this, ns);
                    *func.add(AS_C_SCRIPT_FUNCTION_NAME_SPACE).cast::<Ptr>() =
                        super::as_scriptengine::as_c_script_engine_add_name_space(
                            *this.add(AS_C_READER_ENGINE).cast::<Ptr>(),
                            super::as_string::address(ns),
                        );
                } else {
                    if ((b_2 as i32) == (111i8 as i32)) {
                        *func.add(AS_C_SCRIPT_FUNCTION_NAME_SPACE).cast::<Ptr>() = null_mut::<u8>();
                        if (!parent_class.is_null()) {
                            *parent_class.cast::<Ptr>() = super::as_typeinfo::cast_to_object_type(
                                self::as_c_reader_read_type_info(this),
                            );
                        } else {
                            *this.add(AS_C_READER_ERROR).cast::<bool>() = true;
                        }
                    } else {
                        *this.add(AS_C_READER_ERROR).cast::<bool>() = true;
                    }
                }
            } else {
                let mut ns_2_storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                let ns_2 = ns_2_storage.create(|dst| {
                    super::as_string::init(dst);
                });
                self::as_c_reader_read_string(this, ns_2);
                *func.add(AS_C_SCRIPT_FUNCTION_NAME_SPACE).cast::<Ptr>() =
                    super::as_scriptengine::as_c_script_engine_add_name_space(
                        *this.add(AS_C_READER_ENGINE).cast::<Ptr>(),
                        super::as_string::address(ns_2),
                    );
            }
        }
    }
}

// asCReader::ReadFunction
#[unsafe(export_name = "_ZN9asCReader12ReadFunctionERbbbbPb")]
pub(crate) unsafe extern "C" fn as_c_reader_read_function(
    this: Ptr,
    mut is_new: Ptr,
    mut add_to_module: bool,
    mut add_to_engine: bool,
    mut add_to_gc: bool,
    mut is_external: Ptr,
) -> Ptr {
    unsafe {
        *is_new.cast::<bool>() = false;
        if (!is_external.is_null()) {
            *is_external.cast::<bool>() = false;
        }
        if (*this.add(AS_C_READER_ERROR).cast::<bool>()) {
            return null_mut::<u8>();
        }
        let mut c: i8 = 0i8;
        self::as_c_reader_read_data(this, (&raw mut c).cast::<u8>(), (1i32 as u32));
        if ((c as i32) == (0i8 as i32)) {
            // There is no function, so return a null pointer
            return null_mut::<u8>();
        }
        if ((c as i32) == (114i8 as i32)) {
            // This is a reference to a previously saved function
            let mut index: u32 = self::as_c_reader_read_encoded_u_int(this);
            if (index < array::get_length(this.add(AS_C_READER_SAVED_FUNCTIONS))) {
                return *(array::Array::<Ptr>::at(this.add(AS_C_READER_SAVED_FUNCTIONS), index))
                    .cast::<Ptr>();
            } else {
                self::as_c_reader_error(this, c_text(c"LoadByteCode failed. The bytecode is invalid. Number of bytes read from stream: %d"));
                return null_mut::<u8>();
            }
        }
        // Load the new function
        *is_new.cast::<bool>() = true;
        let mut func: Ptr = {
            let placement = as_memory::allocate(344u64);
            ffi::init_as_c_script_function(
                placement,
                *this.add(AS_C_READER_ENGINE).cast::<Ptr>(),
                null_mut::<u8>(),
                AS_FUNC_DUMMY,
            );
            placement
        };
        if func.is_null() {
            // Out of memory
            *this.add(AS_C_READER_ERROR).cast::<bool>() = true;
            return null_mut::<u8>();
        }
        array::Array::<Ptr>::push_last(
            this.add(AS_C_READER_SAVED_FUNCTIONS),
            (&raw mut func).cast::<u8>(),
        );
        let mut i: i32 = 0i32;
        let mut count: i32 = 0i32;
        let mut dt_storage = std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
        let dt = dt_storage.create(|dst| {
            super::as_datatype::init(dst);
        });
        let mut num: i32 = 0i32;
        let mut parent_class: Ptr = null_mut::<u8>();
        self::as_c_reader_read_function_signature(this, func, (&raw mut parent_class).cast::<u8>());
        if (*this.add(AS_C_READER_ERROR).cast::<bool>()) {
            super::as_scriptfunction::as_c_script_function_destroy_half_created(func);
            return null_mut::<u8>();
        }
        if (*func.add(AS_C_SCRIPT_FUNCTION_FUNC_TYPE).cast::<i32>() == AS_FUNC_SCRIPT) {
            let mut bits: i8 = 0i8;
            self::as_c_reader_read_data(this, (&raw mut bits).cast::<u8>(), (1i32 as u32));
            super::as_scriptfunction::set_trait::<128>(func, ((bits as i32) & 1i32) != 0i32);
            *func
                .add(AS_C_SCRIPT_FUNCTION_DONT_CLEAN_UP_ON_EXCEPTION)
                .cast::<bool>() = ((bits as i32) & 2i32) != 0i32;
            if ((((bits as i32) & 4i32) != 0i32) && !is_external.is_null()) {
                *is_external.cast::<bool>() = true;
            }
            // for external shared functions the rest is not needed
            if (!(((bits as i32) & 4i32) != 0i32)) {
                super::as_scriptfunction::as_c_script_function_allocate_script_function_data(func);
                if (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>()).is_null() {
                    // Out of memory
                    *this.add(AS_C_READER_ERROR).cast::<bool>() = true;
                    super::as_scriptfunction::as_c_script_function_destroy_half_created(func);
                    return null_mut::<u8>();
                }
                if (add_to_gc && !add_to_module) {
                    ffi::as_c_garbage_collector_add_script_object_to_gc(
                        (*this.add(AS_C_READER_ENGINE).cast::<Ptr>()).add(AS_C_SCRIPT_ENGINE_GC),
                        func,
                        (*this.add(AS_C_READER_ENGINE).cast::<Ptr>())
                            .add(AS_C_SCRIPT_ENGINE_FUNCTION_BEHAVIOURS),
                    );
                }
                self::as_c_reader_read_byte_code(this, func);
                *((*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                    .add(SCRIPT_FUNCTION_DATA_VARIABLE_SPACE))
                .cast::<u32>() = self::as_c_reader_read_encoded_u_int(this);
                count = (self::as_c_reader_read_encoded_u_int(this) as i32);
                array::Array::<i32>::allocate(
                    (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                        .add(SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_POS),
                    (count as u32),
                    false,
                );
                array::Array::<Ptr>::allocate(
                    (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                        .add(SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_TYPES),
                    (count as u32),
                    false,
                );
                {
                    i = 0i32;
                    while (i < count) {
                        {
                            {
                                let mut tmp = std::pin::pin!(Storage::<8>::new(None));
                                array::Array::<Ptr>::push_last(
                                    (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                                        .add(SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_TYPES),
                                    tmp.put(self::as_c_reader_read_type_info(this)),
                                );
                            }
                            num = (self::as_c_reader_read_encoded_u_int(this) as i32);
                            array::Array::<i32>::push_last(
                                (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                                    .add(SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_POS),
                                (&raw mut num).cast::<u8>(),
                            );
                            if (*this.add(AS_C_READER_ERROR).cast::<bool>()) {
                                // No need to continue (the error has already been reported before)
                                super::as_scriptfunction::as_c_script_function_destroy_half_created(
                                    func,
                                );
                                return null_mut::<u8>();
                            }
                        }
                        i = i.wrapping_add(1i32);
                    }
                }
                if (count > 0i32) {
                    *((*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                        .add(SCRIPT_FUNCTION_DATA_OBJ_VARIABLES_ON_HEAP))
                    .cast::<u32>() = self::as_c_reader_read_encoded_u_int(this);
                } else {
                    *((*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                        .add(SCRIPT_FUNCTION_DATA_OBJ_VARIABLES_ON_HEAP))
                    .cast::<u32>() = (0i32 as u32);
                }
                let mut length: i32 = (self::as_c_reader_read_encoded_u_int(this) as i32);
                super::array::Array::<super::array::Record<12>>::set_length(
                    (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                        .add(SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_INFO),
                    (length as u32),
                );
                {
                    i = 0i32;
                    while (i < length) {
                        {
                            *((super::array::raw_at::<12>(
                                (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                                    .add(SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_INFO),
                                (i as u32),
                            ))
                            .add(AS_S_OBJECT_VARIABLE_INFO_PROGRAM_POS))
                            .cast::<u32>() = self::as_c_reader_read_encoded_u_int(this);
                            *((super::array::raw_at::<12>(
                                (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                                    .add(SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_INFO),
                                (i as u32),
                            ))
                            .add(AS_S_OBJECT_VARIABLE_INFO_VARIABLE_OFFSET))
                            .cast::<i32>() = (self::as_c_reader_read_encoded_u_int(this) as i32);
                            let mut option: u32 = self::as_c_reader_read_encoded_u_int(this);
                            *((super::array::raw_at::<12>(
                                (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                                    .add(SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_INFO),
                                (i as u32),
                            ))
                            .add(AS_S_OBJECT_VARIABLE_INFO_OPTION))
                            .cast::<u32>() = option;
                            if (((((option as i32) != (AS_OBJ_INIT as i32))
                                && ((option as i32) != (AS_OBJ_UNINIT as i32)))
                                && ((option as i32) != (AS_BLOCK_BEGIN as i32)))
                                && ((option as i32) != (AS_BLOCK_END as i32)))
                            {
                                *this.add(AS_C_READER_ERROR).cast::<bool>() = true;
                                super::as_scriptfunction::as_c_script_function_destroy_half_created(
                                    func,
                                );
                                return null_mut::<u8>();
                            }
                        }
                        i = i.wrapping_add(1i32);
                    }
                }
                if (!(*this.add(AS_C_READER_NO_DEBUG_INFO).cast::<bool>())) {
                    length = (self::as_c_reader_read_encoded_u_int(this) as i32);
                    array::Array::<i32>::set_length(
                        (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                            .add(SCRIPT_FUNCTION_DATA_LINE_NUMBERS),
                        (length as u32),
                    );
                    if ((array::get_length(
                        (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                            .add(SCRIPT_FUNCTION_DATA_LINE_NUMBERS),
                    ) as i32)
                        != length)
                    {
                        // Out of memory
                        *this.add(AS_C_READER_ERROR).cast::<bool>() = true;
                        super::as_scriptfunction::as_c_script_function_destroy_half_created(func);
                        return null_mut::<u8>();
                    }
                    {
                        i = 0i32;
                        while (i < length) {
                            {
                                *(array::Array::<i32>::at(
                                    (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                                        .add(SCRIPT_FUNCTION_DATA_LINE_NUMBERS),
                                    (i as u32),
                                ))
                                .cast::<i32>() =
                                    (self::as_c_reader_read_encoded_u_int(this) as i32);
                            }
                            i = i.wrapping_add(1i32);
                        }
                    }
                    // Read the array of script sections
                    length = (self::as_c_reader_read_encoded_u_int(this) as i32);
                    array::Array::<i32>::set_length(
                        (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                            .add(SCRIPT_FUNCTION_DATA_SECTION_IDXS),
                        (length as u32),
                    );
                    if ((array::get_length(
                        (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                            .add(SCRIPT_FUNCTION_DATA_SECTION_IDXS),
                    ) as i32)
                        != length)
                    {
                        // Out of memory
                        *this.add(AS_C_READER_ERROR).cast::<bool>() = true;
                        super::as_scriptfunction::as_c_script_function_destroy_half_created(func);
                        return null_mut::<u8>();
                    }
                    {
                        i = 0i32;
                        while (i < length) {
                            {
                                if ((i & 1i32) == 0i32) {
                                    *(array::Array::<i32>::at(
                                        (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                                            .add(SCRIPT_FUNCTION_DATA_SECTION_IDXS),
                                        (i as u32),
                                    ))
                                    .cast::<i32>() =
                                        (self::as_c_reader_read_encoded_u_int(this) as i32);
                                } else {
                                    let mut str_value_storage = std::pin::pin!(Storage::<24>::new(
                                        Some(as_string::destroy)
                                    ));
                                    let str_value = str_value_storage.create(|dst| {
                                        super::as_string::init(dst);
                                    });
                                    self::as_c_reader_read_string(this, str_value);
                                    *(array::Array::<i32>::at(
                                        (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                                            .add(SCRIPT_FUNCTION_DATA_SECTION_IDXS),
                                        (i as u32),
                                    ))
                                    .cast::<i32>() =
                                        super::as_scriptengine::as_c_script_engine_get_script_section_name_index(
                                            *this.add(AS_C_READER_ENGINE).cast::<Ptr>(),
                                            super::as_string::address(str_value),
                                        );
                                }
                            }
                            i = i.wrapping_add(1i32);
                        }
                    }
                }
                // Read the variable information
                if (!(*this.add(AS_C_READER_NO_DEBUG_INFO).cast::<bool>())) {
                    length = (self::as_c_reader_read_encoded_u_int(this) as i32);
                    array::Array::<Ptr>::allocate(
                        (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                            .add(SCRIPT_FUNCTION_DATA_VARIABLES),
                        (length as u32),
                        false,
                    );
                    {
                        i = 0i32;
                        while (i < length) {
                            {
                                let mut var: Ptr = {
                                    let placement = as_memory::allocate(56u64);
                                    super::records::typed::<56, 0, 24>(placement);
                                    placement
                                };
                                if var.is_null() {
                                    // Out of memory
                                    *this.add(AS_C_READER_ERROR).cast::<bool>() = true;
                                    super::as_scriptfunction::as_c_script_function_destroy_half_created(func);
                                    return null_mut::<u8>();
                                }
                                array::Array::<Ptr>::push_last(
                                    (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                                        .add(SCRIPT_FUNCTION_DATA_VARIABLES),
                                    (&raw mut var).cast::<u8>(),
                                );
                                *var.add(AS_S_SCRIPT_VARIABLE_DECLARED_AT_PROGRAM_POS)
                                    .cast::<u32>() = self::as_c_reader_read_encoded_u_int(this);
                                *var.add(AS_S_SCRIPT_VARIABLE_STACK_OFFSET).cast::<i32>() =
                                    (self::as_c_reader_read_encoded_u_int(this) as i32);
                                self::as_c_reader_read_string(
                                    this,
                                    var.add(AS_S_SCRIPT_VARIABLE_NAME),
                                );
                                self::as_c_reader_read_data_type(
                                    this,
                                    var.add(AS_S_SCRIPT_VARIABLE_TYPE),
                                );
                                if (*this.add(AS_C_READER_ERROR).cast::<bool>()) {
                                    // No need to continue (the error has already been reported before)
                                    super::as_scriptfunction::as_c_script_function_destroy_half_created(func);
                                    return null_mut::<u8>();
                                }
                            }
                            i = i.wrapping_add(1i32);
                        }
                    }
                }
                // Read script section name
                if (!(*this.add(AS_C_READER_NO_DEBUG_INFO).cast::<bool>())) {
                    let mut name_storage =
                        std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                    let name = name_storage.create(|dst| {
                        super::as_string::init(dst);
                    });
                    self::as_c_reader_read_string(this, name);
                    *((*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                        .add(SCRIPT_FUNCTION_DATA_SCRIPT_SECTION_IDX))
                    .cast::<i32>() =
                        super::as_scriptengine::as_c_script_engine_get_script_section_name_index(
                            *this.add(AS_C_READER_ENGINE).cast::<Ptr>(),
                            super::as_string::address(name),
                        );
                    *((*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                        .add(SCRIPT_FUNCTION_DATA_DECLARED_AT))
                    .cast::<i32>() = (self::as_c_reader_read_encoded_u_int(this) as i32);
                }
                // Read parameter names
                if (!(*this.add(AS_C_READER_NO_DEBUG_INFO).cast::<bool>())) {
                    let mut count_param: u32 =
                        (self::as_c_reader_read_encoded_u_int64(this) as u32);
                    if (count_param
                        > array::get_length(func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES)))
                    {
                        *this.add(AS_C_READER_ERROR).cast::<bool>() = true;
                        super::as_scriptfunction::as_c_script_function_destroy_half_created(func);
                        return null_mut::<u8>();
                    }
                    array::Array::<array::Text>::set_length(
                        func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_NAMES),
                        count_param,
                    );
                    {
                        let mut n: u32 = (0i32 as u32);
                        while (n < count_param) {
                            {
                                self::as_c_reader_read_string(
                                    this,
                                    array::Array::<array::Text>::at(
                                        func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_NAMES),
                                        n,
                                    ),
                                );
                            }
                            n = n.wrapping_add(1u32);
                        }
                    }
                }
            }
        } else {
            if ((*func.add(AS_C_SCRIPT_FUNCTION_FUNC_TYPE).cast::<i32>() == AS_FUNC_VIRTUAL)
                || (*func.add(AS_C_SCRIPT_FUNCTION_FUNC_TYPE).cast::<i32>() == AS_FUNC_INTERFACE))
            {
                *func.add(AS_C_SCRIPT_FUNCTION_VF_TABLE_IDX).cast::<i32>() =
                    (self::as_c_reader_read_encoded_u_int(this) as i32);
            } else {
                if (*func.add(AS_C_SCRIPT_FUNCTION_FUNC_TYPE).cast::<i32>() == AS_FUNC_FUNCDEF) {
                    let mut bits_2: u8 = 0u8;
                    self::as_c_reader_read_data(
                        this,
                        (&raw mut bits_2).cast::<u8>(),
                        (1i32 as u32),
                    );
                    if (((bits_2 as i32) & 1i32) != 0i32) {
                        super::as_scriptfunction::set_trait::<128>(func, true);
                    }
                    if ((((bits_2 as i32) & 2i32) != 0i32) && !is_external.is_null()) {
                        *is_external.cast::<bool>() = true;
                    }
                    // The asCFuncdefType constructor adds itself to the func->funcdefType member
                    let mut fdt: Ptr = {
                        let placement = as_memory::allocate(136u64);
                        ffi::init_as_c_funcdef_type(
                            placement,
                            *this.add(AS_C_READER_ENGINE).cast::<Ptr>(),
                            func,
                        );
                        placement
                    };
                    *fdt.add(AS_C_FUNCDEF_TYPE_PARENT_CLASS).cast::<Ptr>() = parent_class;
                }
            }
        }
        if add_to_module {
            // The refCount is already 1
            array::Array::<Ptr>::push_last(
                (*this.add(AS_C_READER_MODULE).cast::<Ptr>()).add(AS_C_MODULE_SCRIPT_FUNCTIONS),
                (&raw mut func).cast::<u8>(),
            );
            *func.add(AS_C_SCRIPT_FUNCTION_MODULE).cast::<Ptr>() =
                *this.add(AS_C_READER_MODULE).cast::<Ptr>();
        }
        if add_to_engine {
            *func.add(AS_C_SCRIPT_FUNCTION_ID).cast::<i32>() =
                super::as_scriptengine::as_c_script_engine_get_next_script_function_id(
                    *this.add(AS_C_READER_ENGINE).cast::<Ptr>(),
                );
            super::as_scriptengine::as_c_script_engine_add_script_function(
                *this.add(AS_C_READER_ENGINE).cast::<Ptr>(),
                func,
            );
        }
        if (!(*func.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>()).is_null()) {
            super::as_scriptfunction::as_c_script_function_compute_signature_id(func);
        }
        func
    }
}

// asCReader::ReadTypeDeclaration
#[unsafe(export_name = "_ZN9asCReader19ReadTypeDeclarationEP11asCTypeInfoiPb")]
pub(crate) unsafe extern "C" fn as_c_reader_read_type_declaration(
    this: Ptr,
    mut type_value: Ptr,
    mut phase: i32,
    mut is_external: Ptr,
) {
    unsafe {
        if (phase == 1i32) {
            if (!is_external.is_null()) {
                *is_external.cast::<bool>() = false;
            }
            // Read the initial attributes
            self::as_c_reader_read_string(this, type_value.add(AS_C_TYPE_INFO_NAME));
            self::as_c_reader_read_data(this, type_value.add(AS_C_TYPE_INFO_FLAGS), (4i32 as u32));
            *type_value.add(AS_C_TYPE_INFO_SIZE).cast::<i32>() =
                (self::as_c_reader_read_encoded_u_int(this) as i32);
            let mut ns_storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
            let ns = ns_storage.create(|dst| {
                super::as_string::init(dst);
            });
            self::as_c_reader_read_string(this, ns);
            *type_value.add(AS_C_TYPE_INFO_NAME_SPACE).cast::<Ptr>() =
                super::as_scriptengine::as_c_script_engine_add_name_space(
                    *this.add(AS_C_READER_ENGINE).cast::<Ptr>(),
                    super::as_string::address(ns),
                );
            // Verify that the flags match the asCTypeInfo
            if (((!super::as_typeinfo::cast_to_enum_type(type_value).is_null()
                && !((*type_value.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_ENUM) != 0u32))
                || (!super::as_typeinfo::cast_to_funcdef_type(type_value).is_null()
                    && !((*type_value.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_FUNCDEF)
                        != 0u32)))
                || (!super::as_typeinfo::cast_to_object_type(type_value).is_null()
                    && !((*type_value.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>()
                        & (((AS_OBJ_REF as i32) | (AS_OBJ_VALUE as i32)) as u32))
                        != 0u32)))
            {
                *this.add(AS_C_READER_ERROR).cast::<bool>() = true;
                return;
            }
            // Reset the size of script classes, since it will be recalculated as properties are added
            if (((*type_value.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_SCRIPT_OBJECT)
                != 0u32)
                && (*type_value.add(AS_C_TYPE_INFO_SIZE).cast::<i32>() != 0i32))
            {
                *type_value.add(AS_C_TYPE_INFO_SIZE).cast::<i32>() = (32u64 as i32);
            }
            let mut ot: Ptr = super::as_typeinfo::cast_to_object_type(type_value);
            if (!ot.is_null()) {
                // Use the default script class behaviours
                super::records::assign_behaviour(
                    ot.add(AS_C_OBJECT_TYPE_BEH),
                    ((*this.add(AS_C_READER_ENGINE).cast::<Ptr>())
                        .add(AS_C_SCRIPT_ENGINE_SCRIPT_TYPE_BEHAVIOURS))
                    .add(AS_C_OBJECT_TYPE_BEH),
                );
                *ot.add(AS_C_OBJECT_TYPE_BEH)
                    .add(AS_S_TYPE_BEHAVIOUR_CONSTRUCT)
                    .cast::<i32>() = 0i32;
                *ot.add(AS_C_OBJECT_TYPE_BEH)
                    .add(AS_S_TYPE_BEHAVIOUR_FACTORY)
                    .cast::<i32>() = 0i32;
                array::Array::<i32>::pop_last(
                    ot.add(AS_C_OBJECT_TYPE_BEH)
                        .add(AS_S_TYPE_BEHAVIOUR_CONSTRUCTORS),
                );
                array::Array::<i32>::pop_last(
                    ot.add(AS_C_OBJECT_TYPE_BEH)
                        .add(AS_S_TYPE_BEHAVIOUR_FACTORIES),
                );
                super::as_scriptfunction::as_c_script_function_add_ref_internal(
                    *(array::Array::<Ptr>::at(
                        (*this.add(AS_C_READER_ENGINE).cast::<Ptr>())
                            .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                        (*ot.add(AS_C_OBJECT_TYPE_BEH)
                            .add(AS_S_TYPE_BEHAVIOUR_ADDREF)
                            .cast::<i32>() as u32),
                    ))
                    .cast::<Ptr>(),
                );
                super::as_scriptfunction::as_c_script_function_add_ref_internal(
                    *(array::Array::<Ptr>::at(
                        (*this.add(AS_C_READER_ENGINE).cast::<Ptr>())
                            .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                        (*ot.add(AS_C_OBJECT_TYPE_BEH)
                            .add(AS_S_TYPE_BEHAVIOUR_RELEASE)
                            .cast::<i32>() as u32),
                    ))
                    .cast::<Ptr>(),
                );
                super::as_scriptfunction::as_c_script_function_add_ref_internal(
                    *(array::Array::<Ptr>::at(
                        (*this.add(AS_C_READER_ENGINE).cast::<Ptr>())
                            .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                        (*ot.add(AS_C_OBJECT_TYPE_BEH)
                            .add(AS_S_TYPE_BEHAVIOUR_GC_ENUM_REFERENCES)
                            .cast::<i32>() as u32),
                    ))
                    .cast::<Ptr>(),
                );
                super::as_scriptfunction::as_c_script_function_add_ref_internal(
                    *(array::Array::<Ptr>::at(
                        (*this.add(AS_C_READER_ENGINE).cast::<Ptr>())
                            .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                        (*ot.add(AS_C_OBJECT_TYPE_BEH)
                            .add(AS_S_TYPE_BEHAVIOUR_GC_GET_FLAG)
                            .cast::<i32>() as u32),
                    ))
                    .cast::<Ptr>(),
                );
                super::as_scriptfunction::as_c_script_function_add_ref_internal(
                    *(array::Array::<Ptr>::at(
                        (*this.add(AS_C_READER_ENGINE).cast::<Ptr>())
                            .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                        (*ot.add(AS_C_OBJECT_TYPE_BEH)
                            .add(AS_S_TYPE_BEHAVIOUR_GC_GET_REF_COUNT)
                            .cast::<i32>() as u32),
                    ))
                    .cast::<Ptr>(),
                );
                super::as_scriptfunction::as_c_script_function_add_ref_internal(
                    *(array::Array::<Ptr>::at(
                        (*this.add(AS_C_READER_ENGINE).cast::<Ptr>())
                            .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                        (*ot.add(AS_C_OBJECT_TYPE_BEH)
                            .add(AS_S_TYPE_BEHAVIOUR_GC_RELEASE_ALL_REFERENCES)
                            .cast::<i32>() as u32),
                    ))
                    .cast::<Ptr>(),
                );
                super::as_scriptfunction::as_c_script_function_add_ref_internal(
                    *(array::Array::<Ptr>::at(
                        (*this.add(AS_C_READER_ENGINE).cast::<Ptr>())
                            .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                        (*ot.add(AS_C_OBJECT_TYPE_BEH)
                            .add(AS_S_TYPE_BEHAVIOUR_GC_SET_FLAG)
                            .cast::<i32>() as u32),
                    ))
                    .cast::<Ptr>(),
                );
                super::as_scriptfunction::as_c_script_function_add_ref_internal(
                    *(array::Array::<Ptr>::at(
                        (*this.add(AS_C_READER_ENGINE).cast::<Ptr>())
                            .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                        (*ot.add(AS_C_OBJECT_TYPE_BEH)
                            .add(AS_S_TYPE_BEHAVIOUR_COPY)
                            .cast::<i32>() as u32),
                    ))
                    .cast::<Ptr>(),
                );
                // TODO: weak: Should not do this if the class has been declared with 'noweak'
                super::as_scriptfunction::as_c_script_function_add_ref_internal(
                    *(array::Array::<Ptr>::at(
                        (*this.add(AS_C_READER_ENGINE).cast::<Ptr>())
                            .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                        (*ot.add(AS_C_OBJECT_TYPE_BEH)
                            .add(AS_S_TYPE_BEHAVIOUR_GET_WEAK_REF_FLAG)
                            .cast::<i32>() as u32),
                    ))
                    .cast::<Ptr>(),
                );
            }
            // external shared flag
            if ((*type_value.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_SHARED) != 0u32) {
                let mut c: i8 = 0i8;
                self::as_c_reader_read_data(this, (&raw mut c).cast::<u8>(), (1i32 as u32));
                if ((c as i32) == (101i8 as i32)) {
                    *is_external.cast::<bool>() = true;
                } else {
                    if ((c as i32) != (32i8 as i32)) {
                        *this.add(AS_C_READER_ERROR).cast::<bool>() = true;
                    }
                }
            }
        } else {
            if (phase == 2i32) {
                // external shared types doesn't store this
                if (((*type_value.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_SHARED) != 0u32)
                    && (array::Array::<Ptr>::index_of(
                        (*this.add(AS_C_READER_MODULE).cast::<Ptr>())
                            .add(AS_C_MODULE_EXTERNAL_TYPES),
                        (&raw mut type_value).cast::<u8>(),
                    ) >= 0i32))
                {
                    return;
                }
                if ((*type_value.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_ENUM) != 0u32) {
                    let mut t: Ptr = super::as_typeinfo::cast_to_enum_type(type_value);
                    let mut count: i32 = (self::as_c_reader_read_encoded_u_int(this) as i32);
                    let mut shared_exists: bool = {
                        let mut tmp = std::pin::pin!(Storage::<8>::new(None));
                        super::map::Map::<Ptr, bool>::find(
                            this.add(AS_C_READER_EXISTING_SHARED),
                            null_mut::<u8>(),
                            tmp.put(type_value),
                        )
                    };
                    if (!shared_exists) {
                        array::Array::<Ptr>::allocate(
                            t.add(AS_C_ENUM_TYPE_ENUM_VALUES),
                            (count as u32),
                            false,
                        );
                        {
                            let mut n: i32 = 0i32;
                            while (n < count) {
                                {
                                    let mut e: Ptr = {
                                        let placement = as_memory::allocate(32u64);
                                        super::records::named::<32, 0>(placement);
                                        placement
                                    };
                                    if e.is_null() {
                                        // Out of memory
                                        *this.add(AS_C_READER_ERROR).cast::<bool>() = true;
                                        return;
                                    }
                                    self::as_c_reader_read_string(
                                        this,
                                        e.add(AS_S_ENUM_VALUE_NAME),
                                    );
                                    self::as_c_reader_read_data(
                                        this,
                                        e.add(AS_S_ENUM_VALUE_VALUE),
                                        (4i32 as u32),
                                    );
                                    array::Array::<Ptr>::push_last(
                                        t.add(AS_C_ENUM_TYPE_ENUM_VALUES),
                                        (&raw mut e).cast::<u8>(),
                                    );
                                }
                                n = n.wrapping_add(1i32);
                            }
                        }
                    } else {
                        // Verify that the enum values exists in the original
                        let mut name_storage =
                            std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                        let name = name_storage.create(|dst| {
                            super::as_string::init(dst);
                        });
                        let mut value: i32 = 0i32;
                        {
                            let mut n_2: i32 = 0i32;
                            while (n_2 < count) {
                                {
                                    self::as_c_reader_read_string(this, name);
                                    self::as_c_reader_read_data(
                                        this,
                                        (&raw mut value).cast::<u8>(),
                                        (4i32 as u32),
                                    );
                                    let mut found: bool = false;
                                    {
                                        let mut e_2: u32 = (0i32 as u32);
                                        'cycle_3: while (e_2
                                            < array::get_length(t.add(AS_C_ENUM_TYPE_ENUM_VALUES)))
                                        {
                                            {
                                                if (super::as_string::eq(
                                                    (*(array::Array::<Ptr>::at(
                                                        t.add(AS_C_ENUM_TYPE_ENUM_VALUES),
                                                        e_2,
                                                    ))
                                                    .cast::<Ptr>())
                                                    .add(AS_S_ENUM_VALUE_NAME),
                                                    name,
                                                ) && (*((*(array::Array::<Ptr>::at(
                                                    t.add(AS_C_ENUM_TYPE_ENUM_VALUES),
                                                    e_2,
                                                ))
                                                .cast::<Ptr>())
                                                .add(AS_S_ENUM_VALUE_VALUE))
                                                .cast::<i32>()
                                                    == value))
                                                {
                                                    found = true;
                                                    break 'cycle_3;
                                                }
                                            }
                                            e_2 = e_2.wrapping_add(1u32);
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
                                            super::dispatch::c_type_info_get_name(type_value),
                                        );
                                        super::dispatch::c_script_engine_write_message(
                                            *this.add(AS_C_READER_ENGINE).cast::<Ptr>(),
                                            c_text(c""),
                                            0i32,
                                            0i32,
                                            AS_MSGTYPE_ERROR,
                                            super::as_string::address(str_value),
                                        );
                                        self::as_c_reader_error(this, c_text(c"LoadByteCode failed. The bytecode is invalid. Number of bytes read from stream: %d"));
                                    }
                                }
                                n_2 = n_2.wrapping_add(1i32);
                            }
                        }
                    }
                } else {
                    if ((*type_value.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_TYPEDEF)
                        != 0u32)
                    {
                        let mut td: Ptr = super::as_typeinfo::cast_to_typedef_type(type_value);

                        let mut t_2: u32 = self::as_c_reader_read_encoded_u_int(this);
                        {
                            let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(
                                super::as_datatype::destroy
                            )));
                            super::as_datatype::as_c_data_type_assign(
                                td.add(AS_C_TYPEDEF_TYPE_ALIAS_FOR_TYPE),
                                tmp_2.create(|dst| {
                                    super::as_datatype::primitive(dst, t_2, false);
                                }),
                            );
                        }
                    } else {
                        let mut ot_2: Ptr = super::as_typeinfo::cast_to_object_type(type_value);

                        // If the type is shared and pre-existing, we should just
                        // validate that the loaded methods match the original
                        let mut shared_exists_2: bool = {
                            let mut tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                            super::map::Map::<Ptr, bool>::find(
                                this.add(AS_C_READER_EXISTING_SHARED),
                                null_mut::<u8>(),
                                tmp_3.put(type_value),
                            )
                        };
                        if shared_exists_2 {
                            let mut dt: Ptr = super::as_typeinfo::cast_to_object_type(
                                self::as_c_reader_read_type_info(this),
                            );
                            if (*ot_2.add(AS_C_OBJECT_TYPE_DERIVED_FROM).cast::<Ptr>() != dt) {
                                let mut str_value_2_storage =
                                    std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                                let str_value_2 = str_value_2_storage.create(|dst| {
                                    super::as_string::init(dst);
                                });
                                super::as_string::format_name(
                                    str_value_2,
                                    c_text(c"Shared type '%s' doesn't match the original declaration in other module"),
                                    super::dispatch::c_type_info_get_name(type_value),
                                );
                                super::dispatch::c_script_engine_write_message(
                                    *this.add(AS_C_READER_ENGINE).cast::<Ptr>(),
                                    c_text(c""),
                                    0i32,
                                    0i32,
                                    AS_MSGTYPE_ERROR,
                                    super::as_string::address(str_value_2),
                                );
                                self::as_c_reader_error(this, c_text(c"LoadByteCode failed. The bytecode is invalid. Number of bytes read from stream: %d"));
                            }
                        } else {
                            *ot_2.add(AS_C_OBJECT_TYPE_DERIVED_FROM).cast::<Ptr>() =
                                super::as_typeinfo::cast_to_object_type(
                                    self::as_c_reader_read_type_info(this),
                                );
                            if (!(*ot_2.add(AS_C_OBJECT_TYPE_DERIVED_FROM).cast::<Ptr>()).is_null())
                            {
                                super::dispatch::c_type_info_add_ref_internal(
                                    *ot_2.add(AS_C_OBJECT_TYPE_DERIVED_FROM).cast::<Ptr>(),
                                );
                            }
                        }
                        // interfaces[] / interfaceVFTOffsets[]
                        let mut size: i32 = (self::as_c_reader_read_encoded_u_int(this) as i32);
                        if shared_exists_2 {
                            {
                                let mut n_3: i32 = 0i32;
                                while (n_3 < size) {
                                    {
                                        let mut intf: Ptr = super::as_typeinfo::cast_to_object_type(
                                            self::as_c_reader_read_type_info(this),
                                        );
                                        self::as_c_reader_read_encoded_u_int(this);
                                        if (!super::dispatch::c_type_info_implements(
                                            type_value, intf,
                                        )) {
                                            let mut str_value_3_storage = std::pin::pin!(
                                                Storage::<24>::new(Some(as_string::destroy))
                                            );
                                            let str_value_3 = str_value_3_storage.create(|dst| {
                                                super::as_string::init(dst);
                                            });
                                            super::as_string::format_name(
                                                str_value_3,
                                                c_text(c"Shared type '%s' doesn't match the original declaration in other module"),
                                                super::dispatch::c_type_info_get_name(type_value),
                                            );
                                            super::dispatch::c_script_engine_write_message(
                                                *this.add(AS_C_READER_ENGINE).cast::<Ptr>(),
                                                c_text(c""),
                                                0i32,
                                                0i32,
                                                AS_MSGTYPE_ERROR,
                                                super::as_string::address(str_value_3),
                                            );
                                            self::as_c_reader_error(this, c_text(c"LoadByteCode failed. The bytecode is invalid. Number of bytes read from stream: %d"));
                                        }
                                    }
                                    n_3 = n_3.wrapping_add(1i32);
                                }
                            }
                        } else {
                            array::Array::<Ptr>::allocate(
                                ot_2.add(AS_C_OBJECT_TYPE_INTERFACES),
                                (size as u32),
                                false,
                            );
                            array::Array::<u32>::allocate(
                                ot_2.add(AS_C_OBJECT_TYPE_INTERFACE_VFT_OFFSETS),
                                (size as u32),
                                false,
                            );
                            {
                                let mut n_4: i32 = 0i32;
                                while (n_4 < size) {
                                    {
                                        let mut intf_2: Ptr =
                                            super::as_typeinfo::cast_to_object_type(
                                                self::as_c_reader_read_type_info(this),
                                            );
                                        array::Array::<Ptr>::push_last(
                                            ot_2.add(AS_C_OBJECT_TYPE_INTERFACES),
                                            (&raw mut intf_2).cast::<u8>(),
                                        );
                                        let mut offset: u32 =
                                            self::as_c_reader_read_encoded_u_int(this);
                                        array::Array::<u32>::push_last(
                                            ot_2.add(AS_C_OBJECT_TYPE_INTERFACE_VFT_OFFSETS),
                                            (&raw mut offset).cast::<u8>(),
                                        );
                                    }
                                    n_4 = n_4.wrapping_add(1i32);
                                }
                            }
                        }
                        // behaviours
                        if ((!super::as_objecttype::as_c_object_type_is_interface(ot_2)
                            && (*type_value.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>()
                                != AS_OBJ_TYPEDEF))
                            && (*type_value.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() != AS_OBJ_ENUM))
                        {
                            let mut is_new: bool = false;
                            let mut func: Ptr = self::as_c_reader_read_function(
                                this,
                                (&raw mut is_new).cast::<u8>(),
                                !shared_exists_2,
                                !shared_exists_2,
                                !shared_exists_2,
                                NULL,
                            );
                            if shared_exists_2 {
                                // Find the real function in the object, and update the savedFunctions array
                                let mut real_func: Ptr =
                                    super::as_scriptengine::as_c_script_engine_get_script_function(
                                        *this.add(AS_C_READER_ENGINE).cast::<Ptr>(),
                                        *ot_2
                                            .add(AS_C_OBJECT_TYPE_BEH)
                                            .add(AS_S_TYPE_BEHAVIOUR_DESTRUCT)
                                            .cast::<i32>(),
                                    );
                                if ((real_func.is_null() && func.is_null())
                                    || super::as_scriptfunction::as_c_script_function_is_signature_equal(
                                        real_func, func,
                                    ))
                                {
                                    // If the function is not the last, then the substitution has already occurred before
                                    if (!func.is_null()
                                        && (*(array::Array::<Ptr>::at(
                                            this.add(AS_C_READER_SAVED_FUNCTIONS),
                                            (array::get_length(
                                                this.add(AS_C_READER_SAVED_FUNCTIONS),
                                            ))
                                            .wrapping_sub(1i32 as u32),
                                        ))
                                        .cast::<Ptr>()
                                            == func))
                                    {
                                        *(array::Array::<Ptr>::at(
                                            this.add(AS_C_READER_SAVED_FUNCTIONS),
                                            (array::get_length(
                                                this.add(AS_C_READER_SAVED_FUNCTIONS),
                                            ))
                                            .wrapping_sub(1i32 as u32),
                                        ))
                                        .cast::<Ptr>() = real_func;
                                    }
                                } else {
                                    let mut str_value_4_storage = std::pin::pin!(
                                        Storage::<24>::new(Some(as_string::destroy))
                                    );
                                    let str_value_4 = str_value_4_storage.create(|dst| {
                                        super::as_string::init(dst);
                                    });
                                    super::as_string::format_name(
                                        str_value_4,
                                        c_text(c"Shared type '%s' doesn't match the original declaration in other module"),
                                        super::dispatch::c_type_info_get_name(type_value),
                                    );
                                    super::dispatch::c_script_engine_write_message(
                                        *this.add(AS_C_READER_ENGINE).cast::<Ptr>(),
                                        c_text(c""),
                                        0i32,
                                        0i32,
                                        AS_MSGTYPE_ERROR,
                                        super::as_string::address(str_value_4),
                                    );
                                    self::as_c_reader_error(this, c_text(c"LoadByteCode failed. The bytecode is invalid. Number of bytes read from stream: %d"));
                                }
                                if (!func.is_null()) {
                                    if is_new {
                                        // Destroy the function without releasing any references
                                        *func.add(AS_C_SCRIPT_FUNCTION_ID).cast::<i32>() = 0i32;
                                        array::Array::<u32>::set_length(
                                            (*func
                                                .add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA)
                                                .cast::<Ptr>())
                                            .add(SCRIPT_FUNCTION_DATA_BYTE_CODE),
                                            (0i32 as u32),
                                        );
                                        super::as_scriptfunction::as_c_script_function_release_internal(func);
                                    }
                                    array::Array::<Ptr>::push_last(
                                        (*this.add(AS_C_READER_MODULE).cast::<Ptr>())
                                            .add(AS_C_MODULE_SCRIPT_FUNCTIONS),
                                        (&raw mut real_func).cast::<u8>(),
                                    );
                                    super::as_scriptfunction::as_c_script_function_add_ref_internal(
                                        real_func,
                                    );
                                    {
                                        let mut tmp_4 = std::pin::pin!(Storage::<1>::new(None));
                                        super::map::Map::<Ptr, bool>::insert(
                                            this.add(AS_C_READER_DONT_TRANSLATE),
                                            (&raw mut real_func).cast::<u8>(),
                                            tmp_4.put(true),
                                        );
                                    }
                                }
                            } else {
                                if (!func.is_null()) {
                                    *ot_2
                                        .add(AS_C_OBJECT_TYPE_BEH)
                                        .add(AS_S_TYPE_BEHAVIOUR_DESTRUCT)
                                        .cast::<i32>() =
                                        *func.add(AS_C_SCRIPT_FUNCTION_ID).cast::<i32>();
                                    super::as_scriptfunction::as_c_script_function_add_ref_internal(
                                        func,
                                    );
                                } else {
                                    *ot_2
                                        .add(AS_C_OBJECT_TYPE_BEH)
                                        .add(AS_S_TYPE_BEHAVIOUR_DESTRUCT)
                                        .cast::<i32>() = 0i32;
                                }
                            }
                            size = (self::as_c_reader_read_encoded_u_int(this) as i32);
                            {
                                let mut n_5: i32 = 0i32;
                                while (n_5 < size) {
                                    {
                                        func = self::as_c_reader_read_function(
                                            this,
                                            (&raw mut is_new).cast::<u8>(),
                                            !shared_exists_2,
                                            !shared_exists_2,
                                            !shared_exists_2,
                                            NULL,
                                        );
                                        if (!func.is_null()) {
                                            if shared_exists_2 {
                                                // Find the real function in the object, and update the savedFunctions array
                                                let mut found_2: bool = false;
                                                {
                                                    let mut f: u32 = (0i32 as u32);
                                                    'cycle_7: while (f < array::get_length(
                                                        ot_2.add(AS_C_OBJECT_TYPE_BEH)
                                                            .add(AS_S_TYPE_BEHAVIOUR_CONSTRUCTORS),
                                                    )) {
                                                        {
                                                            let mut real_func_2: Ptr = super::as_scriptengine::as_c_script_engine_get_script_function(
                                                                *this.add(AS_C_READER_ENGINE).cast::<Ptr>(),
                                                                *(array::Array::<i32>::at(ot_2.add(AS_C_OBJECT_TYPE_BEH).add(AS_S_TYPE_BEHAVIOUR_CONSTRUCTORS), f))
                                                                    .cast::<i32>(),
                                                            );
                                                            if super::as_scriptfunction::as_c_script_function_is_signature_equal(real_func_2, func) {
                                                                // If the function is not the last, then the substitution has already occurred before
                                                                if (*(array::Array::<Ptr>::at(
                                                                    this.add(AS_C_READER_SAVED_FUNCTIONS),
                                                                    (array::get_length(this.add(AS_C_READER_SAVED_FUNCTIONS))).wrapping_sub(1i32 as u32),
                                                                ))
                                                                .cast::<Ptr>()
                                                                    == func)
                                                                {
                                                                    *(array::Array::<Ptr>::at(
                                                                        this.add(AS_C_READER_SAVED_FUNCTIONS),
                                                                        (array::get_length(this.add(AS_C_READER_SAVED_FUNCTIONS))).wrapping_sub(1i32 as u32),
                                                                    ))
                                                                    .cast::<Ptr>() = real_func_2;
                                                                }
                                                                found_2 = true;
                                                                array::Array::<Ptr>::push_last(
                                                                    (*this.add(AS_C_READER_MODULE).cast::<Ptr>()).add(AS_C_MODULE_SCRIPT_FUNCTIONS),
                                                                    (&raw mut real_func_2).cast::<u8>(),
                                                                );
                                                                super::as_scriptfunction::as_c_script_function_add_ref_internal(real_func_2);
                                                                {
                                                                    let mut tmp_5 = std::pin::pin!(Storage::<1>::new(None));
                                                                    super::map::Map::<Ptr,bool>::insert(
                                                                        this.add(AS_C_READER_DONT_TRANSLATE),
                                                                        (&raw mut real_func_2).cast::<u8>(),
                                                                        tmp_5.put(true),
                                                                    );
                                                                }
                                                                break 'cycle_7;
                                                            }
                                                        }
                                                        f = f.wrapping_add(1u32);
                                                    }
                                                }
                                                if (!found_2) {
                                                    let mut str_value_5_storage =
                                                        std::pin::pin!(Storage::<24>::new(Some(
                                                            as_string::destroy
                                                        )));
                                                    let str_value_5 =
                                                        str_value_5_storage.create(|dst| {
                                                            super::as_string::init(dst);
                                                        });
                                                    super::as_string::format_name(
                                                        str_value_5,
                                                        c_text(c"Shared type '%s' doesn't match the original declaration in other module"),
                                                        super::dispatch::c_type_info_get_name(type_value),
                                                    );
                                                    super::dispatch::c_script_engine_write_message(
                                                        *this.add(AS_C_READER_ENGINE).cast::<Ptr>(),
                                                        c_text(c""),
                                                        0i32,
                                                        0i32,
                                                        AS_MSGTYPE_ERROR,
                                                        super::as_string::address(str_value_5),
                                                    );
                                                    self::as_c_reader_error(
                                                        this,
                                                        c_text(c"LoadByteCode failed. The bytecode is invalid. Number of bytes read from stream: %d"),
                                                    );
                                                }
                                                if is_new {
                                                    // Destroy the function without releasing any references
                                                    *func
                                                        .add(AS_C_SCRIPT_FUNCTION_ID)
                                                        .cast::<i32>() = 0i32;
                                                    array::Array::<u32>::set_length(
                                                        (*func
                                                            .add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA)
                                                            .cast::<Ptr>())
                                                        .add(SCRIPT_FUNCTION_DATA_BYTE_CODE),
                                                        (0i32 as u32),
                                                    );
                                                    super::as_scriptfunction::as_c_script_function_release_internal(
                                                        func,
                                                    );
                                                }
                                            } else {
                                                array::Array::<i32>::push_last(
                                                    ot_2.add(AS_C_OBJECT_TYPE_BEH)
                                                        .add(AS_S_TYPE_BEHAVIOUR_CONSTRUCTORS),
                                                    func.add(AS_C_SCRIPT_FUNCTION_ID),
                                                );
                                                super::as_scriptfunction::as_c_script_function_add_ref_internal(func);
                                                if (array::get_length(
                                                    func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                                                ) == (0i32 as u32))
                                                {
                                                    *ot_2
                                                        .add(AS_C_OBJECT_TYPE_BEH)
                                                        .add(AS_S_TYPE_BEHAVIOUR_CONSTRUCT)
                                                        .cast::<i32>() = *func
                                                        .add(AS_C_SCRIPT_FUNCTION_ID)
                                                        .cast::<i32>();
                                                }
                                            }
                                        } else {
                                            self::as_c_reader_error(this, c_text(c"LoadByteCode failed. The bytecode is invalid. Number of bytes read from stream: %d"));
                                        }
                                        func = self::as_c_reader_read_function(
                                            this,
                                            (&raw mut is_new).cast::<u8>(),
                                            !shared_exists_2,
                                            !shared_exists_2,
                                            !shared_exists_2,
                                            NULL,
                                        );
                                        if (!func.is_null()) {
                                            if shared_exists_2 {
                                                // Find the real function in the object, and update the savedFunctions array
                                                let mut found_3: bool = false;
                                                {
                                                    let mut f_2: u32 = (0i32 as u32);
                                                    'cycle_8: while (f_2
                                                        < array::get_length(
                                                            ot_2.add(AS_C_OBJECT_TYPE_BEH)
                                                                .add(AS_S_TYPE_BEHAVIOUR_FACTORIES),
                                                        ))
                                                    {
                                                        {
                                                            let mut real_func_3: Ptr = super::as_scriptengine::as_c_script_engine_get_script_function(
                                                                *this.add(AS_C_READER_ENGINE).cast::<Ptr>(),
                                                                *(array::Array::<i32>::at(ot_2.add(AS_C_OBJECT_TYPE_BEH).add(AS_S_TYPE_BEHAVIOUR_FACTORIES), f_2))
                                                                    .cast::<i32>(),
                                                            );
                                                            if super::as_scriptfunction::as_c_script_function_is_signature_equal(real_func_3, func) {
                                                                // If the function is not the last, then the substitution has already occurred before
                                                                if (*(array::Array::<Ptr>::at(
                                                                    this.add(AS_C_READER_SAVED_FUNCTIONS),
                                                                    (array::get_length(this.add(AS_C_READER_SAVED_FUNCTIONS))).wrapping_sub(1i32 as u32),
                                                                ))
                                                                .cast::<Ptr>()
                                                                    == func)
                                                                {
                                                                    *(array::Array::<Ptr>::at(
                                                                        this.add(AS_C_READER_SAVED_FUNCTIONS),
                                                                        (array::get_length(this.add(AS_C_READER_SAVED_FUNCTIONS))).wrapping_sub(1i32 as u32),
                                                                    ))
                                                                    .cast::<Ptr>() = real_func_3;
                                                                }
                                                                found_3 = true;
                                                                array::Array::<Ptr>::push_last(
                                                                    (*this.add(AS_C_READER_MODULE).cast::<Ptr>()).add(AS_C_MODULE_SCRIPT_FUNCTIONS),
                                                                    (&raw mut real_func_3).cast::<u8>(),
                                                                );
                                                                super::as_scriptfunction::as_c_script_function_add_ref_internal(real_func_3);
                                                                {
                                                                    let mut tmp_6 = std::pin::pin!(Storage::<1>::new(None));
                                                                    super::map::Map::<Ptr,bool>::insert(
                                                                        this.add(AS_C_READER_DONT_TRANSLATE),
                                                                        (&raw mut real_func_3).cast::<u8>(),
                                                                        tmp_6.put(true),
                                                                    );
                                                                }
                                                                break 'cycle_8;
                                                            }
                                                        }
                                                        f_2 = f_2.wrapping_add(1u32);
                                                    }
                                                }
                                                if (!found_3) {
                                                    let mut str_value_6_storage =
                                                        std::pin::pin!(Storage::<24>::new(Some(
                                                            as_string::destroy
                                                        )));
                                                    let str_value_6 =
                                                        str_value_6_storage.create(|dst| {
                                                            super::as_string::init(dst);
                                                        });
                                                    super::as_string::format_name(
                                                        str_value_6,
                                                        c_text(c"Shared type '%s' doesn't match the original declaration in other module"),
                                                        super::dispatch::c_type_info_get_name(type_value),
                                                    );
                                                    super::dispatch::c_script_engine_write_message(
                                                        *this.add(AS_C_READER_ENGINE).cast::<Ptr>(),
                                                        c_text(c""),
                                                        0i32,
                                                        0i32,
                                                        AS_MSGTYPE_ERROR,
                                                        super::as_string::address(str_value_6),
                                                    );
                                                    self::as_c_reader_error(
                                                        this,
                                                        c_text(c"LoadByteCode failed. The bytecode is invalid. Number of bytes read from stream: %d"),
                                                    );
                                                }
                                                if is_new {
                                                    // Destroy the function without releasing any references
                                                    *func
                                                        .add(AS_C_SCRIPT_FUNCTION_ID)
                                                        .cast::<i32>() = 0i32;
                                                    array::Array::<u32>::set_length(
                                                        (*func
                                                            .add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA)
                                                            .cast::<Ptr>())
                                                        .add(SCRIPT_FUNCTION_DATA_BYTE_CODE),
                                                        (0i32 as u32),
                                                    );
                                                    super::as_scriptfunction::as_c_script_function_release_internal(
                                                        func,
                                                    );
                                                }
                                            } else {
                                                array::Array::<i32>::push_last(
                                                    ot_2.add(AS_C_OBJECT_TYPE_BEH)
                                                        .add(AS_S_TYPE_BEHAVIOUR_FACTORIES),
                                                    func.add(AS_C_SCRIPT_FUNCTION_ID),
                                                );
                                                super::as_scriptfunction::as_c_script_function_add_ref_internal(func);
                                                if (array::get_length(
                                                    func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                                                ) == (0i32 as u32))
                                                {
                                                    *ot_2
                                                        .add(AS_C_OBJECT_TYPE_BEH)
                                                        .add(AS_S_TYPE_BEHAVIOUR_FACTORY)
                                                        .cast::<i32>() = *func
                                                        .add(AS_C_SCRIPT_FUNCTION_ID)
                                                        .cast::<i32>();
                                                }
                                            }
                                        } else {
                                            self::as_c_reader_error(this, c_text(c"LoadByteCode failed. The bytecode is invalid. Number of bytes read from stream: %d"));
                                        }
                                    }
                                    n_5 = n_5.wrapping_add(1i32);
                                }
                            }
                        }
                        // methods[]
                        size = (self::as_c_reader_read_encoded_u_int(this) as i32);
                        let mut n_6: i32 = 0i32;
                        {
                            n_6 = 0i32;
                            while (n_6 < size) {
                                {
                                    let mut is_new_2: bool = false;
                                    let mut func_2: Ptr = self::as_c_reader_read_function(
                                        this,
                                        (&raw mut is_new_2).cast::<u8>(),
                                        !shared_exists_2,
                                        !shared_exists_2,
                                        !shared_exists_2,
                                        NULL,
                                    );
                                    if (!func_2.is_null()) {
                                        if shared_exists_2 {
                                            // Find the real function in the object, and update the savedFunctions array
                                            let mut found_4: bool = false;
                                            {
                                                let mut f_3: u32 = (0i32 as u32);
                                                'cycle_10: while (f_3
                                                    < array::get_length(
                                                        ot_2.add(AS_C_OBJECT_TYPE_METHODS),
                                                    ))
                                                {
                                                    {
                                                        let mut real_func_4: Ptr = super::as_scriptengine::as_c_script_engine_get_script_function(
                                                            *this.add(AS_C_READER_ENGINE).cast::<Ptr>(),
                                                            *(array::Array::<i32>::at(ot_2.add(AS_C_OBJECT_TYPE_METHODS), f_3)).cast::<i32>(),
                                                        );
                                                        if super::as_scriptfunction::as_c_script_function_is_signature_equal(real_func_4, func_2) {
                                                            // If the function is not the last, then the substitution has already occurred before
                                                            if (*(array::Array::<Ptr>::at(
                                                                this.add(AS_C_READER_SAVED_FUNCTIONS),
                                                                (array::get_length(this.add(AS_C_READER_SAVED_FUNCTIONS))).wrapping_sub(1i32 as u32),
                                                            ))
                                                            .cast::<Ptr>()
                                                                == func_2)
                                                            {
                                                                *(array::Array::<Ptr>::at(
                                                                    this.add(AS_C_READER_SAVED_FUNCTIONS),
                                                                    (array::get_length(this.add(AS_C_READER_SAVED_FUNCTIONS))).wrapping_sub(1i32 as u32),
                                                                ))
                                                                .cast::<Ptr>() = real_func_4;
                                                            }
                                                            found_4 = true;
                                                            array::Array::<Ptr>::push_last(
                                                                (*this.add(AS_C_READER_MODULE).cast::<Ptr>()).add(AS_C_MODULE_SCRIPT_FUNCTIONS),
                                                                (&raw mut real_func_4).cast::<u8>(),
                                                            );
                                                            super::as_scriptfunction::as_c_script_function_add_ref_internal(real_func_4);
                                                            {
                                                                let mut tmp_7 = std::pin::pin!(Storage::<1>::new(None));
                                                                super::map::Map::<Ptr,bool>::insert(
                                                                    this.add(AS_C_READER_DONT_TRANSLATE),
                                                                    (&raw mut real_func_4).cast::<u8>(),
                                                                    tmp_7.put(true),
                                                                );
                                                            }
                                                            break 'cycle_10;
                                                        }
                                                    }
                                                    f_3 = f_3.wrapping_add(1u32);
                                                }
                                            }
                                            if (!found_4) {
                                                let mut str_value_7_storage = std::pin::pin!(
                                                    Storage::<24>::new(Some(as_string::destroy))
                                                );
                                                let str_value_7 =
                                                    str_value_7_storage.create(|dst| {
                                                        super::as_string::init(dst);
                                                    });
                                                super::as_string::format_name(
                                                    str_value_7,
                                                    c_text(c"Shared type '%s' doesn't match the original declaration in other module"),
                                                    super::dispatch::c_type_info_get_name(type_value),
                                                );
                                                super::dispatch::c_script_engine_write_message(
                                                    *this.add(AS_C_READER_ENGINE).cast::<Ptr>(),
                                                    c_text(c""),
                                                    0i32,
                                                    0i32,
                                                    AS_MSGTYPE_ERROR,
                                                    super::as_string::address(str_value_7),
                                                );
                                                self::as_c_reader_error(this, c_text(c"LoadByteCode failed. The bytecode is invalid. Number of bytes read from stream: %d"));
                                            }
                                            if is_new_2 {
                                                // Destroy the function without releasing any references
                                                *func_2
                                                    .add(AS_C_SCRIPT_FUNCTION_ID)
                                                    .cast::<i32>() = 0i32;
                                                if (!(*func_2
                                                    .add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA)
                                                    .cast::<Ptr>())
                                                .is_null())
                                                {
                                                    array::Array::<u32>::set_length(
                                                        (*func_2
                                                            .add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA)
                                                            .cast::<Ptr>())
                                                        .add(SCRIPT_FUNCTION_DATA_BYTE_CODE),
                                                        (0i32 as u32),
                                                    );
                                                }
                                                super::as_scriptfunction::as_c_script_function_release_internal(func_2);
                                            }
                                        } else {
                                            // If the method is the assignment operator we need to replace the default implementation
                                            if (((super::as_string::eq_c(
                                                func_2.add(AS_C_SCRIPT_FUNCTION_NAME),
                                                c_text(c"opAssign"),
                                            ) && (array::get_length(
                                                func_2.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                                            ) == (1i32 as u32)))
                                                && (super::as_datatype::info(array::Array::<
                                                    array::DataType,
                                                >::at(
                                                    func_2
                                                        .add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                                                    (0i32 as u32),
                                                )) == *func_2
                                                    .add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE)
                                                    .cast::<Ptr>()))
                                                && (((*(array::Array::<u32>::at(
                                                    func_2.add(AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS),
                                                    (0i32 as u32),
                                                ))
                                                .cast::<u32>()
                                                    as i32)
                                                    & (AS_TM_INREF as i32))
                                                    != 0i32))
                                            {
                                                super::as_scriptfunction::as_c_script_function_release_internal(
                                                    *(array::Array::<Ptr>::at(
                                                        (*this
                                                            .add(AS_C_READER_ENGINE)
                                                            .cast::<Ptr>())
                                                        .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                                                        (*ot_2
                                                            .add(AS_C_OBJECT_TYPE_BEH)
                                                            .add(AS_S_TYPE_BEHAVIOUR_COPY)
                                                            .cast::<i32>()
                                                            as u32),
                                                    ))
                                                    .cast::<Ptr>(),
                                                );
                                                *ot_2
                                                    .add(AS_C_OBJECT_TYPE_BEH)
                                                    .add(AS_S_TYPE_BEHAVIOUR_COPY)
                                                    .cast::<i32>() = *func_2
                                                    .add(AS_C_SCRIPT_FUNCTION_ID)
                                                    .cast::<i32>();
                                                super::as_scriptfunction::as_c_script_function_add_ref_internal(func_2);
                                            }
                                            array::Array::<i32>::push_last(
                                                ot_2.add(AS_C_OBJECT_TYPE_METHODS),
                                                func_2.add(AS_C_SCRIPT_FUNCTION_ID),
                                            );
                                            super::as_scriptfunction::as_c_script_function_add_ref_internal(func_2);
                                        }
                                    } else {
                                        self::as_c_reader_error(this, c_text(c"LoadByteCode failed. The bytecode is invalid. Number of bytes read from stream: %d"));
                                    }
                                }
                                n_6 = n_6.wrapping_add(1i32);
                            }
                        }
                        // virtualFunctionTable[]
                        size = (self::as_c_reader_read_encoded_u_int(this) as i32);
                        {
                            n_6 = 0i32;
                            while (n_6 < size) {
                                {
                                    let mut is_new_3: bool = false;
                                    let mut func_3: Ptr = self::as_c_reader_read_function(
                                        this,
                                        (&raw mut is_new_3).cast::<u8>(),
                                        !shared_exists_2,
                                        !shared_exists_2,
                                        !shared_exists_2,
                                        NULL,
                                    );
                                    if (!func_3.is_null()) {
                                        if shared_exists_2 {
                                            // Find the real function in the object, and update the savedFunctions array
                                            let mut found_5: bool = false;
                                            {
                                                let mut f_4: u32 = (0i32 as u32);
                                                'cycle_12: while (f_4
                                                    < array::get_length(ot_2.add(
                                                        AS_C_OBJECT_TYPE_VIRTUAL_FUNCTION_TABLE,
                                                    )))
                                                {
                                                    {
                                                        let mut real_func_5: Ptr =
                                                            *(array::Array::<Ptr>::at(ot_2.add(AS_C_OBJECT_TYPE_VIRTUAL_FUNCTION_TABLE), f_4)).cast::<Ptr>();
                                                        if super::as_scriptfunction::as_c_script_function_is_signature_equal(real_func_5, func_3) {
                                                            // If the function is not the last, then the substitution has already occurred before
                                                            if (*(array::Array::<Ptr>::at(
                                                                this.add(AS_C_READER_SAVED_FUNCTIONS),
                                                                (array::get_length(this.add(AS_C_READER_SAVED_FUNCTIONS))).wrapping_sub(1i32 as u32),
                                                            ))
                                                            .cast::<Ptr>()
                                                                == func_3)
                                                            {
                                                                *(array::Array::<Ptr>::at(
                                                                    this.add(AS_C_READER_SAVED_FUNCTIONS),
                                                                    (array::get_length(this.add(AS_C_READER_SAVED_FUNCTIONS))).wrapping_sub(1i32 as u32),
                                                                ))
                                                                .cast::<Ptr>() = real_func_5;
                                                            }
                                                            found_5 = true;
                                                            array::Array::<Ptr>::push_last(
                                                                (*this.add(AS_C_READER_MODULE).cast::<Ptr>()).add(AS_C_MODULE_SCRIPT_FUNCTIONS),
                                                                (&raw mut real_func_5).cast::<u8>(),
                                                            );
                                                            super::as_scriptfunction::as_c_script_function_add_ref_internal(real_func_5);
                                                            {
                                                                let mut tmp_8 = std::pin::pin!(Storage::<1>::new(None));
                                                                super::map::Map::<Ptr,bool>::insert(
                                                                    this.add(AS_C_READER_DONT_TRANSLATE),
                                                                    (&raw mut real_func_5).cast::<u8>(),
                                                                    tmp_8.put(true),
                                                                );
                                                            }
                                                            break 'cycle_12;
                                                        }
                                                    }
                                                    f_4 = f_4.wrapping_add(1u32);
                                                }
                                            }
                                            if (!found_5) {
                                                let mut str_value_8_storage = std::pin::pin!(
                                                    Storage::<24>::new(Some(as_string::destroy))
                                                );
                                                let str_value_8 =
                                                    str_value_8_storage.create(|dst| {
                                                        super::as_string::init(dst);
                                                    });
                                                super::as_string::format_name(
                                                    str_value_8,
                                                    c_text(c"Shared type '%s' doesn't match the original declaration in other module"),
                                                    super::dispatch::c_type_info_get_name(type_value),
                                                );
                                                super::dispatch::c_script_engine_write_message(
                                                    *this.add(AS_C_READER_ENGINE).cast::<Ptr>(),
                                                    c_text(c""),
                                                    0i32,
                                                    0i32,
                                                    AS_MSGTYPE_ERROR,
                                                    super::as_string::address(str_value_8),
                                                );
                                                self::as_c_reader_error(this, c_text(c"LoadByteCode failed. The bytecode is invalid. Number of bytes read from stream: %d"));
                                            }
                                            if is_new_3 {
                                                // Destroy the function without releasing any references
                                                *func_3
                                                    .add(AS_C_SCRIPT_FUNCTION_ID)
                                                    .cast::<i32>() = 0i32;
                                                if (!(*func_3
                                                    .add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA)
                                                    .cast::<Ptr>())
                                                .is_null())
                                                {
                                                    array::Array::<u32>::set_length(
                                                        (*func_3
                                                            .add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA)
                                                            .cast::<Ptr>())
                                                        .add(SCRIPT_FUNCTION_DATA_BYTE_CODE),
                                                        (0i32 as u32),
                                                    );
                                                }
                                                super::as_scriptfunction::as_c_script_function_release_internal(func_3);
                                            }
                                        } else {
                                            array::Array::<Ptr>::push_last(
                                                ot_2.add(AS_C_OBJECT_TYPE_VIRTUAL_FUNCTION_TABLE),
                                                (&raw mut func_3).cast::<u8>(),
                                            );
                                            super::as_scriptfunction::as_c_script_function_add_ref_internal(func_3);
                                        }
                                    } else {
                                        self::as_c_reader_error(this, c_text(c"LoadByteCode failed. The bytecode is invalid. Number of bytes read from stream: %d"));
                                    }
                                }
                                n_6 = n_6.wrapping_add(1i32);
                            }
                        }
                    }
                }
            } else {
                if (phase == 3i32) {
                    // external shared types doesn't store this
                    if (((*type_value.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_SHARED)
                        != 0u32)
                        && (array::Array::<Ptr>::index_of(
                            (*this.add(AS_C_READER_MODULE).cast::<Ptr>())
                                .add(AS_C_MODULE_EXTERNAL_TYPES),
                            (&raw mut type_value).cast::<u8>(),
                        ) >= 0i32))
                    {
                        return;
                    }
                    let mut ot_3: Ptr = super::as_typeinfo::cast_to_object_type(type_value);

                    // properties[]
                    let mut size_2: u32 = self::as_c_reader_read_encoded_u_int(this);
                    {
                        let mut n_7: u32 = (0i32 as u32);
                        while (n_7 < size_2) {
                            {
                                self::as_c_reader_read_object_property(this, ot_3);
                            }
                            n_7 = n_7.wrapping_add(1u32);
                        }
                    }
                }
            }
        }
    }
}

// asCReader::ReadEncodedUInt16
#[unsafe(export_name = "_ZN9asCReader17ReadEncodedUInt16Ev")]
pub(crate) unsafe extern "C" fn as_c_reader_read_encoded_u_int16(this: Ptr) -> u16 {
    unsafe {
        let mut dw: u32 = self::as_c_reader_read_encoded_u_int(this);
        if ((dw.wrapping_shr(16i32 as u32) != (0i32 as u32))
            && (dw.wrapping_shr(16i32 as u32) != (65535i32 as u32)))
        {
            self::as_c_reader_error(this, c_text(c"LoadByteCode failed. The bytecode is invalid. Number of bytes read from stream: %d"));
        }
        ((dw & (65535i32 as u32)) as u16)
    }
}

// asCReader::ReadEncodedUInt
#[unsafe(export_name = "_ZN9asCReader15ReadEncodedUIntEv")]
pub(crate) unsafe extern "C" fn as_c_reader_read_encoded_u_int(this: Ptr) -> u32 {
    unsafe {
        let mut qw: u64 = self::as_c_reader_read_encoded_u_int64(this);
        if ((qw.wrapping_shr(32i32 as u32) != (0i32 as u64))
            && (qw.wrapping_shr(32i32 as u32) != (4294967295u32 as u64)))
        {
            self::as_c_reader_error(this, c_text(c"LoadByteCode failed. The bytecode is invalid. Number of bytes read from stream: %d"));
        }
        ((qw & (4294967295u32 as u64)) as u32)
    }
}

// asCReader::ReadEncodedUInt64
#[unsafe(export_name = "_ZN9asCReader17ReadEncodedUInt64Ev")]
pub(crate) unsafe extern "C" fn as_c_reader_read_encoded_u_int64(this: Ptr) -> u64 {
    unsafe {
        let mut i: u64 = (0i32 as u64);
        let mut b: u8 = 0u8;
        self::as_c_reader_read_data(this, (&raw mut b).cast::<u8>(), (1i32 as u32));
        let mut is_negative: bool = ((b as i32) & 128i32) != 0i32;
        b = (((b as i32) & 127i32) as u8);
        if (((b as i32) & 127i32) == 127i32) {
            self::as_c_reader_read_data(this, (&raw mut b).cast::<u8>(), (1i32 as u32));
            i = (b as u64).wrapping_shl(56i32 as u32);
            self::as_c_reader_read_data(this, (&raw mut b).cast::<u8>(), (1i32 as u32));
            i = i.wrapping_add((b as u64).wrapping_shl(48i32 as u32));
            self::as_c_reader_read_data(this, (&raw mut b).cast::<u8>(), (1i32 as u32));
            i = i.wrapping_add((b as u64).wrapping_shl(40i32 as u32));
            self::as_c_reader_read_data(this, (&raw mut b).cast::<u8>(), (1i32 as u32));
            i = i.wrapping_add((b as u64).wrapping_shl(32i32 as u32));
            self::as_c_reader_read_data(this, (&raw mut b).cast::<u8>(), (1i32 as u32));
            i = i.wrapping_add((b as u32).wrapping_shl(24i32 as u32) as u64);
            self::as_c_reader_read_data(this, (&raw mut b).cast::<u8>(), (1i32 as u32));
            i = i.wrapping_add((b as u32).wrapping_shl(16i32 as u32) as u64);
            self::as_c_reader_read_data(this, (&raw mut b).cast::<u8>(), (1i32 as u32));
            i = i.wrapping_add((b as u32).wrapping_shl(8i32 as u32) as u64);
            self::as_c_reader_read_data(this, (&raw mut b).cast::<u8>(), (1i32 as u32));
            i = i.wrapping_add(b as u64);
        } else {
            if (((b as i32) & 126i32) == 126i32) {
                i = (((b as i32) & 1i32) as u64).wrapping_shl(48i32 as u32);
                self::as_c_reader_read_data(this, (&raw mut b).cast::<u8>(), (1i32 as u32));
                i = i.wrapping_add((b as u64).wrapping_shl(40i32 as u32));
                self::as_c_reader_read_data(this, (&raw mut b).cast::<u8>(), (1i32 as u32));
                i = i.wrapping_add((b as u64).wrapping_shl(32i32 as u32));
                self::as_c_reader_read_data(this, (&raw mut b).cast::<u8>(), (1i32 as u32));
                i = i.wrapping_add((b as u32).wrapping_shl(24i32 as u32) as u64);
                self::as_c_reader_read_data(this, (&raw mut b).cast::<u8>(), (1i32 as u32));
                i = i.wrapping_add((b as u32).wrapping_shl(16i32 as u32) as u64);
                self::as_c_reader_read_data(this, (&raw mut b).cast::<u8>(), (1i32 as u32));
                i = i.wrapping_add((b as u32).wrapping_shl(8i32 as u32) as u64);
                self::as_c_reader_read_data(this, (&raw mut b).cast::<u8>(), (1i32 as u32));
                i = i.wrapping_add(b as u64);
            } else {
                if (((b as i32) & 124i32) == 124i32) {
                    i = (((b as i32) & 3i32) as u64).wrapping_shl(40i32 as u32);
                    self::as_c_reader_read_data(this, (&raw mut b).cast::<u8>(), (1i32 as u32));
                    i = i.wrapping_add((b as u64).wrapping_shl(32i32 as u32));
                    self::as_c_reader_read_data(this, (&raw mut b).cast::<u8>(), (1i32 as u32));
                    i = i.wrapping_add((b as u32).wrapping_shl(24i32 as u32) as u64);
                    self::as_c_reader_read_data(this, (&raw mut b).cast::<u8>(), (1i32 as u32));
                    i = i.wrapping_add((b as u32).wrapping_shl(16i32 as u32) as u64);
                    self::as_c_reader_read_data(this, (&raw mut b).cast::<u8>(), (1i32 as u32));
                    i = i.wrapping_add((b as u32).wrapping_shl(8i32 as u32) as u64);
                    self::as_c_reader_read_data(this, (&raw mut b).cast::<u8>(), (1i32 as u32));
                    i = i.wrapping_add(b as u64);
                } else {
                    if (((b as i32) & 120i32) == 120i32) {
                        i = (((b as i32) & 7i32) as u64).wrapping_shl(32i32 as u32);
                        self::as_c_reader_read_data(this, (&raw mut b).cast::<u8>(), (1i32 as u32));
                        i = i.wrapping_add((b as u32).wrapping_shl(24i32 as u32) as u64);
                        self::as_c_reader_read_data(this, (&raw mut b).cast::<u8>(), (1i32 as u32));
                        i = i.wrapping_add((b as u32).wrapping_shl(16i32 as u32) as u64);
                        self::as_c_reader_read_data(this, (&raw mut b).cast::<u8>(), (1i32 as u32));
                        i = i.wrapping_add((b as u32).wrapping_shl(8i32 as u32) as u64);
                        self::as_c_reader_read_data(this, (&raw mut b).cast::<u8>(), (1i32 as u32));
                        i = i.wrapping_add(b as u64);
                    } else {
                        if (((b as i32) & 112i32) == 112i32) {
                            i = ((((b as i32) & 15i32) as u32).wrapping_shl(24i32 as u32) as u64);
                            self::as_c_reader_read_data(
                                this,
                                (&raw mut b).cast::<u8>(),
                                (1i32 as u32),
                            );
                            i = i.wrapping_add((b as u32).wrapping_shl(16i32 as u32) as u64);
                            self::as_c_reader_read_data(
                                this,
                                (&raw mut b).cast::<u8>(),
                                (1i32 as u32),
                            );
                            i = i.wrapping_add((b as u32).wrapping_shl(8i32 as u32) as u64);
                            self::as_c_reader_read_data(
                                this,
                                (&raw mut b).cast::<u8>(),
                                (1i32 as u32),
                            );
                            i = i.wrapping_add(b as u64);
                        } else {
                            if (((b as i32) & 96i32) == 96i32) {
                                i = ((((b as i32) & 31i32) as u32).wrapping_shl(16i32 as u32)
                                    as u64);
                                self::as_c_reader_read_data(
                                    this,
                                    (&raw mut b).cast::<u8>(),
                                    (1i32 as u32),
                                );
                                i = i.wrapping_add((b as u32).wrapping_shl(8i32 as u32) as u64);
                                self::as_c_reader_read_data(
                                    this,
                                    (&raw mut b).cast::<u8>(),
                                    (1i32 as u32),
                                );
                                i = i.wrapping_add(b as u64);
                            } else {
                                if (((b as i32) & 64i32) == 64i32) {
                                    i = ((((b as i32) & 63i32) as u32).wrapping_shl(8i32 as u32)
                                        as u64);
                                    self::as_c_reader_read_data(
                                        this,
                                        (&raw mut b).cast::<u8>(),
                                        (1i32 as u32),
                                    );
                                    i = i.wrapping_add(b as u64);
                                } else {
                                    i = (b as u64);
                                }
                            }
                        }
                    }
                }
            }
        }
        if is_negative {
            i = ((i as i64).wrapping_neg() as u64);
        }
        i
    }
}

// asCReader::ReadString
#[unsafe(export_name = "_ZN9asCReader10ReadStringEP9asCString")]
pub(crate) unsafe extern "C" fn as_c_reader_read_string(this: Ptr, mut str_value: Ptr) {
    unsafe {
        let mut len: u32 = self::as_c_reader_read_encoded_u_int(this);
        if ((len & (1i32 as u32)) != 0u32) {
            let mut idx: u32 = len.wrapping_div(2i32 as u32);
            if (idx < array::get_length(this.add(AS_C_READER_SAVED_STRINGS))) {
                super::as_string::assign_copy(
                    str_value,
                    array::Array::<array::Text>::at(this.add(AS_C_READER_SAVED_STRINGS), idx),
                );
            } else {
                self::as_c_reader_error(this, c_text(c"LoadByteCode failed. The bytecode is invalid. Number of bytes read from stream: %d"));
            }
        } else {
            if (len > (0i32 as u32)) {
                len = len.wrapping_div(2i32 as u32);
                super::as_string::set_length(str_value, (len as u64));
                let mut r: i32 = super::dispatch::i_binary_stream_read(
                    *this.add(AS_C_READER_STREAM).cast::<Ptr>(),
                    super::as_string::address(str_value),
                    len,
                );
                if (r < 0i32) {
                    self::as_c_reader_error(this, c_text(c"Unexpected end of file"));
                }
                array::Array::<array::Text>::push_last(
                    this.add(AS_C_READER_SAVED_STRINGS),
                    str_value,
                );
            } else {
                super::as_string::set_length(str_value, (0i32 as u64));
            }
        }
    }
}

// asCReader::ReadGlobalProperty
#[unsafe(export_name = "_ZN9asCReader18ReadGlobalPropertyEv")]
pub(crate) unsafe extern "C" fn as_c_reader_read_global_property(this: Ptr) {
    unsafe {
        let mut name_storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
        let name = name_storage.create(|dst| {
            super::as_string::init(dst);
        });
        let mut type_value_storage =
            std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
        let type_value = type_value_storage.create(|dst| {
            super::as_datatype::init(dst);
        });
        self::as_c_reader_read_string(this, name);
        let mut ns_storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
        let ns = ns_storage.create(|dst| {
            super::as_string::init(dst);
        });
        self::as_c_reader_read_string(this, ns);
        let mut name_space: Ptr = super::as_scriptengine::as_c_script_engine_add_name_space(
            *this.add(AS_C_READER_ENGINE).cast::<Ptr>(),
            super::as_string::address(ns),
        );
        self::as_c_reader_read_data_type(this, type_value);
        let mut prop: Ptr = super::as_module::as_c_module_allocate_global_property(
            *this.add(AS_C_READER_MODULE).cast::<Ptr>(),
            super::as_string::address(name),
            type_value,
            name_space,
        );
        // Read the initialization function
        let mut is_new: bool = false;
        // Do not add the function to the GC at this time. It will
        // only be added to the GC when the module releases the property
        let mut func: Ptr = self::as_c_reader_read_function(
            this,
            (&raw mut is_new).cast::<u8>(),
            false,
            true,
            false,
            NULL,
        );
        if (!func.is_null()) {
            // Make sure the function knows it is owned by the module
            *func.add(AS_C_SCRIPT_FUNCTION_MODULE).cast::<Ptr>() =
                *this.add(AS_C_READER_MODULE).cast::<Ptr>();
            super::as_globalproperty::as_c_global_property_set_init_func(prop, func);
            super::as_scriptfunction::as_c_script_function_release_internal(func);
        }
    }
}

// asCReader::ReadObjectProperty
#[unsafe(export_name = "_ZN9asCReader18ReadObjectPropertyEP13asCObjectType")]
pub(crate) unsafe extern "C" fn as_c_reader_read_object_property(this: Ptr, mut ot: Ptr) {
    unsafe {
        let mut name_storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
        let name = name_storage.create(|dst| {
            super::as_string::init(dst);
        });
        self::as_c_reader_read_string(this, name);
        let mut dt_storage = std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
        let dt = dt_storage.create(|dst| {
            super::as_datatype::init(dst);
        });
        self::as_c_reader_read_data_type(this, dt);
        let mut flags: i32 = (self::as_c_reader_read_encoded_u_int(this) as i32);
        let mut is_private: bool = (flags & 1i32) != 0i32;
        let mut is_protected: bool = (flags & 2i32) != 0i32;
        let mut is_inherited: bool = (flags & 4i32) != 0i32;
        // TODO: shared: If the type is shared and pre-existing, we should just
        // validate that the loaded methods match the original
        if ({
            let mut tmp = std::pin::pin!(Storage::<8>::new(None));
            !(super::map::Map::<Ptr, bool>::find(
                this.add(AS_C_READER_EXISTING_SHARED),
                null_mut::<u8>(),
                tmp.put(ot),
            ))
        }) {
            super::as_objecttype::as_c_object_type_add_property_to_class(
                ot,
                name,
                dt,
                is_private,
                is_protected,
                is_inherited,
            );
        }
    }
}

// asCReader::ReadDataType
#[unsafe(export_name = "_ZN9asCReader12ReadDataTypeEP11asCDataType")]
pub(crate) unsafe extern "C" fn as_c_reader_read_data_type(this: Ptr, mut dt: Ptr) {
    unsafe {
        // Check if this is a previously used type
        let mut idx: u32 = self::as_c_reader_read_encoded_u_int(this);
        if (idx != (0i32 as u32)) {
            // Get the datatype from the cache
            super::as_datatype::as_c_data_type_assign(
                dt,
                array::Array::<array::DataType>::at(
                    this.add(AS_C_READER_SAVED_DATA_TYPES),
                    idx.wrapping_sub(1i32 as u32),
                ),
            );
            return;
        }
        // Read the type definition
        let mut token_type: u32 = self::as_c_reader_read_encoded_u_int(this);
        // Reserve a spot in the savedDataTypes
        let mut save_slot: u32 = array::get_length(this.add(AS_C_READER_SAVED_DATA_TYPES));
        {
            let mut tmp = std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
            array::Array::<array::DataType>::push_last(
                this.add(AS_C_READER_SAVED_DATA_TYPES),
                tmp.create(|dst| {
                    super::as_datatype::init(dst);
                }),
            );
        }
        // Read the datatype for the first time
        let mut ti: Ptr = null_mut::<u8>();
        if ((token_type as i32) == (TT_IDENTIFIER as i32)) {
            ti = self::as_c_reader_read_type_info(this);
        }
        // Read type flags as a bitmask
        // Endian-safe code
        let mut is_object_handle: bool = false;
        let mut is_handle_to_const: bool = false;
        let mut is_reference: bool = false;
        let mut is_read_only: bool = false;
        let mut b: i8 = (0i32 as i8);
        self::as_c_reader_read_data(this, (&raw mut b).cast::<u8>(), (1i32 as u32));
        is_object_handle = (((b as i32).wrapping_shr(0i32 as u32) & 1i32) != 0i32);
        is_handle_to_const = (((b as i32).wrapping_shr(1i32 as u32) & 1i32) != 0i32);
        is_reference = (((b as i32).wrapping_shr(2i32 as u32) & 1i32) != 0i32);
        is_read_only = (((b as i32).wrapping_shr(3i32 as u32) & 1i32) != 0i32);
        if ((token_type as i32) == (TT_IDENTIFIER as i32)) {
            {
                let mut tmp_2 =
                    std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
                super::as_datatype::as_c_data_type_assign(
                    dt,
                    tmp_2.create(|dst| {
                        super::as_datatype::named(dst, ti, false);
                    }),
                );
            }
        } else {
            {
                let mut tmp_3 =
                    std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
                super::as_datatype::as_c_data_type_assign(
                    dt,
                    tmp_3.create(|dst| {
                        super::as_datatype::primitive(dst, token_type, false);
                    }),
                );
            }
        }
        if is_object_handle {
            super::as_datatype::as_c_data_type_make_read_only(dt, is_handle_to_const);
            // Here we must allow a scoped type to be a handle
            // e.g. if the datatype is for a system function
            super::as_datatype::as_c_data_type_make_handle(dt, true, true);
        }
        super::as_datatype::as_c_data_type_make_read_only(dt, is_read_only);
        super::as_datatype::as_c_data_type_make_reference(dt, is_reference);
        // Update the previously saved slot
        super::as_datatype::as_c_data_type_assign(
            array::Array::<array::DataType>::at(this.add(AS_C_READER_SAVED_DATA_TYPES), save_slot),
            dt,
        );
    }
}

// asCReader::ReadTypeInfo
#[unsafe(export_name = "_ZN9asCReader12ReadTypeInfoEv")]
pub(crate) unsafe extern "C" fn as_c_reader_read_type_info(this: Ptr) -> Ptr {
    unsafe {
        let mut ot: Ptr = null_mut::<u8>();
        let mut ch: i8 = 0i8;
        self::as_c_reader_read_data(this, (&raw mut ch).cast::<u8>(), (1i32 as u32));
        if ((ch as i32) == (97i8 as i32)) {
            // Read the name of the template type
            let mut type_name_storage =
                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
            let type_name = type_name_storage.create(|dst| {
                super::as_string::init(dst);
            });
            let mut ns_storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
            let ns = ns_storage.create(|dst| {
                super::as_string::init(dst);
            });
            self::as_c_reader_read_string(this, type_name);
            self::as_c_reader_read_string(this, ns);
            let mut name_space: Ptr = super::as_scriptengine::as_c_script_engine_add_name_space(
                *this.add(AS_C_READER_ENGINE).cast::<Ptr>(),
                super::as_string::address(ns),
            );
            let mut tmp: Ptr = {
                let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                super::as_scriptengine::as_c_script_engine_get_registered_type(
                    *this.add(AS_C_READER_ENGINE).cast::<Ptr>(),
                    tmp_2.create(|dst| {
                        super::as_string::from_c(dst, super::as_string::address(type_name));
                    }),
                    name_space,
                )
            };
            let mut tmpl: Ptr = super::as_typeinfo::cast_to_object_type(tmp);
            if tmpl.is_null() {
                let mut str_value_storage =
                    std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                let str_value = str_value_storage.create(|dst| {
                    super::as_string::init(dst);
                });
                super::as_string::format_name(
                    str_value,
                    c_text(c"Template type '%s' doesn't exist"),
                    super::as_string::address(type_name),
                );
                super::dispatch::c_script_engine_write_message(
                    *this.add(AS_C_READER_ENGINE).cast::<Ptr>(),
                    c_text(c""),
                    0i32,
                    0i32,
                    AS_MSGTYPE_ERROR,
                    super::as_string::address(str_value),
                );
                self::as_c_reader_error(this, c_text(c"LoadByteCode failed. The bytecode is invalid. Number of bytes read from stream: %d"));
                return null_mut::<u8>();
            }
            let mut num_sub_types: u32 = self::as_c_reader_read_encoded_u_int(this);
            let mut sub_types_storage = std::pin::pin!(Storage::<32>::new(Some(
                array::Array::<array::DataType>::destroy
            )));
            let sub_types = sub_types_storage.create(|dst| {
                array::init(dst);
            });
            {
                let mut n: u32 = (0i32 as u32);
                while (n < num_sub_types) {
                    {
                        self::as_c_reader_read_data(
                            this,
                            (&raw mut ch).cast::<u8>(),
                            (1i32 as u32),
                        );
                        if ((ch as i32) == (115i8 as i32)) {
                            let mut dt_storage = std::pin::pin!(Storage::<24>::new(Some(
                                super::as_datatype::destroy
                            )));
                            let dt = dt_storage.create(|dst| {
                                super::as_datatype::init(dst);
                            });
                            self::as_c_reader_read_data_type(this, dt);
                            array::Array::<array::DataType>::push_last(sub_types, dt);
                        } else {
                            let mut token_type: u32 = self::as_c_reader_read_encoded_u_int(this);
                            let mut dt_2_storage = std::pin::pin!(Storage::<24>::new(Some(
                                super::as_datatype::destroy
                            )));
                            let dt_2 = dt_2_storage.create(|dst| {
                                super::as_datatype::primitive(dst, token_type, false);
                            });
                            array::Array::<array::DataType>::push_last(sub_types, dt_2);
                        }
                    }
                    n = n.wrapping_add(1u32);
                }
            }
            // Return the actual template if the subtypes are the template's dummy types
            if (array::Array::<array::DataType>::equal(
                tmpl.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES),
                sub_types,
            )) {
                ot = tmpl;
            } else {
                // Get the template instance type based on the loaded subtypes
                ot = super::as_scriptengine::as_c_script_engine_get_template_instance_type(
                    *this.add(AS_C_READER_ENGINE).cast::<Ptr>(),
                    tmpl,
                    sub_types,
                    *this.add(AS_C_READER_MODULE).cast::<Ptr>(),
                );
            }
            if ot.is_null() {
                // Show all subtypes in error message
                let mut sub_storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                let sub = sub_storage.create(|dst| {
                    super::as_datatype::format_local(
                        dst,
                        array::Array::<array::DataType>::at(sub_types, (0i32 as u32)),
                        name_space,
                    );
                });
                {
                    let mut n_2: u32 = (1i32 as u32);
                    while (n_2 < array::get_length(sub_types)) {
                        {
                            super::as_string::append_c(sub, c_text(c","));
                            {
                                let mut tmp_3 =
                                    std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                                super::as_string::append_string(
                                    sub,
                                    tmp_3.create(|dst| {
                                        super::as_datatype::format_local(
                                            dst,
                                            array::Array::<array::DataType>::at(sub_types, n_2),
                                            name_space,
                                        );
                                    }),
                                );
                            }
                        }
                        n_2 = n_2.wrapping_add(1u32);
                    }
                }
                let mut str_value_2_storage =
                    std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                let str_value_2 = str_value_2_storage.create(|dst| {
                    super::as_string::init(dst);
                });
                super::as_string::format_names(
                    str_value_2,
                    c_text(c"Attempting to instantiate invalid template type '%s<%s>'"),
                    super::as_string::address(type_name),
                    super::as_string::address(sub),
                );
                super::dispatch::c_script_engine_write_message(
                    *this.add(AS_C_READER_ENGINE).cast::<Ptr>(),
                    c_text(c""),
                    0i32,
                    0i32,
                    AS_MSGTYPE_ERROR,
                    super::as_string::address(str_value_2),
                );
                self::as_c_reader_error(this, c_text(c"LoadByteCode failed. The bytecode is invalid. Number of bytes read from stream: %d"));
                return null_mut::<u8>();
            }
        } else {
            if ((ch as i32) == (108i8 as i32)) {
                let mut st: Ptr =
                    super::as_typeinfo::cast_to_object_type(self::as_c_reader_read_type_info(this));
                if (st.is_null()
                    || (*st
                        .add(AS_C_OBJECT_TYPE_BEH)
                        .add(AS_S_TYPE_BEHAVIOUR_LIST_FACTORY)
                        .cast::<i32>()
                        == 0i32))
                {
                    self::as_c_reader_error(this, c_text(c"LoadByteCode failed. The bytecode is invalid. Number of bytes read from stream: %d"));
                    return null_mut::<u8>();
                }
                ot = super::as_scriptengine::as_c_script_engine_get_list_pattern_type(
                    *this.add(AS_C_READER_ENGINE).cast::<Ptr>(),
                    *st.add(AS_C_OBJECT_TYPE_BEH)
                        .add(AS_S_TYPE_BEHAVIOUR_LIST_FACTORY)
                        .cast::<i32>(),
                );
            } else {
                if ((ch as i32) == (115i8 as i32)) {
                    // Read the name of the template subtype
                    let mut type_name_2_storage =
                        std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                    let type_name_2 = type_name_2_storage.create(|dst| {
                        super::as_string::init(dst);
                    });
                    self::as_c_reader_read_string(this, type_name_2);
                    // Find the template subtype
                    ot = null_mut::<u8>();
                    {
                        let mut n_3: u32 = (0i32 as u32);
                        'cycle_3: while (n_3
                            < array::get_length(
                                (*this.add(AS_C_READER_ENGINE).cast::<Ptr>())
                                    .add(AS_C_SCRIPT_ENGINE_TEMPLATE_SUB_TYPES),
                            ))
                        {
                            {
                                if (!(*(array::Array::<Ptr>::at(
                                    (*this.add(AS_C_READER_ENGINE).cast::<Ptr>())
                                        .add(AS_C_SCRIPT_ENGINE_TEMPLATE_SUB_TYPES),
                                    n_3,
                                ))
                                .cast::<Ptr>())
                                .is_null()
                                    && super::as_string::eq(
                                        (*(array::Array::<Ptr>::at(
                                            (*this.add(AS_C_READER_ENGINE).cast::<Ptr>())
                                                .add(AS_C_SCRIPT_ENGINE_TEMPLATE_SUB_TYPES),
                                            n_3,
                                        ))
                                        .cast::<Ptr>())
                                        .add(AS_C_TYPE_INFO_NAME),
                                        type_name_2,
                                    ))
                                {
                                    ot = *(array::Array::<Ptr>::at(
                                        (*this.add(AS_C_READER_ENGINE).cast::<Ptr>())
                                            .add(AS_C_SCRIPT_ENGINE_TEMPLATE_SUB_TYPES),
                                        n_3,
                                    ))
                                    .cast::<Ptr>();
                                    break 'cycle_3;
                                }
                            }
                            n_3 = n_3.wrapping_add(1u32);
                        }
                    }
                    if ot.is_null() {
                        let mut str_value_3_storage =
                            std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                        let str_value_3 = str_value_3_storage.create(|dst| {
                            super::as_string::init(dst);
                        });
                        super::as_string::format_name(
                            str_value_3,
                            c_text(c"Template subtype '%s' doesn't exist"),
                            super::as_string::address(type_name_2),
                        );
                        super::dispatch::c_script_engine_write_message(
                            *this.add(AS_C_READER_ENGINE).cast::<Ptr>(),
                            c_text(c""),
                            0i32,
                            0i32,
                            AS_MSGTYPE_ERROR,
                            super::as_string::address(str_value_3),
                        );
                        self::as_c_reader_error(this, c_text(c"LoadByteCode failed. The bytecode is invalid. Number of bytes read from stream: %d"));
                        return null_mut::<u8>();
                    }
                } else {
                    if ((ch as i32) == (111i8 as i32)) {
                        // Read the object type name
                        let mut type_name_3_storage =
                            std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                        let type_name_3 = type_name_3_storage.create(|dst| {
                            super::as_string::init(dst);
                        });
                        let mut ns_2_storage =
                            std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                        let ns_2 = ns_2_storage.create(|dst| {
                            super::as_string::init(dst);
                        });
                        self::as_c_reader_read_string(this, type_name_3);
                        self::as_c_reader_read_string(this, ns_2);
                        let mut name_space_2: Ptr =
                            super::as_scriptengine::as_c_script_engine_add_name_space(
                                *this.add(AS_C_READER_ENGINE).cast::<Ptr>(),
                                super::as_string::address(ns_2),
                            );
                        if (((super::as_string::length(type_name_3) != 0u64)
                            && super::as_string::ne_c(type_name_3, c_text(c"$obj")))
                            && super::as_string::ne_c(type_name_3, c_text(c"$func")))
                        {
                            // Find the object type
                            ot = super::as_module::as_c_module_get_type(
                                *this.add(AS_C_READER_MODULE).cast::<Ptr>(),
                                super::as_string::address(type_name_3),
                                name_space_2,
                            );
                            if ot.is_null() {
                                {
                                    let mut tmp_4 = std::pin::pin!(Storage::<24>::new(Some(
                                        as_string::destroy
                                    )));
                                    ot = super::as_scriptengine::as_c_script_engine_get_registered_type(
                                        *this.add(AS_C_READER_ENGINE).cast::<Ptr>(),
                                        tmp_4.create(|dst| {
                                            super::as_string::from_c(
                                                dst,
                                                super::as_string::address(type_name_3),
                                            );
                                        }),
                                        name_space_2,
                                    );
                                }
                            }
                            if ot.is_null() {
                                let mut str_value_4_storage =
                                    std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                                let str_value_4 = str_value_4_storage.create(|dst| {
                                    super::as_string::init(dst);
                                });
                                super::as_string::format_name(
                                    str_value_4,
                                    c_text(c"Object type '%s' doesn't exist"),
                                    super::as_string::address(type_name_3),
                                );
                                super::dispatch::c_script_engine_write_message(
                                    *this.add(AS_C_READER_ENGINE).cast::<Ptr>(),
                                    c_text(c""),
                                    0i32,
                                    0i32,
                                    AS_MSGTYPE_ERROR,
                                    super::as_string::address(str_value_4),
                                );
                                self::as_c_reader_error(this, c_text(c"LoadByteCode failed. The bytecode is invalid. Number of bytes read from stream: %d"));
                                return null_mut::<u8>();
                            }
                        } else {
                            if (super::as_string::eq_c(type_name_3, c_text(c"$obj"))) {
                                ot = (*this.add(AS_C_READER_ENGINE).cast::<Ptr>())
                                    .add(AS_C_SCRIPT_ENGINE_SCRIPT_TYPE_BEHAVIOURS);
                            } else {
                                if (super::as_string::eq_c(type_name_3, c_text(c"$func"))) {
                                    ot = (*this.add(AS_C_READER_ENGINE).cast::<Ptr>())
                                        .add(AS_C_SCRIPT_ENGINE_FUNCTION_BEHAVIOURS);
                                }
                            }
                        }
                    } else {
                        if ((ch as i32) == (99i8 as i32)) {
                            // Read the object type name
                            let mut type_name_4_storage =
                                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                            let type_name_4 = type_name_4_storage.create(|dst| {
                                super::as_string::init(dst);
                            });
                            let mut ns_3_storage =
                                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                            let ns_3 = ns_3_storage.create(|dst| {
                                super::as_string::init(dst);
                            });
                            self::as_c_reader_read_string(this, type_name_4);
                            // Read the parent class
                            let mut parent_class: Ptr = super::as_typeinfo::cast_to_object_type(
                                self::as_c_reader_read_type_info(this),
                            );
                            if parent_class.is_null() {
                                self::as_c_reader_error(this, c_text(c"LoadByteCode failed. The bytecode is invalid. Number of bytes read from stream: %d"));
                                return null_mut::<u8>();
                            }
                            // Find the child type in the parentClass
                            {
                                let mut n_4: u32 = (0i32 as u32);
                                while (n_4
                                    < array::get_length(
                                        parent_class.add(AS_C_OBJECT_TYPE_CHILD_FUNC_DEFS),
                                    ))
                                {
                                    {
                                        if (super::as_string::eq(
                                            (*(array::Array::<Ptr>::at(
                                                parent_class.add(AS_C_OBJECT_TYPE_CHILD_FUNC_DEFS),
                                                n_4,
                                            ))
                                            .cast::<Ptr>())
                                            .add(AS_C_TYPE_INFO_NAME),
                                            type_name_4,
                                        )) {
                                            ot = *(array::Array::<Ptr>::at(
                                                parent_class.add(AS_C_OBJECT_TYPE_CHILD_FUNC_DEFS),
                                                n_4,
                                            ))
                                            .cast::<Ptr>();
                                        }
                                    }
                                    n_4 = n_4.wrapping_add(1u32);
                                }
                            }
                            if ot.is_null() {
                                let mut str_value_5_storage =
                                    std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                                let str_value_5 = str_value_5_storage.create(|dst| {
                                    super::as_string::init(dst);
                                });
                                super::as_string::format_name(
                                    str_value_5,
                                    c_text(c"Object type '%s' doesn't exist"),
                                    super::as_string::address(type_name_4),
                                );
                                super::dispatch::c_script_engine_write_message(
                                    *this.add(AS_C_READER_ENGINE).cast::<Ptr>(),
                                    c_text(c""),
                                    0i32,
                                    0i32,
                                    AS_MSGTYPE_ERROR,
                                    super::as_string::address(str_value_5),
                                );
                                self::as_c_reader_error(this, c_text(c"LoadByteCode failed. The bytecode is invalid. Number of bytes read from stream: %d"));
                                return null_mut::<u8>();
                            }
                        } else {
                            ot = null_mut::<u8>();
                        }
                    }
                }
            }
        }
        ot
    }
}

// asCReader::ReadByteCode
#[unsafe(export_name = "_ZN9asCReader12ReadByteCodeEP17asCScriptFunction")]
pub(crate) unsafe extern "C" fn as_c_reader_read_byte_code(this: Ptr, mut func: Ptr) {
    unsafe {
        // Read number of instructions
        let mut total: u32 = 0u32;
        let mut num_instructions: u32 = 0u32;
        total = {
            num_instructions = self::as_c_reader_read_encoded_u_int(this);
            num_instructions
        };
        // Reserve some space for the instructions
        array::Array::<u32>::allocate_no_construct(
            (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                .add(SCRIPT_FUNCTION_DATA_BYTE_CODE),
            num_instructions,
            false,
        );
        let mut pos: u32 = (0i32 as u32);
        while (num_instructions != 0u32) {
            let mut b: u8 = 0u8;
            self::as_c_reader_read_data(this, (&raw mut b).cast::<u8>(), (1i32 as u32));
            // Allocate the space for the instruction
            let mut len: u32 = (forms::layout(b as usize).words as u32);
            let mut new_size: u32 = (array::get_length(
                (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                    .add(SCRIPT_FUNCTION_DATA_BYTE_CODE),
            ))
            .wrapping_add(len);
            if (array::get_capacity(
                (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                    .add(SCRIPT_FUNCTION_DATA_BYTE_CODE),
            ) < new_size)
            {
                // Determine the average size of the loaded instructions and re-estimate the final size
                let mut size: u32 = ((((new_size as f32)
                    / (total.wrapping_sub(num_instructions) as f32))
                    * (total as f32)) as u32)
                    .wrapping_add(1i32 as u32);
                array::Array::<u32>::allocate_no_construct(
                    (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                        .add(SCRIPT_FUNCTION_DATA_BYTE_CODE),
                    size,
                    true,
                );
            }
            if (!(array::Array::<u32>::set_length_no_construct(
                (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                    .add(SCRIPT_FUNCTION_DATA_BYTE_CODE),
                new_size,
            ))) {
                // Out of memory
                *this.add(AS_C_READER_ERROR).cast::<bool>() = true;
                return;
            }
            let mut bc: Ptr = (array::address_of(
                (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                    .add(SCRIPT_FUNCTION_DATA_BYTE_CODE),
            ))
            .wrapping_offset((pos as isize) * 4);
            pos = pos.wrapping_add(len);
            'choice_2: {
                match (forms::layout(b as usize).form as i32) {
                    key if key == (AS_BCTYPE_NO_ARG as i32) => {
                        *bc.cast::<u8>() = b;
                        bc = bc.wrapping_offset((1i32 as isize) * 4);
                    }
                    key if key == (AS_BCTYPE_W_ARG as i32)
                        || key == (AS_BCTYPE_W_W_ARG as i32)
                        || key == (AS_BCTYPE_R_W_ARG as i32) =>
                    {
                        {
                            *bc.cast::<u8>() = b;
                            // Read the argument
                            let mut w: u16 = self::as_c_reader_read_encoded_u_int16(this);
                            *(bc.wrapping_offset((1i32 as isize) * 2)).cast::<u16>() = w;
                            bc = bc.wrapping_offset((1i32 as isize) * 4);
                        }
                    }
                    key if key == (AS_BCTYPE_R_W_DW_ARG as i32)
                        || key == (AS_BCTYPE_W_W_DW_ARG as i32)
                        || key == (AS_BCTYPE_W_DW_ARG as i32) =>
                    {
                        {
                            *bc.cast::<u8>() = b;
                            // Read the word argument
                            let mut w_2: u16 = self::as_c_reader_read_encoded_u_int16(this);
                            *(bc.wrapping_offset((1i32 as isize) * 2)).cast::<u16>() = w_2;
                            bc = bc.wrapping_offset((1i32 as isize) * 4);
                            // Read the dword argument
                            *({
                                let previous = bc;
                                bc = bc.wrapping_offset((1i32 as isize) * 4);
                                previous
                            })
                            .cast::<u32>() = self::as_c_reader_read_encoded_u_int(this);
                        }
                    }
                    key if key == (AS_BCTYPE_DW_ARG as i32) => {
                        {
                            *bc.cast::<u8>() = b;
                            bc = bc.wrapping_offset((1i32 as isize) * 4);
                            // Read the argument
                            *({
                                let previous = bc;
                                bc = bc.wrapping_offset((1i32 as isize) * 4);
                                previous
                            })
                            .cast::<u32>() = self::as_c_reader_read_encoded_u_int(this);
                        }
                    }
                    key if key == (AS_BCTYPE_DW_DW_ARG as i32) => {
                        {
                            *bc.cast::<u8>() = b;
                            bc = bc.wrapping_offset((1i32 as isize) * 4);
                            // Read the first argument
                            *({
                                let previous = bc;
                                bc = bc.wrapping_offset((1i32 as isize) * 4);
                                previous
                            })
                            .cast::<u32>() = self::as_c_reader_read_encoded_u_int(this);
                            // Read the second argument
                            *({
                                let previous = bc;
                                bc = bc.wrapping_offset((1i32 as isize) * 4);
                                previous
                            })
                            .cast::<u32>() = self::as_c_reader_read_encoded_u_int(this);
                        }
                    }
                    key if key == (AS_BCTYPE_W_W_R_W_R_W_ARG as i32) => {
                        {
                            *bc.cast::<u8>() = b;
                            // Read the first argument
                            let mut w_3: u16 = self::as_c_reader_read_encoded_u_int16(this);
                            *(bc.wrapping_offset((1i32 as isize) * 2)).cast::<u16>() = w_3;
                            bc = bc.wrapping_offset((1i32 as isize) * 4);
                            // Read the second argument
                            w_3 = self::as_c_reader_read_encoded_u_int16(this);
                            *bc.cast::<u16>() = w_3;
                            // Read the third argument
                            w_3 = self::as_c_reader_read_encoded_u_int16(this);
                            *(bc.wrapping_offset((1i32 as isize) * 2)).cast::<u16>() = w_3;
                            bc = bc.wrapping_offset((1i32 as isize) * 4);
                        }
                    }
                    key if key == (AS_BCTYPE_W_W_R_W_ARG as i32)
                        || key == (AS_BCTYPE_R_W_R_W_ARG as i32)
                        || key == (AS_BCTYPE_W_W_W_ARG as i32) =>
                    {
                        {
                            *bc.cast::<u8>() = b;
                            // Read the first argument
                            let mut w_4: u16 = self::as_c_reader_read_encoded_u_int16(this);
                            *(bc.wrapping_offset((1i32 as isize) * 2)).cast::<u16>() = w_4;
                            bc = bc.wrapping_offset((1i32 as isize) * 4);
                            // Read the second argument
                            w_4 = self::as_c_reader_read_encoded_u_int16(this);
                            *bc.cast::<u16>() = w_4;
                            bc = bc.wrapping_offset((1i32 as isize) * 4);
                        }
                    }
                    key if key == (AS_BCTYPE_W_W_R_W_DW_ARG as i32)
                        || key == (AS_BCTYPE_R_W_W_DW_ARG as i32) =>
                    {
                        {
                            *bc.cast::<u8>() = b;
                            // Read the first argument
                            let mut w_5: u16 = self::as_c_reader_read_encoded_u_int16(this);
                            *(bc.wrapping_offset((1i32 as isize) * 2)).cast::<u16>() = w_5;
                            bc = bc.wrapping_offset((1i32 as isize) * 4);
                            // Read the second argument
                            w_5 = self::as_c_reader_read_encoded_u_int16(this);
                            *bc.cast::<u16>() = w_5;
                            bc = bc.wrapping_offset((1i32 as isize) * 4);
                            // Read the third argument
                            let mut dw: u32 = self::as_c_reader_read_encoded_u_int(this);
                            *({
                                let previous = bc;
                                bc = bc.wrapping_offset((1i32 as isize) * 4);
                                previous
                            })
                            .cast::<u32>() = dw;
                        }
                    }
                    key if key == (AS_BCTYPE_QW_ARG as i32) => {
                        {
                            *bc.cast::<u8>() = b;
                            bc = bc.wrapping_offset((1i32 as isize) * 4);
                            // Read the argument
                            let mut qw: u64 = self::as_c_reader_read_encoded_u_int64(this);
                            *bc.cast::<u64>() = qw;
                            bc = bc.wrapping_offset((2i32 as isize) * 4);
                        }
                    }
                    key if key == (AS_BCTYPE_QW_DW_ARG as i32) => {
                        {
                            *bc.cast::<u8>() = b;
                            bc = bc.wrapping_offset((1i32 as isize) * 4);
                            // Read the first argument
                            let mut qw_2: u64 = self::as_c_reader_read_encoded_u_int64(this);
                            *bc.cast::<u64>() = qw_2;
                            bc = bc.wrapping_offset((2i32 as isize) * 4);
                            // Read the second argument
                            let mut dw_2: u32 = self::as_c_reader_read_encoded_u_int(this);
                            *({
                                let previous = bc;
                                bc = bc.wrapping_offset((1i32 as isize) * 4);
                                previous
                            })
                            .cast::<u32>() = dw_2;
                        }
                    }
                    key if key == (AS_BCTYPE_R_W_QW_ARG as i32)
                        || key == (AS_BCTYPE_W_W_QW_ARG as i32) =>
                    {
                        {
                            *bc.cast::<u8>() = b;
                            // Read the first argument
                            let mut w_6: u16 = self::as_c_reader_read_encoded_u_int16(this);
                            *(bc.wrapping_offset((1i32 as isize) * 2)).cast::<u16>() = w_6;
                            bc = bc.wrapping_offset((1i32 as isize) * 4);
                            // Read the argument
                            let mut qw_3: u64 = self::as_c_reader_read_encoded_u_int64(this);
                            *bc.cast::<u64>() = qw_3;
                            bc = bc.wrapping_offset((2i32 as isize) * 4);
                        }
                    }
                    key if key == (AS_BCTYPE_R_W_DW_DW_ARG as i32) => {
                        {
                            *bc.cast::<u8>() = b;
                            // Read the 1st argument
                            let mut w_7: u16 = self::as_c_reader_read_encoded_u_int16(this);
                            *(bc.wrapping_offset((1i32 as isize) * 2)).cast::<u16>() = w_7;
                            bc = bc.wrapping_offset((1i32 as isize) * 4);
                            // Read the 2nd argument
                            *({
                                let previous = bc;
                                bc = bc.wrapping_offset((1i32 as isize) * 4);
                                previous
                            })
                            .cast::<u32>() = self::as_c_reader_read_encoded_u_int(this);
                            // Read the 3rd argument
                            *({
                                let previous = bc;
                                bc = bc.wrapping_offset((1i32 as isize) * 4);
                                previous
                            })
                            .cast::<u32>() = self::as_c_reader_read_encoded_u_int(this);
                        }
                    }
                    _ => {
                        {
                            // Read the next 3 bytes
                            let mut c: u32 = 0u32;
                            let mut t: u8 = 0u8;
                            c = (b as u32);
                            self::as_c_reader_read_data(
                                this,
                                (&raw mut t).cast::<u8>(),
                                (1i32 as u32),
                            );
                            c = c.wrapping_add((t as i32).wrapping_shl(8i32 as u32) as u32);
                            self::as_c_reader_read_data(
                                this,
                                (&raw mut t).cast::<u8>(),
                                (1i32 as u32),
                            );
                            c = c.wrapping_add((t as i32).wrapping_shl(16i32 as u32) as u32);
                            self::as_c_reader_read_data(
                                this,
                                (&raw mut t).cast::<u8>(),
                                (1i32 as u32),
                            );
                            c = c.wrapping_add((t as i32).wrapping_shl(24i32 as u32) as u32);
                            *({
                                let previous = bc;
                                bc = bc.wrapping_offset((1i32 as isize) * 4);
                                previous
                            })
                            .cast::<u32>() = c;
                            c = (*((&raw mut c).cast::<u8>()).cast::<u8>() as u32);
                            // Read the bc as is
                            {
                                let mut n: i32 = 1i32;
                                while (n < forms::layout(c as usize).words) {
                                    {
                                        self::as_c_reader_read_data(
                                            this,
                                            {
                                                let previous = bc;
                                                bc = bc.wrapping_offset((1i32 as isize) * 4);
                                                previous
                                            },
                                            (4i32 as u32),
                                        );
                                    }
                                    n = n.wrapping_add(1i32);
                                }
                            }
                        }
                    }
                }
            }
            num_instructions = num_instructions.wrapping_sub(1u32);
        }
        // Correct the final size in case we over-estimated it
        array::Array::<u32>::set_length_no_construct(
            (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                .add(SCRIPT_FUNCTION_DATA_BYTE_CODE),
            pos,
        );
    }
}

// asCReader::ReadUsedTypeIds
#[unsafe(export_name = "_ZN9asCReader15ReadUsedTypeIdsEv")]
pub(crate) unsafe extern "C" fn as_c_reader_read_used_type_ids(this: Ptr) {
    unsafe {
        let mut count: u32 = self::as_c_reader_read_encoded_u_int(this);
        array::Array::<i32>::allocate(this.add(AS_C_READER_USED_TYPE_IDS), count, false);
        {
            let mut n: u32 = (0i32 as u32);
            while (n < count) {
                {
                    let mut dt_storage =
                        std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
                    let dt = dt_storage.create(|dst| {
                        super::as_datatype::init(dst);
                    });
                    self::as_c_reader_read_data_type(this, dt);
                    {
                        let mut tmp = std::pin::pin!(Storage::<4>::new(None));
                        array::Array::<i32>::push_last(
                            this.add(AS_C_READER_USED_TYPE_IDS),
                            tmp.put(super::as_scriptengine::as_c_script_engine_get_type_id_from_data_type(
                                *this.add(AS_C_READER_ENGINE).cast::<Ptr>(),
                                dt,
                            )),
                        );
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
    }
}

// asCReader::ReadUsedGlobalProps
#[unsafe(export_name = "_ZN9asCReader19ReadUsedGlobalPropsEv")]
pub(crate) unsafe extern "C" fn as_c_reader_read_used_global_props(this: Ptr) {
    unsafe {
        let mut c: i32 = (self::as_c_reader_read_encoded_u_int(this) as i32);
        array::Array::<Ptr>::allocate(
            this.add(AS_C_READER_USED_GLOBAL_PROPERTIES),
            (c as u32),
            false,
        );
        {
            let mut n: i32 = 0i32;
            while (n < c) {
                {
                    let mut name_storage =
                        std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                    let name = name_storage.create(|dst| {
                        super::as_string::init(dst);
                    });
                    let mut ns_storage =
                        std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                    let ns = ns_storage.create(|dst| {
                        super::as_string::init(dst);
                    });
                    let mut type_value_storage =
                        std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
                    let type_value = type_value_storage.create(|dst| {
                        super::as_datatype::init(dst);
                    });
                    let mut module_prop: i8 = 0i8;
                    self::as_c_reader_read_string(this, name);
                    self::as_c_reader_read_string(this, ns);
                    self::as_c_reader_read_data_type(this, type_value);
                    self::as_c_reader_read_data(
                        this,
                        (&raw mut module_prop).cast::<u8>(),
                        (1i32 as u32),
                    );
                    let mut name_space: Ptr =
                        super::as_scriptengine::as_c_script_engine_add_name_space(
                            *this.add(AS_C_READER_ENGINE).cast::<Ptr>(),
                            super::as_string::address(ns),
                        );
                    // Find the real property
                    let mut glob_prop: Ptr = null_mut::<u8>();
                    if (module_prop != 0i8) {
                        glob_prop = super::symbols::first(
                            (*this.add(AS_C_READER_MODULE).cast::<Ptr>())
                                .add(AS_C_MODULE_SCRIPT_GLOBALS),
                            name_space,
                            name,
                        );
                    } else {
                        glob_prop = super::symbols::first(
                            (*this.add(AS_C_READER_ENGINE).cast::<Ptr>())
                                .add(AS_C_SCRIPT_ENGINE_REGISTERED_GLOBAL_PROPS),
                            name_space,
                            name,
                        );
                    }
                    let mut prop: Ptr = null_mut::<u8>();
                    if (!glob_prop.is_null()
                        && super::as_datatype::as_c_data_type_equal(
                            glob_prop.add(AS_C_GLOBAL_PROPERTY_TYPE),
                            type_value,
                        ))
                    {
                        prop = super::as_globalproperty::as_c_global_property_get_address_of_value(
                            glob_prop,
                        );
                    }
                    array::Array::<Ptr>::push_last(
                        this.add(AS_C_READER_USED_GLOBAL_PROPERTIES),
                        (&raw mut prop).cast::<u8>(),
                    );
                    if prop.is_null() {
                        self::as_c_reader_error(this, c_text(c"LoadByteCode failed. The bytecode is invalid. Number of bytes read from stream: %d"));
                    }
                }
                n = n.wrapping_add(1i32);
            }
        }
    }
}

// asCReader::ReadUsedObjectProps
#[unsafe(export_name = "_ZN9asCReader19ReadUsedObjectPropsEv")]
pub(crate) unsafe extern "C" fn as_c_reader_read_used_object_props(this: Ptr) {
    unsafe {
        let mut c: u32 = self::as_c_reader_read_encoded_u_int(this);
        super::array::Array::<super::array::Record<16>>::set_length(
            this.add(AS_C_READER_USED_OBJECT_PROPERTIES),
            c,
        );
        {
            let mut n: u32 = (0i32 as u32);
            'cycle_1: while (n < c) {
                {
                    let mut obj_type: Ptr = super::as_typeinfo::cast_to_object_type(
                        self::as_c_reader_read_type_info(this),
                    );
                    if obj_type.is_null() {
                        self::as_c_reader_error(this, c_text(c"LoadByteCode failed. The bytecode is invalid. Number of bytes read from stream: %d"));
                        break 'cycle_1;
                    }
                    let mut name_storage =
                        std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                    let name = name_storage.create(|dst| {
                        super::as_string::init(dst);
                    });
                    self::as_c_reader_read_string(this, name);
                    // Find the property
                    let mut found: bool = false;
                    {
                        let mut p: u32 = (0i32 as u32);
                        'cycle_2: while (p < array::get_length(
                            obj_type.add(AS_C_OBJECT_TYPE_PROPERTIES),
                        )) {
                            {
                                if (super::as_string::eq(
                                    (*(array::Array::<Ptr>::at(
                                        obj_type.add(AS_C_OBJECT_TYPE_PROPERTIES),
                                        p,
                                    ))
                                    .cast::<Ptr>())
                                    .add(AS_C_OBJECT_PROPERTY_NAME),
                                    name,
                                )) {
                                    *((super::array::raw_at::<16>(
                                        this.add(AS_C_READER_USED_OBJECT_PROPERTIES),
                                        n,
                                    ))
                                    .add(S_OBJ_PROP_OBJ_TYPE))
                                    .cast::<Ptr>() = obj_type;
                                    *((super::array::raw_at::<16>(
                                        this.add(AS_C_READER_USED_OBJECT_PROPERTIES),
                                        n,
                                    ))
                                    .add(S_OBJ_PROP_PROP))
                                    .cast::<Ptr>() = *(array::Array::<Ptr>::at(
                                        obj_type.add(AS_C_OBJECT_TYPE_PROPERTIES),
                                        p,
                                    ))
                                    .cast::<Ptr>();
                                    found = true;
                                    break 'cycle_2;
                                }
                            }
                            p = p.wrapping_add(1u32);
                        }
                    }
                    if (!found) {
                        self::as_c_reader_error(this, c_text(c"LoadByteCode failed. The bytecode is invalid. Number of bytes read from stream: %d"));
                        return;
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
    }
}

// asCReader::FindObjectPropOffset
#[unsafe(export_name = "_ZN9asCReader20FindObjectPropOffsetEt")]
pub(crate) unsafe extern "C" fn as_c_reader_find_object_prop_offset(
    this: Ptr,
    mut index: u16,
) -> i16 {
    unsafe {
        static ONCE_LAST_COMPOSITE_PROP: OnceValue<8> = OnceValue::new(None);
        let last_composite_prop = ONCE_LAST_COMPOSITE_PROP.get(|dst| {
            *dst.cast::<Ptr>() = null_mut::<u8>();
        });
        if (!(*last_composite_prop.cast::<Ptr>()).is_null()) {
            if ((index as i32) != 0i32) {
                self::as_c_reader_error(this, c_text(c"LoadByteCode failed. The bytecode is invalid. Number of bytes read from stream: %d"));
                return (0i32 as i16);
            }
            let mut offset: i16 = (*((*last_composite_prop.cast::<Ptr>())
                .add(AS_C_OBJECT_PROPERTY_BYTE_OFFSET))
            .cast::<i32>() as i16);
            *last_composite_prop.cast::<Ptr>() = null_mut::<u8>();
            return offset;
        }
        if ((index as u32) >= array::get_length(this.add(AS_C_READER_USED_OBJECT_PROPERTIES))) {
            self::as_c_reader_error(this, c_text(c"LoadByteCode failed. The bytecode is invalid. Number of bytes read from stream: %d"));
            return (0i32 as i16);
        }
        if ((*((*((super::array::raw_at::<16>(
            this.add(AS_C_READER_USED_OBJECT_PROPERTIES),
            (index as u32),
        ))
        .add(S_OBJ_PROP_PROP))
        .cast::<Ptr>())
        .add(AS_C_OBJECT_PROPERTY_COMPOSITE_OFFSET))
        .cast::<i32>()
            != 0i32)
            || *((*((super::array::raw_at::<16>(
                this.add(AS_C_READER_USED_OBJECT_PROPERTIES),
                (index as u32),
            ))
            .add(S_OBJ_PROP_PROP))
            .cast::<Ptr>())
            .add(AS_C_OBJECT_PROPERTY_IS_COMPOSITE_INDIRECT))
            .cast::<bool>())
        {
            *last_composite_prop.cast::<Ptr>() = *((super::array::raw_at::<16>(
                this.add(AS_C_READER_USED_OBJECT_PROPERTIES),
                (index as u32),
            ))
            .add(S_OBJ_PROP_PROP))
            .cast::<Ptr>();
            return (*((*last_composite_prop.cast::<Ptr>())
                .add(AS_C_OBJECT_PROPERTY_COMPOSITE_OFFSET))
            .cast::<i32>() as i16);
        }
        (*((*((super::array::raw_at::<16>(
            this.add(AS_C_READER_USED_OBJECT_PROPERTIES),
            (index as u32),
        ))
        .add(S_OBJ_PROP_PROP))
        .cast::<Ptr>())
        .add(AS_C_OBJECT_PROPERTY_BYTE_OFFSET))
        .cast::<i32>() as i16)
    }
}

// asCReader::FindFunction
#[unsafe(export_name = "_ZN9asCReader12FindFunctionEi")]
pub(crate) unsafe extern "C" fn as_c_reader_find_function(this: Ptr, mut idx: i32) -> Ptr {
    unsafe {
        if ((idx >= 0i32)
            && (idx < (array::get_length(this.add(AS_C_READER_USED_FUNCTIONS)) as i32)))
        {
            *(array::Array::<Ptr>::at(this.add(AS_C_READER_USED_FUNCTIONS), (idx as u32)))
                .cast::<Ptr>()
        } else {
            self::as_c_reader_error(this, c_text(c"LoadByteCode failed. The bytecode is invalid. Number of bytes read from stream: %d"));
            null_mut::<u8>()
        }
    }
}

// asCReader::TranslateFunction
#[unsafe(export_name = "_ZN9asCReader17TranslateFunctionEP17asCScriptFunction")]
pub(crate) unsafe extern "C" fn as_c_reader_translate_function(this: Ptr, mut func: Ptr) {
    unsafe {
        // Skip this if the function is part of an pre-existing shared object
        if (super::map::Map::<Ptr, bool>::find(
            this.add(AS_C_READER_DONT_TRANSLATE),
            null_mut::<u8>(),
            (&raw mut func).cast::<u8>(),
        )) {
            return;
        }

        // Pre-compute the size of each instruction in order to translate jump offsets
        let mut n: u32 = 0u32;
        let mut bc: Ptr = array::address_of(
            (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                .add(SCRIPT_FUNCTION_DATA_BYTE_CODE),
        );
        let mut bc_length: u32 = array::get_length(
            (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                .add(SCRIPT_FUNCTION_DATA_BYTE_CODE),
        );
        let mut bc_sizes_storage =
            std::pin::pin!(Storage::<32>::new(Some(array::Array::<u32>::destroy)));
        let bc_sizes = bc_sizes_storage.create(|dst| {
            array::Array::<u32>::reserve(dst, bc_length);
        });
        let mut instruction_nbr_to_pos_storage =
            std::pin::pin!(Storage::<32>::new(Some(array::Array::<u32>::destroy)));
        let instruction_nbr_to_pos = instruction_nbr_to_pos_storage.create(|dst| {
            array::Array::<u32>::reserve(dst, bc_length);
        });
        {
            n = (0i32 as u32);
            while (n < bc_length) {
                let mut c: i32 = (*(array_element::<4>(bc, n as isize)).cast::<u8>() as i32);
                let mut size: u32 = (forms::layout(c as usize).words as u32);
                if (size == (0i32 as u32)) {
                    self::as_c_reader_error(this, c_text(c"LoadByteCode failed. The bytecode is invalid. Number of bytes read from stream: %d"));
                    return;
                }
                array::Array::<u32>::push_last(bc_sizes, (&raw mut size).cast::<u8>());
                array::Array::<u32>::push_last(instruction_nbr_to_pos, (&raw mut n).cast::<u8>());
                n = n.wrapping_add(size);
            }
        }
        let mut bc_num: u32 = (0i32 as u32);
        {
            n = (0i32 as u32);
            while (n < bc_length) {
                {
                    let mut c_2: i32 = (*(array_element::<4>(bc, n as isize)).cast::<u8>() as i32);
                    if (((c_2 == (AS_BC_REFCPY as i32)) || (c_2 == (AS_BC_REF_CPY_V as i32)))
                        || (c_2 == (AS_BC_OBJTYPE as i32)))
                    {
                        // Translate the index to the true object type
                        let mut ot: Ptr =
                            array_element::<4>(bc, n.wrapping_add(1i32 as u32) as isize);
                        *ot.cast::<Ptr>() = super::as_typeinfo::cast_to_object_type(
                            self::as_c_reader_find_type(this, (*ot.cast::<u64>() as i32)),
                        );
                    } else {
                        if ((c_2 == (AS_BC_TYPEID as i32)) || (c_2 == (AS_BC_CAST as i32))) {
                            // Translate the index to the type id
                            let mut tid: Ptr =
                                array_element::<4>(bc, n.wrapping_add(1i32 as u32) as isize);
                            *tid.cast::<i32>() =
                                self::as_c_reader_find_type_id(this, *tid.cast::<i32>());
                        } else {
                            if ((c_2 == (AS_BC_ADD_SI as i32))
                                || (c_2 == (AS_BC_LOAD_THIS_R as i32)))
                            {
                                // Translate the index to the type id
                                let mut tid_2: Ptr =
                                    array_element::<4>(bc, n.wrapping_add(1i32 as u32) as isize);
                                *tid_2.cast::<i32>() =
                                    self::as_c_reader_find_type_id(this, *tid_2.cast::<i32>());
                                // Translate the prop index into the property offset
                                *((array_element::<4>(bc, n as isize))
                                    .wrapping_offset((1i32 as isize) * 2))
                                .cast::<i16>() = self::as_c_reader_find_object_prop_offset(
                                    this,
                                    (*((array_element::<4>(bc, n as isize))
                                        .wrapping_offset((1i32 as isize) * 2))
                                    .cast::<i16>() as u16),
                                );
                            } else {
                                if ((c_2 == (AS_BC_LOAD_R_OBJ_R as i32))
                                    || (c_2 == (AS_BC_LOAD_V_OBJ_R as i32)))
                                {
                                    // Translate the index to the type id
                                    let mut tid_3: Ptr = array_element::<4>(
                                        bc,
                                        n.wrapping_add(2i32 as u32) as isize,
                                    );
                                    *tid_3.cast::<i32>() =
                                        self::as_c_reader_find_type_id(this, *tid_3.cast::<i32>());
                                    let mut ot_2: Ptr =
                                        super::as_scriptengine::as_c_script_engine_get_object_type_from_type_id(
                                            *this.add(AS_C_READER_ENGINE).cast::<Ptr>(),
                                            *tid_3.cast::<i32>(),
                                        );
                                    if (!ot_2.is_null()
                                        && ((*ot_2.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>()
                                            & AS_OBJ_LIST_PATTERN)
                                            != 0u32))
                                    {
                                        // List patterns have a different way of adjusting the offsets
                                        let mut list_adj: Ptr = *(array::Array::<Ptr>::at(
                                            this.add(AS_C_READER_LIST_ADJUSTERS),
                                            (array::get_length(
                                                this.add(AS_C_READER_LIST_ADJUSTERS),
                                            ))
                                            .wrapping_sub(1i32 as u32),
                                        ))
                                        .cast::<Ptr>();
                                        *((array_element::<4>(bc, n as isize))
                                            .wrapping_offset((2i32 as isize) * 2))
                                        .cast::<i16>() = (self::s_list_adjuster_adjust_offset(
                                            list_adj,
                                            (*((array_element::<4>(bc, n as isize))
                                                .wrapping_offset((2i32 as isize) * 2))
                                            .cast::<i16>()
                                                as i32),
                                        )
                                            as i16);
                                    } else {
                                        // Translate the prop index into the property offset
                                        *((array_element::<4>(bc, n as isize))
                                            .wrapping_offset((2i32 as isize) * 2))
                                        .cast::<i16>() = self::as_c_reader_find_object_prop_offset(
                                            this,
                                            (*((array_element::<4>(bc, n as isize))
                                                .wrapping_offset((2i32 as isize) * 2))
                                            .cast::<i16>()
                                                as u16),
                                        );
                                    }
                                } else {
                                    if (c_2 == (AS_BC_COPY as i32)) {
                                        // Translate the index to the type id
                                        let mut tid_4: Ptr = array_element::<4>(
                                            bc,
                                            n.wrapping_add(1i32 as u32) as isize,
                                        );
                                        *tid_4.cast::<i32>() = self::as_c_reader_find_type_id(
                                            this,
                                            *tid_4.cast::<i32>(),
                                        );
                                        // COPY is used to copy POD types that don't have the opAssign method. It is
                                        // also used to copy references to scoped types during variable initializations.
                                        // Update the number of dwords to copy as it may be different on the target platform
                                        if ((*tid_4.cast::<i32>() & (AS_TYPEID_OBJHANDLE as i32))
                                            != 0i32)
                                        {
                                            *((array_element::<4>(bc, n as isize))
                                                .wrapping_offset((1i32 as isize) * 2))
                                            .cast::<i16>() = (2i32 as i16);
                                        } else {
                                            let mut dt_storage =
                                                std::pin::pin!(Storage::<24>::new(Some(
                                                    super::as_datatype::destroy
                                                )));
                                            let dt = dt_storage.create(|dst| {
                                                super::as_scriptengine::as_c_script_engine_get_data_type_from_type_id(
                                                    dst,
                                                    *this.add(AS_C_READER_ENGINE).cast::<Ptr>(),
                                                    *tid_4.cast::<i32>(),);
                                            });
                                            if (!super::as_datatype::as_c_data_type_is_valid(dt)) {
                                                self::as_c_reader_error(this, c_text(c"LoadByteCode failed. The bytecode is invalid. Number of bytes read from stream: %d"));
                                            } else {
                                                *((array_element::<4>(bc, n as isize))
                                                    .wrapping_offset((1i32 as isize) * 2))
                                                .cast::<i16>() =
                                                    (super::as_datatype::as_c_data_type_get_size_in_memory_d_words(
                                                        dt,
                                                    )
                                                        as i16);
                                            }
                                        }
                                    } else {
                                        if (c_2 == (AS_BC_RET as i32)) {
                                            // Determine the correct amount of DWORDs to pop
                                            let mut dw: u16 = (super::as_scriptfunction::as_c_script_function_get_space_needed_for_arguments(func) as u16);
                                            if super::as_scriptfunction::as_c_script_function_does_return_on_stack(func)
                                            {
                                                dw = ((dw as i32).wrapping_add(2i32) as u16);
                                            }
                                            if (!(*func
                                                .add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE)
                                                .cast::<Ptr>())
                                            .is_null())
                                            {
                                                dw = ((dw as i32).wrapping_add(2i32) as u16);
                                            }
                                            *((array_element::<4>(bc, n as isize))
                                                .wrapping_offset((1i32 as isize) * 2))
                                            .cast::<u16>() = dw;
                                        } else {
                                            if ((((c_2 == (AS_BC_CALL as i32))
                                                || (c_2 == (AS_BC_CALLINTF as i32)))
                                                || (c_2 == (AS_BC_CALLSYS as i32)))
                                                || (c_2 == (AS_BC_THISCALL1 as i32)))
                                            {
                                                // Translate the index to the func id
                                                let mut fid: Ptr = array_element::<4>(
                                                    bc,
                                                    n.wrapping_add(1i32 as u32) as isize,
                                                );
                                                let mut f: Ptr = self::as_c_reader_find_function(
                                                    this,
                                                    *fid.cast::<i32>(),
                                                );
                                                if (!f.is_null()) {
                                                    *fid.cast::<i32>() = *f
                                                        .add(AS_C_SCRIPT_FUNCTION_ID)
                                                        .cast::<i32>();
                                                } else {
                                                    self::as_c_reader_error(
                                                        this,
                                                        c_text(c"LoadByteCode failed. The bytecode is invalid. Number of bytes read from stream: %d"),
                                                    );
                                                    return;
                                                }
                                            } else {
                                                if (c_2 == (AS_BC_FUNC_PTR as i32)) {
                                                    // Translate the index to the func pointer
                                                    let mut fid_2: Ptr = array_element::<4>(
                                                        bc,
                                                        n.wrapping_add(1i32 as u32) as isize,
                                                    );
                                                    *fid_2.cast::<u64>() =
                                                        (self::as_c_reader_find_function(
                                                            this,
                                                            (*fid_2.cast::<u64>() as i32),
                                                        )
                                                            as u64);
                                                } else {
                                                    if (c_2 == (AS_BC_ALLOC as i32)) {
                                                        // Translate the index to the true object type
                                                        let mut arg: Ptr = array_element::<4>(
                                                            bc,
                                                            n.wrapping_add(1i32 as u32) as isize,
                                                        );
                                                        *arg.cast::<Ptr>() =
                                                            super::as_typeinfo::cast_to_object_type(
                                                                self::as_c_reader_find_type(
                                                                    this,
                                                                    (*arg.cast::<u64>() as i32),
                                                                ),
                                                            );
                                                        // The constructor function id must be translated, unless it is zero
                                                        let mut fid_3: Ptr = array_element::<4>(
                                                            bc,
                                                            (n.wrapping_add(1i32 as u32))
                                                                .wrapping_add(2i32 as u32)
                                                                as isize,
                                                        );
                                                        if (*fid_3.cast::<i32>() != 0i32) {
                                                            // Subtract 1 from the id, as it was incremented during the writing
                                                            let mut f_2: Ptr =
                                                                self::as_c_reader_find_function(
                                                                    this,
                                                                    (*fid_3.cast::<i32>())
                                                                        .wrapping_sub(1i32),
                                                                );
                                                            if (!f_2.is_null()) {
                                                                *fid_3.cast::<i32>() = *f_2
                                                                    .add(AS_C_SCRIPT_FUNCTION_ID)
                                                                    .cast::<i32>();
                                                            } else {
                                                                self::as_c_reader_error(
                                                                    this,
                                                                    c_text(c"LoadByteCode failed. The bytecode is invalid. Number of bytes read from stream: %d"),
                                                                );
                                                                return;
                                                            }
                                                        }
                                                    } else {
                                                        if (c_2 == (AS_BC_STR as i32)) {
                                                            self::as_c_reader_error(
                                                                this,
                                                                c_text(c"LoadByteCode failed. The bytecode is invalid. Number of bytes read from stream: %d"),
                                                            );
                                                            return;
                                                        } else {
                                                            if (c_2 == (AS_BC_CALLBND as i32)) {
                                                                // Translate the function id
                                                                let mut fid_4: Ptr =
                                                                    array_element::<4>(
                                                                        bc,
                                                                        n.wrapping_add(1i32 as u32)
                                                                            as isize,
                                                                    );
                                                                if (*fid_4.cast::<u32>()
                                                                    < array::get_length((*this.add(AS_C_READER_MODULE).cast::<Ptr>()).add(AS_C_MODULE_BIND_INFORMATIONS)))
                                                                {
                                                                    let mut bi: Ptr = *(array::Array::<Ptr>::at(
                                                                        (*this.add(AS_C_READER_MODULE).cast::<Ptr>()).add(AS_C_MODULE_BIND_INFORMATIONS),
                                                                        *fid_4.cast::<u32>(),
                                                                    ))
                                                                    .cast::<Ptr>();
                                                                    if (!bi.is_null()) {
                                                                        *fid_4.cast::<u32>() = (*((*bi.add(S_BIND_INFO_IMPORTED_FUNCTION_SIGNATURE).cast::<Ptr>())
                                                                            .add(AS_C_SCRIPT_FUNCTION_ID))
                                                                        .cast::<i32>()
                                                                            as u32);
                                                                    } else {
                                                                        self::as_c_reader_error(
                                                                            this,
                                                                            c_text(c"LoadByteCode failed. The bytecode is invalid. Number of bytes read from stream: %d"),
                                                                        );
                                                                        return;
                                                                    }
                                                                } else {
                                                                    self::as_c_reader_error(
                                                                        this,
                                                                        c_text(c"LoadByteCode failed. The bytecode is invalid. Number of bytes read from stream: %d"),
                                                                    );
                                                                    return;
                                                                }
                                                            } else {
                                                                if ((((((((c_2
                                                                    == (AS_BC_PGA as i32))
                                                                    || (c_2
                                                                        == (AS_BC_PSH_G_PTR
                                                                            as i32)))
                                                                    || (c_2
                                                                        == (AS_BC_LDG as i32)))
                                                                    || (c_2
                                                                        == (AS_BC_PSH_G4
                                                                            as i32)))
                                                                    || (c_2
                                                                        == (AS_BC_LD_G_RD_R4
                                                                            as i32)))
                                                                    || (c_2
                                                                        == (AS_BC_CPY_GTO_V4
                                                                            as i32)))
                                                                    || (c_2
                                                                        == (AS_BC_CPY_VTO_G4
                                                                            as i32)))
                                                                    || (c_2
                                                                        == (AS_BC_SET_G4 as i32)))
                                                                {
                                                                    // Translate the index to pointer
                                                                    let mut index: Ptr =
                                                                        array_element::<4>(
                                                                            bc,
                                                                            n.wrapping_add(
                                                                                (1i32 as u32),
                                                                            )
                                                                                as isize,
                                                                        );
                                                                    if ((*index.cast::<u64>()
                                                                        & (1i32 as u64))
                                                                        != 0u64)
                                                                    {
                                                                        if ((*index.cast::<u64>() as u32).wrapping_shr(1i32 as u32)
                                                                            < array::get_length(this.add(AS_C_READER_USED_GLOBAL_PROPERTIES)))
                                                                        {
                                                                            *index.cast::<Ptr>() = *(array::Array::<Ptr>::at(
                                                                                this.add(AS_C_READER_USED_GLOBAL_PROPERTIES),
                                                                                (*index.cast::<u64>() as u32).wrapping_shr(1i32 as u32),
                                                                            ))
                                                                            .cast::<Ptr>();
                                                                        } else {
                                                                            self::as_c_reader_error(
                                                                                this,
                                                                                c_text(c"LoadByteCode failed. The bytecode is invalid. Number of bytes read from stream: %d"),
                                                                            );
                                                                            return;
                                                                        }
                                                                    } else {
                                                                        if ((*index.cast::<u64>() as u32).wrapping_shr(1i32 as u32)
                                                                            < array::get_length(this.add(AS_C_READER_USED_STRING_CONSTANTS)))
                                                                        {
                                                                            *index.cast::<Ptr>() = *(array::Array::<Ptr>::at(
                                                                                this.add(AS_C_READER_USED_STRING_CONSTANTS),
                                                                                (*index.cast::<u64>() as u32).wrapping_shr(1i32 as u32),
                                                                            ))
                                                                            .cast::<Ptr>();
                                                                        } else {
                                                                            self::as_c_reader_error(
                                                                                this,
                                                                                c_text(c"LoadByteCode failed. The bytecode is invalid. Number of bytes read from stream: %d"),
                                                                            );
                                                                            return;
                                                                        }
                                                                    }
                                                                } else {
                                                                    if (((((((((c_2
                                                                        == (AS_BC_JMP
                                                                            as i32))
                                                                        || (c_2
                                                                            == (AS_BC_JZ
                                                                                as i32)))
                                                                        || (c_2
                                                                            == (AS_BC_JNZ
                                                                                as i32)))
                                                                        || (c_2
                                                                            == (AS_BC_J_LOW_Z
                                                                                as i32)))
                                                                        || (c_2
                                                                            == (AS_BC_J_LOW_NZ
                                                                                as i32)))
                                                                        || (c_2
                                                                            == (AS_BC_JS
                                                                                as i32)))
                                                                        || (c_2
                                                                            == (AS_BC_JNS
                                                                                as i32)))
                                                                        || (c_2
                                                                            == (AS_BC_JP as i32)))
                                                                        || (c_2
                                                                            == (AS_BC_JNP as i32)))
                                                                    {
                                                                        // Get the offset
                                                                        let mut offset: i32 =
                                                                            (*(array_element::<4>(
                                                                                bc,
                                                                                n.wrapping_add(
                                                                                    (1i32 as u32),
                                                                                )
                                                                                    as isize,
                                                                            ))
                                                                            .cast::<u32>()
                                                                                as i32);
                                                                        // Count the instruction sizes to the destination instruction
                                                                        let mut size_2: i32 = 0i32;
                                                                        if (offset >= 0i32) {
                                                                            {
                                                                                let mut num: u32 = bc_num.wrapping_add(1i32 as u32);
                                                                                while ({
                                                                                    let previous =
                                                                                        offset;
                                                                                    offset = offset.wrapping_sub(1i32);
                                                                                    previous
                                                                                } > 0i32)
                                                                                {
                                                                                    {
                                                                                        size_2 = ((size_2 as u32)
                                                                                            .wrapping_add(*array::Array::<u32>::at(bc_sizes, num).cast::<u32>())
                                                                                            as i32);
                                                                                    }
                                                                                    num = num.wrapping_add(1u32);
                                                                                }
                                                                            }
                                                                        } else {
                                                                            {
                                                                                let mut num_2: u32 =
                                                                                    bc_num;
                                                                                while ({
                                                                                    let previous =
                                                                                        offset;
                                                                                    offset = offset.wrapping_add(1i32);
                                                                                    previous
                                                                                } < 0i32)
                                                                                {
                                                                                    {
                                                                                        size_2 = ((size_2 as u32)
                                                                                            .wrapping_sub(*array::Array::<u32>::at(bc_sizes, num_2).cast::<u32>())
                                                                                            as i32);
                                                                                    }
                                                                                    num_2 = num_2.wrapping_sub(1u32);
                                                                                }
                                                                            }
                                                                        }
                                                                        // The size is dword offset
                                                                        *(array_element::<4>(
                                                                            bc,
                                                                            n.wrapping_add(
                                                                                (1i32 as u32),
                                                                            )
                                                                                as isize,
                                                                        ))
                                                                        .cast::<u32>() =
                                                                            (size_2 as u32);
                                                                    } else {
                                                                        if (c_2
                                                                            == (AS_BC_ALLOC_MEM
                                                                                as i32))
                                                                        {
                                                                            // The adjuster also needs to know the list type so it can know the type of the elements
                                                                            let mut ot_3: Ptr =
                                                                                super::as_typeinfo::cast_to_object_type(super::as_scriptfunction::as_c_script_function_get_type_info_of_local_var(
                                                                                    func,
                                                                                    *((array_element::<4>(bc, n as isize)).wrapping_offset((1i32 as isize) * 2)).cast::<i16>(),
                                                                                ));
                                                                            {
                                                                                let mut tmp = std::pin::pin!(Storage::<8>::new(None));
                                                                                array::Array::<Ptr>::push_last(
                                                                                    this.add(AS_C_READER_LIST_ADJUSTERS),
                                                                                    tmp.put({
                                                                                        let placement = as_memory::allocate(
                                                                                            96u64
                                                                                        );
                                                                                        self::initialize_s_list_adjuster_s_list_adjuster(placement, this, array_element::<4>(bc, n as isize), ot_3);
                                                                                        placement
                                                                                    }),
                                                                                );
                                                                            }
                                                                        } else {
                                                                            if (c_2
                                                                                == (AS_BC_FREE
                                                                                    as i32))
                                                                            {
                                                                                // Translate the index to the true object type
                                                                                let mut pot: Ptr = array_element::<4>(bc, n.wrapping_add(1i32 as u32) as isize);
                                                                                *pot.cast::<Ptr>() =
                                                                                    super::as_typeinfo::cast_to_object_type(self::as_c_reader_find_type(this, (*pot.cast::<u64>() as i32)));
                                                                                let mut ot_4: Ptr = *pot.cast::<Ptr>();
                                                                                if (!ot_4.is_null()
                                                                                    && ((*ot_4.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_LIST_PATTERN) != 0u32))
                                                                                {
                                                                                    if (array::get_length(this.add(AS_C_READER_LIST_ADJUSTERS)) == (0i32 as u32)) {
                                                                                        self::as_c_reader_error(this, c_text(c"LoadByteCode failed. The bytecode is invalid. Number of bytes read from stream: %d"));
                                                                                        return;
                                                                                    }
                                                                                    // Finalize the adjustment of the list buffer that was initiated with asBC_AllocMem
                                                                                    let mut list: Ptr = array::Array::<Ptr>::pop_last(this.add(AS_C_READER_LIST_ADJUSTERS));
                                                                                    self::s_list_adjuster_adjust_alloc_mem(list);
                                                                                    {
                                                                                        let mut tmp_2: Ptr = list;
                                                                                        super::array::Array::<super::array::Record<16>>::destroy(list);
                                                                                        as_memory::release(
                                                                                            tmp_2
                                                                                        );
                                                                                    }
                                                                                }
                                                                            } else {
                                                                                if (c_2 == (AS_BC_SET_LIST_SIZE as i32)) {
                                                                                    // Adjust the offset in the list where the size is informed
                                                                                    let mut list_adj_2: Ptr = *(array::Array::<Ptr>::at(
                                                                                        this.add(AS_C_READER_LIST_ADJUSTERS),
                                                                                        (array::get_length(this.add(AS_C_READER_LIST_ADJUSTERS))).wrapping_sub(1i32 as u32),
                                                                                    ))
                                                                                    .cast::<Ptr>();
                                                                                    *(array_element::<4>(bc, n.wrapping_add(1i32 as u32) as isize)).cast::<u32>() =
                                                                                        (self::s_list_adjuster_adjust_offset(
                                                                                            list_adj_2,
                                                                                            (*(array_element::<4>(bc, n.wrapping_add(1i32 as u32) as isize)).cast::<u32>()
                                                                                                as i32),
                                                                                        )
                                                                                            as u32);
                                                                                    // Inform the list adjuster how many values will be repeated
                                                                                    self::s_list_adjuster_set_repeat_count(
                                                                                        list_adj_2,
                                                                                        *(array_element::<4>(bc, n.wrapping_add(2i32 as u32) as isize)).cast::<u32>(),
                                                                                    );
                                                                                } else {
                                                                                    if (c_2 == (AS_BC_PSH_LIST_ELMNT as i32)) {
                                                                                        // Adjust the offset in the list where the size is informed
                                                                                        let mut list_adj_3: Ptr = *(array::Array::<Ptr>::at(
                                                                                            this.add(AS_C_READER_LIST_ADJUSTERS),
                                                                                            (array::get_length(this.add(AS_C_READER_LIST_ADJUSTERS)))
                                                                                                .wrapping_sub(1i32 as u32),
                                                                                        ))
                                                                                        .cast::<Ptr>();
                                                                                        *(array_element::<4>(bc, n.wrapping_add(1i32 as u32) as isize)).cast::<u32>() =
                                                                                            (self::s_list_adjuster_adjust_offset(
                                                                                                list_adj_3,
                                                                                                (*(array_element::<4>(bc, n.wrapping_add(1i32 as u32) as isize)).cast::<u32>()
                                                                                                    as i32),
                                                                                            )
                                                                                                as u32);
                                                                                    } else {
                                                                                        if (c_2 == (AS_BC_SET_LIST_TYPE as i32)) {
                                                                                            // Adjust the offset in the list where the typeid is informed
                                                                                            let mut list_adj_4: Ptr = *(array::Array::<Ptr>::at(
                                                                                                this.add(AS_C_READER_LIST_ADJUSTERS),
                                                                                                (array::get_length(this.add(AS_C_READER_LIST_ADJUSTERS)))
                                                                                                    .wrapping_sub(1i32 as u32),
                                                                                            ))
                                                                                            .cast::<Ptr>();
                                                                                            *(array_element::<4>(bc, n.wrapping_add(1i32 as u32) as isize)).cast::<u32>() =
                                                                                                (self::s_list_adjuster_adjust_offset(
                                                                                                    list_adj_4,
                                                                                                    (*(array_element::<4>(bc, n.wrapping_add(1i32 as u32) as isize))
                                                                                                        .cast::<u32>()
                                                                                                        as i32),
                                                                                                )
                                                                                                    as u32);
                                                                                            // Translate the type id
                                                                                            *(array_element::<4>(bc, n.wrapping_add(2i32 as u32) as isize)).cast::<u32>() =
                                                                                                (self::as_c_reader_find_type_id(
                                                                                                    this,
                                                                                                    (*(array_element::<4>(bc, n.wrapping_add(2i32 as u32) as isize))
                                                                                                        .cast::<u32>()
                                                                                                        as i32),
                                                                                                )
                                                                                                    as u32);
                                                                                            // Inform the list adjuster the type id of the next element
                                                                                            self::s_list_adjuster_set_next_type(
                                                                                                list_adj_4,
                                                                                                (*(array_element::<4>(bc, n.wrapping_add(2i32 as u32) as isize)).cast::<u32>()
                                                                                                    as i32),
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
                                    }
                                }
                            }
                        }
                    }
                    n = n.wrapping_add(forms::layout(c_2 as usize).words as u32);
                }
                bc_num = bc_num.wrapping_add(1u32);
            }
        }
        // Calculate the stack adjustments
        self::as_c_reader_calculate_adjustment_by_pos(this, func);
        // Adjust all variable positions in the bytecode
        bc = array::address_of(
            (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                .add(SCRIPT_FUNCTION_DATA_BYTE_CODE),
        );
        {
            n = (0i32 as u32);
            while (n < bc_length) {
                let mut c_3: i32 = (*(array_element::<4>(bc, n as isize)).cast::<u8>() as i32);
                'choice_6: {
                    match (forms::layout(c_3 as usize).form as i32) {
                        key if key == (AS_BCTYPE_W_W_ARG as i32)
                            || key == (AS_BCTYPE_R_W_DW_ARG as i32)
                            || key == (AS_BCTYPE_W_W_QW_ARG as i32)
                            || key == (AS_BCTYPE_R_W_ARG as i32)
                            || key == (AS_BCTYPE_W_W_DW_ARG as i32)
                            || key == (AS_BCTYPE_W_W_W_ARG as i32)
                            || key == (AS_BCTYPE_R_W_QW_ARG as i32)
                            || key == (AS_BCTYPE_R_W_W_DW_ARG as i32)
                            || key == (AS_BCTYPE_R_W_DW_DW_ARG as i32) =>
                        {
                            *((array_element::<4>(bc, n as isize))
                                .wrapping_offset((1i32 as isize) * 2))
                            .cast::<i16>() = (self::as_c_reader_adjust_stack_position(
                                this,
                                (*((array_element::<4>(bc, n as isize))
                                    .wrapping_offset((1i32 as isize) * 2))
                                .cast::<i16>() as i32),
                            ) as i16);
                        }
                        key if key == (AS_BCTYPE_W_W_R_W_ARG as i32)
                            || key == (AS_BCTYPE_W_W_R_W_DW_ARG as i32)
                            || key == (AS_BCTYPE_R_W_R_W_ARG as i32) =>
                        {
                            *((array_element::<4>(bc, n as isize))
                                .wrapping_offset((1i32 as isize) * 2))
                            .cast::<i16>() = (self::as_c_reader_adjust_stack_position(
                                this,
                                (*((array_element::<4>(bc, n as isize))
                                    .wrapping_offset((1i32 as isize) * 2))
                                .cast::<i16>() as i32),
                            ) as i16);
                            *((array_element::<4>(bc, n as isize))
                                .wrapping_offset((2i32 as isize) * 2))
                            .cast::<i16>() = (self::as_c_reader_adjust_stack_position(
                                this,
                                (*((array_element::<4>(bc, n as isize))
                                    .wrapping_offset((2i32 as isize) * 2))
                                .cast::<i16>() as i32),
                            ) as i16);
                        }
                        key if key == (AS_BCTYPE_W_W_R_W_R_W_ARG as i32) => {
                            *((array_element::<4>(bc, n as isize))
                                .wrapping_offset((1i32 as isize) * 2))
                            .cast::<i16>() = (self::as_c_reader_adjust_stack_position(
                                this,
                                (*((array_element::<4>(bc, n as isize))
                                    .wrapping_offset((1i32 as isize) * 2))
                                .cast::<i16>() as i32),
                            ) as i16);
                            *((array_element::<4>(bc, n as isize))
                                .wrapping_offset((2i32 as isize) * 2))
                            .cast::<i16>() = (self::as_c_reader_adjust_stack_position(
                                this,
                                (*((array_element::<4>(bc, n as isize))
                                    .wrapping_offset((2i32 as isize) * 2))
                                .cast::<i16>() as i32),
                            ) as i16);
                            *((array_element::<4>(bc, n as isize))
                                .wrapping_offset((3i32 as isize) * 2))
                            .cast::<i16>() = (self::as_c_reader_adjust_stack_position(
                                this,
                                (*((array_element::<4>(bc, n as isize))
                                    .wrapping_offset((3i32 as isize) * 2))
                                .cast::<i16>() as i32),
                            ) as i16);
                        }
                        _ => {}
                    }
                }
                n = n.wrapping_add(forms::layout(c_3 as usize).words as u32);
            }
        }
        // Adjust the space needed for local variables
        *((*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
            .add(SCRIPT_FUNCTION_DATA_VARIABLE_SPACE))
        .cast::<u32>() = (self::as_c_reader_adjust_stack_position(
            this,
            (*((*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                .add(SCRIPT_FUNCTION_DATA_VARIABLE_SPACE))
            .cast::<u32>() as i32),
        ) as u32);
        // Adjust the variable information. This will be used during the adjustment below
        {
            n = (0i32 as u32);
            while (n < array::get_length(
                (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                    .add(SCRIPT_FUNCTION_DATA_VARIABLES),
            )) {
                {
                    *((*(array::Array::<Ptr>::at(
                        (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                            .add(SCRIPT_FUNCTION_DATA_VARIABLES),
                        n,
                    ))
                    .cast::<Ptr>())
                    .add(AS_S_SCRIPT_VARIABLE_DECLARED_AT_PROGRAM_POS))
                    .cast::<u32>() = *(array::Array::<u32>::at(
                        instruction_nbr_to_pos,
                        *((*(array::Array::<Ptr>::at(
                            (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                                .add(SCRIPT_FUNCTION_DATA_VARIABLES),
                            n,
                        ))
                        .cast::<Ptr>())
                        .add(AS_S_SCRIPT_VARIABLE_DECLARED_AT_PROGRAM_POS))
                        .cast::<u32>(),
                    ))
                    .cast::<u32>();
                    *((*(array::Array::<Ptr>::at(
                        (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                            .add(SCRIPT_FUNCTION_DATA_VARIABLES),
                        n,
                    ))
                    .cast::<Ptr>())
                    .add(AS_S_SCRIPT_VARIABLE_STACK_OFFSET))
                    .cast::<i32>() = self::as_c_reader_adjust_stack_position(
                        this,
                        *((*(array::Array::<Ptr>::at(
                            (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                                .add(SCRIPT_FUNCTION_DATA_VARIABLES),
                            n,
                        ))
                        .cast::<Ptr>())
                        .add(AS_S_SCRIPT_VARIABLE_STACK_OFFSET))
                        .cast::<i32>(),
                    );
                }
                n = n.wrapping_add(1u32);
            }
        }
        // objVariablePos
        {
            n = (0i32 as u32);
            while (n < array::get_length(
                (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                    .add(SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_POS),
            )) {
                {
                    *(array::Array::<i32>::at(
                        (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                            .add(SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_POS),
                        n,
                    ))
                    .cast::<i32>() = self::as_c_reader_adjust_stack_position(
                        this,
                        *(array::Array::<i32>::at(
                            (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                                .add(SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_POS),
                            n,
                        ))
                        .cast::<i32>(),
                    );
                }
                n = n.wrapping_add(1u32);
            }
        }
        // Adjust the get offsets. This must be done in the second iteration because
        // it relies on the function ids and variable position already being correct in the
        // bytecodes that come after the GET instructions.
        // TODO: optimize: Instead of doing a full extra loop. We can push the GET instructions
        // on a stack, and then when a call instruction is found update all of them.
        // This will also make the AdjustGetOffset() function quicker as it can
        // receive the called function directly instead of having to search for it.
        bc = array::address_of(
            (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                .add(SCRIPT_FUNCTION_DATA_BYTE_CODE),
        );
        {
            n = (0i32 as u32);
            while (n < bc_length) {
                let mut c_4: i32 = (*(array_element::<4>(bc, n as isize)).cast::<u8>() as i32);
                if ((((c_4 == (AS_BC_GETREF as i32)) || (c_4 == (AS_BC_GETOBJ as i32)))
                    || (c_4 == (AS_BC_GETOBJREF as i32)))
                    || (c_4 == (AS_BC_CHK_NULL_S as i32)))
                {
                    *((array_element::<4>(bc, n as isize)).wrapping_offset((1i32 as isize) * 2))
                        .cast::<u16>() = (self::as_c_reader_adjust_get_offset(
                        this,
                        (*((array_element::<4>(bc, n as isize))
                            .wrapping_offset((1i32 as isize) * 2))
                        .cast::<u16>() as i32),
                        func,
                        n,
                    ) as u16);
                }
                n = n.wrapping_add(forms::layout(c_4 as usize).words as u32);
            }
        }
        {
            n = (0i32 as u32);
            while (n < array::get_length(
                (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                    .add(SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_INFO),
            )) {
                {
                    // The program position must be adjusted as it is stored in number of instructions
                    *((super::array::raw_at::<12>(
                        (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                            .add(SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_INFO),
                        n,
                    ))
                    .add(AS_S_OBJECT_VARIABLE_INFO_PROGRAM_POS))
                    .cast::<u32>() = *(array::Array::<u32>::at(
                        instruction_nbr_to_pos,
                        *((super::array::raw_at::<12>(
                            (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                                .add(SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_INFO),
                            n,
                        ))
                        .add(AS_S_OBJECT_VARIABLE_INFO_PROGRAM_POS))
                        .cast::<u32>(),
                    ))
                    .cast::<u32>();
                    *((super::array::raw_at::<12>(
                        (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                            .add(SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_INFO),
                        n,
                    ))
                    .add(AS_S_OBJECT_VARIABLE_INFO_VARIABLE_OFFSET))
                    .cast::<i32>() = self::as_c_reader_adjust_stack_position(
                        this,
                        *((super::array::raw_at::<12>(
                            (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                                .add(SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_INFO),
                            n,
                        ))
                        .add(AS_S_OBJECT_VARIABLE_INFO_VARIABLE_OFFSET))
                        .cast::<i32>(),
                    );
                }
                n = n.wrapping_add(1u32);
            }
        }
        // The program position (every even number) needs to be adjusted
        // for the line numbers to be in number of dwords instead of number of instructions
        {
            n = (0i32 as u32);
            while (n < array::get_length(
                (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                    .add(SCRIPT_FUNCTION_DATA_LINE_NUMBERS),
            )) {
                {
                    *(array::Array::<i32>::at(
                        (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                            .add(SCRIPT_FUNCTION_DATA_LINE_NUMBERS),
                        n,
                    ))
                    .cast::<i32>() = (*(array::Array::<u32>::at(
                        instruction_nbr_to_pos,
                        (*(array::Array::<i32>::at(
                            (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                                .add(SCRIPT_FUNCTION_DATA_LINE_NUMBERS),
                            n,
                        ))
                        .cast::<i32>() as u32),
                    ))
                    .cast::<u32>() as i32);
                }
                n = n.wrapping_add(2i32 as u32);
            }
        }
        {
            n = (0i32 as u32);
            while (n < array::get_length(
                (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                    .add(SCRIPT_FUNCTION_DATA_SECTION_IDXS),
            )) {
                {
                    *(array::Array::<i32>::at(
                        (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                            .add(SCRIPT_FUNCTION_DATA_SECTION_IDXS),
                        n,
                    ))
                    .cast::<i32>() = (*(array::Array::<u32>::at(
                        instruction_nbr_to_pos,
                        (*(array::Array::<i32>::at(
                            (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                                .add(SCRIPT_FUNCTION_DATA_SECTION_IDXS),
                            n,
                        ))
                        .cast::<i32>() as u32),
                    ))
                    .cast::<u32>() as i32);
                }
                n = n.wrapping_add(2i32 as u32);
            }
        }
        self::as_c_reader_calculate_stack_needed(this, func);
    }
}

// asCReader::SListAdjuster::SListAdjuster
#[unsafe(export_name = "_ZN9asCReader13SListAdjusterC1EPS_PjP13asCObjectType")]
pub(crate) unsafe extern "C" fn initialize_s_list_adjuster_s_list_adjuster(
    this: Ptr,
    mut rd: Ptr,
    mut bc: Ptr,
    mut list_type: Ptr,
) {
    unsafe {
        array::init(this.add(S_LIST_ADJUSTER_STACK));
        *this.add(S_LIST_ADJUSTER_READER).cast::<Ptr>() = rd;
        *this.add(S_LIST_ADJUSTER_ALLOC_MEM_BC).cast::<Ptr>() = bc;
        *this.add(S_LIST_ADJUSTER_MAX_OFFSET).cast::<u32>() = (0i32 as u32);
        *this.add(S_LIST_ADJUSTER_PATTERN_TYPE).cast::<Ptr>() = list_type;
        *this.add(S_LIST_ADJUSTER_REPEAT_COUNT).cast::<u32>() = (0i32 as u32);
        *this.add(S_LIST_ADJUSTER_LAST_OFFSET).cast::<i32>() = 1i32.wrapping_neg();
        *this.add(S_LIST_ADJUSTER_NEXT_OFFSET).cast::<i32>() = 0i32;
        *this.add(S_LIST_ADJUSTER_NEXT_TYPE_ID).cast::<i32>() = 1i32.wrapping_neg();

        // Find the first expected value in the list
        let mut node: Ptr = *((*(array::Array::<Ptr>::at(
            (*((*this.add(S_LIST_ADJUSTER_PATTERN_TYPE).cast::<Ptr>()).add(AS_C_TYPE_INFO_ENGINE))
                .cast::<Ptr>())
            .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
            (*((super::as_datatype::as_c_data_type_get_behaviour(
                array::Array::<array::DataType>::at(
                    (*this.add(S_LIST_ADJUSTER_PATTERN_TYPE).cast::<Ptr>())
                        .add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES),
                    (0i32 as u32),
                ),
            ))
            .add(AS_S_TYPE_BEHAVIOUR_LIST_FACTORY))
            .cast::<i32>() as u32),
        ))
        .cast::<Ptr>())
        .add(AS_C_SCRIPT_FUNCTION_LIST_PATTERN))
        .cast::<Ptr>();

        *this.add(S_LIST_ADJUSTER_PATTERN_NODE).cast::<Ptr>() =
            *node.add(AS_S_LIST_PATTERN_NODE_NEXT).cast::<Ptr>();
    }
}
#[unsafe(export_name = "_ZN9asCReader13SListAdjusterC2EPS_PjP13asCObjectType")]
unsafe extern "C" fn base_initialize_s_list_adjuster_s_list_adjuster(
    this: Ptr,
    mut rd: Ptr,
    mut bc: Ptr,
    mut list_type: Ptr,
) {
    unsafe { initialize_s_list_adjuster_s_list_adjuster(this, rd, bc, list_type) }
}

// asCReader::SListAdjuster::AdjustOffset
#[unsafe(export_name = "_ZN9asCReader13SListAdjuster12AdjustOffsetEi")]
pub(crate) unsafe extern "C" fn s_list_adjuster_adjust_offset(this: Ptr, mut offset: i32) -> i32 {
    unsafe {
        if (offset < *this.add(S_LIST_ADJUSTER_LAST_OFFSET).cast::<i32>()) {
            self::as_c_reader_error(
                *this.add(S_LIST_ADJUSTER_READER).cast::<Ptr>(),
                c_text(c"LoadByteCode failed. The bytecode is invalid. Number of bytes read from stream: %d"),
            );
            return 0i32;
        }
        // If it is the same offset being accessed again, just return the same adjusted value
        if (*this.add(S_LIST_ADJUSTER_LAST_OFFSET).cast::<i32>() == offset) {
            return (*this.add(S_LIST_ADJUSTER_LAST_ADJUSTED_OFFSET).cast::<u32>() as i32);
        }
        *this.add(S_LIST_ADJUSTER_LAST_OFFSET).cast::<i32>() = offset;
        *this.add(S_LIST_ADJUSTER_LAST_ADJUSTED_OFFSET).cast::<u32>() =
            *this.add(S_LIST_ADJUSTER_MAX_OFFSET).cast::<u32>();
        // What is being expected at this position?
        if (((*((*this.add(S_LIST_ADJUSTER_PATTERN_NODE).cast::<Ptr>())
            .add(AS_S_LIST_PATTERN_NODE_TYPE))
        .cast::<u32>() as i32)
            == (AS_LPT_REPEAT as i32))
            || ((*((*this.add(S_LIST_ADJUSTER_PATTERN_NODE).cast::<Ptr>())
                .add(AS_S_LIST_PATTERN_NODE_TYPE))
            .cast::<u32>() as i32)
                == (AS_LPT_REPEAT_SAME as i32)))
        {
            // Align the offset to 4 bytes boundary
            if ((*this.add(S_LIST_ADJUSTER_MAX_OFFSET).cast::<u32>() & (3i32 as u32)) != 0u32) {
                {
                    let place = this.add(S_LIST_ADJUSTER_MAX_OFFSET);
                    *place.cast::<u32>() =
                        (*place.cast::<u32>()).wrapping_add((4i32 as u32).wrapping_sub(
                            (*this.add(S_LIST_ADJUSTER_MAX_OFFSET).cast::<u32>() & (3i32 as u32)),
                        ));
                };
                *this.add(S_LIST_ADJUSTER_LAST_ADJUSTED_OFFSET).cast::<u32>() =
                    *this.add(S_LIST_ADJUSTER_MAX_OFFSET).cast::<u32>();
            }
            // Don't move the patternNode yet because the caller must make a call to SetRepeatCount too
            {
                let place = this.add(S_LIST_ADJUSTER_MAX_OFFSET);
                *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(4i32 as u32);
            };
            *this.add(S_LIST_ADJUSTER_NEXT_OFFSET).cast::<i32>() = offset.wrapping_add(1i32);
            (*this.add(S_LIST_ADJUSTER_LAST_ADJUSTED_OFFSET).cast::<u32>() as i32)
        } else {
            if ((*((*this.add(S_LIST_ADJUSTER_PATTERN_NODE).cast::<Ptr>())
                .add(AS_S_LIST_PATTERN_NODE_TYPE))
            .cast::<u32>() as i32)
                == (AS_LPT_TYPE as i32))
            {
                let mut dt: Ptr = (*this.add(S_LIST_ADJUSTER_PATTERN_NODE).cast::<Ptr>())
                    .add(AS_S_LIST_PATTERN_DATA_TYPE_NODE_DATA_TYPE);
                if ((super::as_datatype::token(dt) as i32) == (TT_QUESTION as i32)) {
                    if (*this.add(S_LIST_ADJUSTER_NEXT_TYPE_ID).cast::<i32>()
                        != 1i32.wrapping_neg())
                    {
                        if (*this.add(S_LIST_ADJUSTER_REPEAT_COUNT).cast::<u32>() > (0i32 as u32)) {
                            {
                                let place = this.add(S_LIST_ADJUSTER_REPEAT_COUNT);
                                *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_sub(1u32);
                            };
                        }
                        let mut nextdt_storage =
                            std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
                        let nextdt = nextdt_storage.create(|dst| {
                            super::as_scriptengine::as_c_script_engine_get_data_type_from_type_id(
                                dst,
                                *((*this.add(S_LIST_ADJUSTER_PATTERN_TYPE).cast::<Ptr>())
                                    .add(AS_C_TYPE_INFO_ENGINE))
                                .cast::<Ptr>(),
                                *this.add(S_LIST_ADJUSTER_NEXT_TYPE_ID).cast::<i32>(),
                            );
                        });
                        let mut size: u32 = 0u32;
                        if (super::as_datatype::object_handle(nextdt)
                            || (!super::as_datatype::info(nextdt).is_null()
                                && ((*super::as_datatype::info(nextdt)
                                    .add(AS_C_TYPE_INFO_FLAGS)
                                    .cast::<u32>()
                                    & AS_OBJ_REF)
                                    != 0u32)))
                        {
                            size = (2i32.wrapping_mul(4i32) as u32);
                        } else {
                            size = (super::as_datatype::as_c_data_type_get_size_in_memory_bytes(
                                nextdt,
                            ) as u32);
                        }
                        // Align the offset to 4 bytes boundary
                        if ((size >= (4i32 as u32))
                            && ((*this.add(S_LIST_ADJUSTER_MAX_OFFSET).cast::<u32>()
                                & (3i32 as u32))
                                != 0u32))
                        {
                            {
                                let place = this.add(S_LIST_ADJUSTER_MAX_OFFSET);
                                *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(
                                    (4i32 as u32).wrapping_sub(
                                        (*this.add(S_LIST_ADJUSTER_MAX_OFFSET).cast::<u32>()
                                            & (3i32 as u32)),
                                    ),
                                );
                            };
                            *this.add(S_LIST_ADJUSTER_LAST_ADJUSTED_OFFSET).cast::<u32>() =
                                *this.add(S_LIST_ADJUSTER_MAX_OFFSET).cast::<u32>();
                        }
                        // Only move the patternNode if we're not expecting any more repeated entries
                        if (*this.add(S_LIST_ADJUSTER_REPEAT_COUNT).cast::<u32>() == (0i32 as u32))
                        {
                            *this.add(S_LIST_ADJUSTER_PATTERN_NODE).cast::<Ptr>() =
                                *((*this.add(S_LIST_ADJUSTER_PATTERN_NODE).cast::<Ptr>())
                                    .add(AS_S_LIST_PATTERN_NODE_NEXT))
                                .cast::<Ptr>();
                        }
                        *this.add(S_LIST_ADJUSTER_NEXT_TYPE_ID).cast::<i32>() = 1i32.wrapping_neg();
                        {
                            let place = this.add(S_LIST_ADJUSTER_MAX_OFFSET);
                            *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(size);
                        };
                        *this.add(S_LIST_ADJUSTER_NEXT_OFFSET).cast::<i32>() =
                            offset.wrapping_add(1i32);
                        (*this.add(S_LIST_ADJUSTER_LAST_ADJUSTED_OFFSET).cast::<u32>() as i32)
                    } else {
                        // Align the offset to 4 bytes boundary
                        if ((*this.add(S_LIST_ADJUSTER_MAX_OFFSET).cast::<u32>() & (3i32 as u32))
                            != 0u32)
                        {
                            {
                                let place = this.add(S_LIST_ADJUSTER_MAX_OFFSET);
                                *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(
                                    (4i32 as u32).wrapping_sub(
                                        (*this.add(S_LIST_ADJUSTER_MAX_OFFSET).cast::<u32>()
                                            & (3i32 as u32)),
                                    ),
                                );
                            };
                            *this.add(S_LIST_ADJUSTER_LAST_ADJUSTED_OFFSET).cast::<u32>() =
                                *this.add(S_LIST_ADJUSTER_MAX_OFFSET).cast::<u32>();
                        }
                        // The first adjustment is for the typeId
                        {
                            let place = this.add(S_LIST_ADJUSTER_MAX_OFFSET);
                            *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(4i32 as u32);
                        };
                        *this.add(S_LIST_ADJUSTER_NEXT_OFFSET).cast::<i32>() =
                            offset.wrapping_add(1i32);
                        (*this.add(S_LIST_ADJUSTER_LAST_ADJUSTED_OFFSET).cast::<u32>() as i32)
                    }
                } else {
                    // Determine the size of the element
                    let mut size_2: u32 = 0u32;
                    if (super::as_datatype::object_handle(dt)
                        || (!super::as_datatype::info(dt).is_null()
                            && ((*super::as_datatype::info(dt)
                                .add(AS_C_TYPE_INFO_FLAGS)
                                .cast::<u32>()
                                & AS_OBJ_REF)
                                != 0u32)))
                    {
                        size_2 = (2i32.wrapping_mul(4i32) as u32);
                    } else {
                        size_2 = (super::as_datatype::as_c_data_type_get_size_in_memory_bytes(dt)
                            as u32);
                    }
                    // If values are skipped, the offset needs to be incremented
                    while (*this.add(S_LIST_ADJUSTER_NEXT_OFFSET).cast::<i32>() <= offset) {
                        if (*this.add(S_LIST_ADJUSTER_REPEAT_COUNT).cast::<u32>() > (0i32 as u32)) {
                            {
                                let place = this.add(S_LIST_ADJUSTER_REPEAT_COUNT);
                                *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_sub(1u32);
                            };
                        }
                        // Align the offset to 4 bytes boundary
                        if ((size_2 >= (4i32 as u32))
                            && ((*this.add(S_LIST_ADJUSTER_MAX_OFFSET).cast::<u32>()
                                & (3i32 as u32))
                                != 0u32))
                        {
                            {
                                let place = this.add(S_LIST_ADJUSTER_MAX_OFFSET);
                                *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(
                                    (4i32 as u32).wrapping_sub(
                                        (*this.add(S_LIST_ADJUSTER_MAX_OFFSET).cast::<u32>()
                                            & (3i32 as u32)),
                                    ),
                                );
                            };
                        }
                        *this.add(S_LIST_ADJUSTER_LAST_ADJUSTED_OFFSET).cast::<u32>() =
                            *this.add(S_LIST_ADJUSTER_MAX_OFFSET).cast::<u32>();
                        {
                            let place = this.add(S_LIST_ADJUSTER_NEXT_OFFSET);
                            *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
                        };
                        {
                            let place = this.add(S_LIST_ADJUSTER_MAX_OFFSET);
                            *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(size_2);
                        };
                    }
                    // Only move the patternNode if we're not expecting any more repeated entries
                    if (*this.add(S_LIST_ADJUSTER_REPEAT_COUNT).cast::<u32>() == (0i32 as u32)) {
                        *this.add(S_LIST_ADJUSTER_PATTERN_NODE).cast::<Ptr>() =
                            *((*this.add(S_LIST_ADJUSTER_PATTERN_NODE).cast::<Ptr>())
                                .add(AS_S_LIST_PATTERN_NODE_NEXT))
                            .cast::<Ptr>();
                    }
                    *this.add(S_LIST_ADJUSTER_NEXT_OFFSET).cast::<i32>() =
                        offset.wrapping_add(1i32);
                    (*this.add(S_LIST_ADJUSTER_LAST_ADJUSTED_OFFSET).cast::<u32>() as i32)
                }
            } else {
                if ((*((*this.add(S_LIST_ADJUSTER_PATTERN_NODE).cast::<Ptr>())
                    .add(AS_S_LIST_PATTERN_NODE_TYPE))
                .cast::<u32>() as i32)
                    == (AS_LPT_START as i32))
                {
                    if (*this.add(S_LIST_ADJUSTER_REPEAT_COUNT).cast::<u32>() > (0i32 as u32)) {
                        {
                            let place = this.add(S_LIST_ADJUSTER_REPEAT_COUNT);
                            *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_sub(1u32);
                        };
                    }
                    let mut info_storage = std::pin::pin!(Storage::<16>::new(None));
                    let info = info_storage.create(|dst| {
                        {
                            zero_bytes(dst, 16);
                            *dst.add(S_INFO_REPEAT_COUNT).cast::<u32>() =
                                *this.add(S_LIST_ADJUSTER_REPEAT_COUNT).cast::<u32>();
                            *dst.add(S_INFO_START_NODE).cast::<Ptr>() =
                                *this.add(S_LIST_ADJUSTER_PATTERN_NODE).cast::<Ptr>();
                        };
                    });
                    super::array::Array::<super::array::Record<16>>::push_last(
                        this.add(S_LIST_ADJUSTER_STACK),
                        info,
                    );
                    *this.add(S_LIST_ADJUSTER_REPEAT_COUNT).cast::<u32>() = (0i32 as u32);
                    *this.add(S_LIST_ADJUSTER_PATTERN_NODE).cast::<Ptr>() =
                        *((*this.add(S_LIST_ADJUSTER_PATTERN_NODE).cast::<Ptr>())
                            .add(AS_S_LIST_PATTERN_NODE_NEXT))
                        .cast::<Ptr>();
                    {
                        let place = this.add(S_LIST_ADJUSTER_LAST_OFFSET);
                        *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_sub(1i32);
                    };
                    self::s_list_adjuster_adjust_offset(this, offset)
                } else {
                    if ((*((*this.add(S_LIST_ADJUSTER_PATTERN_NODE).cast::<Ptr>())
                        .add(AS_S_LIST_PATTERN_NODE_TYPE))
                    .cast::<u32>() as i32)
                        == (AS_LPT_END as i32))
                    {
                        if (array::get_length(this.add(S_LIST_ADJUSTER_STACK)) == (0i32 as u32)) {
                            self::as_c_reader_error(
                                *this.add(S_LIST_ADJUSTER_READER).cast::<Ptr>(),
                                c_text(c"LoadByteCode failed. The bytecode is invalid. Number of bytes read from stream: %d"),
                            );
                            return 0i32;
                        }
                        let mut info_2_storage = std::pin::pin!(Storage::<16>::new(None));
                        let info_2 = info_2_storage.create(|dst| {
                            super::array::Array::<super::array::Record<16>>::pop_into(
                                dst,
                                this.add(S_LIST_ADJUSTER_STACK),
                            );
                        });
                        *this.add(S_LIST_ADJUSTER_REPEAT_COUNT).cast::<u32>() =
                            *info_2.add(S_INFO_REPEAT_COUNT).cast::<u32>();
                        if (*this.add(S_LIST_ADJUSTER_REPEAT_COUNT).cast::<u32>() != 0u32) {
                            *this.add(S_LIST_ADJUSTER_PATTERN_NODE).cast::<Ptr>() =
                                *info_2.add(S_INFO_START_NODE).cast::<Ptr>();
                        } else {
                            *this.add(S_LIST_ADJUSTER_PATTERN_NODE).cast::<Ptr>() =
                                *((*this.add(S_LIST_ADJUSTER_PATTERN_NODE).cast::<Ptr>())
                                    .add(AS_S_LIST_PATTERN_NODE_NEXT))
                                .cast::<Ptr>();
                        }
                        {
                            let place = this.add(S_LIST_ADJUSTER_LAST_OFFSET);
                            *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_sub(1i32);
                        };
                        self::s_list_adjuster_adjust_offset(this, offset)
                    } else {
                        // Something is wrong with the pattern list declaration
                        self::as_c_reader_error(
                            *this.add(S_LIST_ADJUSTER_READER).cast::<Ptr>(),
                            c_text(c"LoadByteCode failed. The bytecode is invalid. Number of bytes read from stream: %d"),
                        );
                        0i32
                    }
                }
            }
        }
    }
}

// asCReader::SListAdjuster::SetRepeatCount
#[unsafe(export_name = "_ZN9asCReader13SListAdjuster14SetRepeatCountEj")]
pub(crate) unsafe extern "C" fn s_list_adjuster_set_repeat_count(this: Ptr, mut rc: u32) {
    unsafe {
        // Now move to the next patternNode
        *this.add(S_LIST_ADJUSTER_PATTERN_NODE).cast::<Ptr>() =
            *((*this.add(S_LIST_ADJUSTER_PATTERN_NODE).cast::<Ptr>())
                .add(AS_S_LIST_PATTERN_NODE_NEXT))
            .cast::<Ptr>();
        *this.add(S_LIST_ADJUSTER_REPEAT_COUNT).cast::<u32>() = rc;
    }
}

// asCReader::SListAdjuster::AdjustAllocMem
#[unsafe(export_name = "_ZN9asCReader13SListAdjuster14AdjustAllocMemEv")]
pub(crate) unsafe extern "C" fn s_list_adjuster_adjust_alloc_mem(this: Ptr) {
    unsafe {
        *((*this.add(S_LIST_ADJUSTER_ALLOC_MEM_BC).cast::<Ptr>()).wrapping_add(4)).cast::<u32>() =
            *this.add(S_LIST_ADJUSTER_MAX_OFFSET).cast::<u32>();
    }
}

// asCReader::SListAdjuster::SetNextType
#[unsafe(export_name = "_ZN9asCReader13SListAdjuster11SetNextTypeEi")]
pub(crate) unsafe extern "C" fn s_list_adjuster_set_next_type(this: Ptr, mut type_id: i32) {
    unsafe {
        *this.add(S_LIST_ADJUSTER_NEXT_TYPE_ID).cast::<i32>() = type_id;
    }
}

// asCReader::CalculateStackNeeded
#[unsafe(export_name = "_ZN9asCReader20CalculateStackNeededEP17asCScriptFunction")]
pub(crate) unsafe extern "C" fn as_c_reader_calculate_stack_needed(this: Ptr, mut func: Ptr) {
    unsafe {
        let mut largest_stack_used: i32 = 0i32;
        // Clear the known stack size for each bytecode
        let mut stack_size_storage =
            std::pin::pin!(Storage::<32>::new(Some(array::Array::<i32>::destroy)));
        let stack_size = stack_size_storage.create(|dst| {
            array::init(dst);
        });
        array::Array::<i32>::set_length(
            stack_size,
            array::get_length(
                (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                    .add(SCRIPT_FUNCTION_DATA_BYTE_CODE),
            ),
        );
        super::records::fill(
            array::Array::<i32>::at(stack_size, (0i32 as u32)),
            1i32.wrapping_neg(),
            (array::get_length(stack_size).wrapping_mul(4i32 as u32) as u64),
        );
        // Add the first instruction to the list of unchecked code
        // paths and set the stack size at that instruction to variableSpace
        let mut paths_storage =
            std::pin::pin!(Storage::<32>::new(Some(array::Array::<u32>::destroy)));
        let paths = paths_storage.create(|dst| {
            array::init(dst);
        });
        {
            let mut tmp = std::pin::pin!(Storage::<4>::new(None));
            array::Array::<u32>::push_last(paths, tmp.put(0i32 as u32));
        }
        *(array::Array::<i32>::at(stack_size, (0i32 as u32))).cast::<i32>() =
            (*((*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                .add(SCRIPT_FUNCTION_DATA_VARIABLE_SPACE))
            .cast::<u32>() as i32);
        // Go through each of the code paths
        {
            let mut p: u32 = (0i32 as u32);
            while (p < array::get_length(paths)) {
                'body_1: {
                    let mut pos: u32 = *array::Array::<u32>::at(paths, p).cast::<u32>();
                    let mut curr_stack_size: i32 =
                        *array::Array::<i32>::at(stack_size, pos).cast::<i32>();
                    let mut bc: u8 = *(array::Array::<u32>::at(
                        (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                            .add(SCRIPT_FUNCTION_DATA_BYTE_CODE),
                        pos,
                    ))
                    .cast::<u8>();
                    if ((bc as i32) == (AS_BC_RET as i32)) {
                        break 'body_1;
                    }
                    // Determine the change in stack size for this instruction
                    let mut stack_inc: i32 = forms::layout(bc as usize).stack_delta;
                    if (stack_inc == 65535i32) {
                        // Determine the true delta from the instruction arguments
                        if ((((((((bc as i32) == (AS_BC_CALL as i32))
                            || ((bc as i32) == (AS_BC_CALLSYS as i32)))
                            || ((bc as i32) == (AS_BC_THISCALL1 as i32)))
                            || ((bc as i32) == (AS_BC_CALLBND as i32)))
                            || ((bc as i32) == (AS_BC_ALLOC as i32)))
                            || ((bc as i32) == (AS_BC_CALLINTF as i32)))
                            || ((bc as i32) == (AS_BC_CALL_PTR as i32)))
                        {
                            let mut called: Ptr =
                                self::as_c_reader_get_called_function(this, func, pos);
                            if (!called.is_null()) {
                                stack_inc =
                                    super::as_scriptfunction::as_c_script_function_get_space_needed_for_arguments(
                                        called,
                                    )
                                    .wrapping_neg();
                                if (!(*called.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>())
                                    .is_null())
                                {
                                    stack_inc = stack_inc.wrapping_sub(2i32);
                                }
                                if super::as_scriptfunction::as_c_script_function_does_return_on_stack(called) {
                                    stack_inc = stack_inc.wrapping_sub(2i32);
                                }
                            } else {
                                stack_inc = 2i32.wrapping_neg();
                            }
                        }
                    }
                    curr_stack_size = curr_stack_size.wrapping_add(stack_inc);

                    if (curr_stack_size > largest_stack_used) {
                        largest_stack_used = curr_stack_size;
                    }
                    if ((bc as i32) == (AS_BC_JMP as i32)) {
                        // Find the label that we should jump to
                        let mut offset: i32 = *((array::Array::<u32>::at(
                            (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                                .add(SCRIPT_FUNCTION_DATA_BYTE_CODE),
                            pos,
                        ))
                        .wrapping_offset((1i32 as isize) * 4))
                        .cast::<i32>();
                        pos = pos.wrapping_add(2i32.wrapping_add(offset) as u32);
                        // Add the destination as a new path
                        if (*array::Array::<i32>::at(stack_size, pos).cast::<i32>()
                            == 1i32.wrapping_neg())
                        {
                            *array::Array::<i32>::at(stack_size, pos).cast::<i32>() =
                                curr_stack_size;
                            array::Array::<u32>::push_last(paths, (&raw mut pos).cast::<u8>());
                        }
                        break 'body_1;
                    } else {
                        if (((((((((bc as i32) == (AS_BC_JZ as i32))
                            || ((bc as i32) == (AS_BC_JNZ as i32)))
                            || ((bc as i32) == (AS_BC_J_LOW_Z as i32)))
                            || ((bc as i32) == (AS_BC_J_LOW_NZ as i32)))
                            || ((bc as i32) == (AS_BC_JS as i32)))
                            || ((bc as i32) == (AS_BC_JNS as i32)))
                            || ((bc as i32) == (AS_BC_JP as i32)))
                            || ((bc as i32) == (AS_BC_JNP as i32)))
                        {
                            // Find the label that is being jumped to
                            let mut offset_2: i32 = *((array::Array::<u32>::at(
                                (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                                    .add(SCRIPT_FUNCTION_DATA_BYTE_CODE),
                                pos,
                            ))
                            .wrapping_offset((1i32 as isize) * 4))
                            .cast::<i32>();
                            // Add both paths to the code paths
                            pos = pos.wrapping_add(2i32 as u32);
                            if (*array::Array::<i32>::at(stack_size, pos).cast::<i32>()
                                == 1i32.wrapping_neg())
                            {
                                *array::Array::<i32>::at(stack_size, pos).cast::<i32>() =
                                    curr_stack_size;
                                array::Array::<u32>::push_last(paths, (&raw mut pos).cast::<u8>());
                            }
                            pos = pos.wrapping_add(offset_2 as u32);
                            if (*array::Array::<i32>::at(stack_size, pos).cast::<i32>()
                                == 1i32.wrapping_neg())
                            {
                                *array::Array::<i32>::at(stack_size, pos).cast::<i32>() =
                                    curr_stack_size;
                                array::Array::<u32>::push_last(paths, (&raw mut pos).cast::<u8>());
                            }
                            break 'body_1;
                        } else {
                            if ((bc as i32) == (AS_BC_JMPP as i32)) {
                                pos = pos.wrapping_add(1u32);
                                // Add all subsequent JMP instructions to the path
                                while ((*(array::Array::<u32>::at(
                                    (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                                        .add(SCRIPT_FUNCTION_DATA_BYTE_CODE),
                                    pos,
                                ))
                                .cast::<u8>() as i32)
                                    == (AS_BC_JMP as i32))
                                {
                                    if (*array::Array::<i32>::at(stack_size, pos).cast::<i32>()
                                        == 1i32.wrapping_neg())
                                    {
                                        *array::Array::<i32>::at(stack_size, pos).cast::<i32>() =
                                            curr_stack_size;
                                        array::Array::<u32>::push_last(
                                            paths,
                                            (&raw mut pos).cast::<u8>(),
                                        );
                                    }
                                    pos = pos.wrapping_add(2i32 as u32);
                                }
                                break 'body_1;
                            } else {
                                // Add next instruction to the paths
                                pos = pos.wrapping_add(forms::layout(bc as usize).words as u32);
                                if (*array::Array::<i32>::at(stack_size, pos).cast::<i32>()
                                    == 1i32.wrapping_neg())
                                {
                                    *array::Array::<i32>::at(stack_size, pos).cast::<i32>() =
                                        curr_stack_size;
                                    array::Array::<u32>::push_last(
                                        paths,
                                        (&raw mut pos).cast::<u8>(),
                                    );
                                }
                                break 'body_1;
                            }
                        }
                    }
                }
                p = p.wrapping_add(1u32);
            }
        }
        *((*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
            .add(SCRIPT_FUNCTION_DATA_STACK_NEEDED))
        .cast::<i32>() = largest_stack_used;
    }
}

// asCReader::CalculateAdjustmentByPos
#[unsafe(export_name = "_ZN9asCReader24CalculateAdjustmentByPosEP17asCScriptFunction")]
pub(crate) unsafe extern "C" fn as_c_reader_calculate_adjustment_by_pos(this: Ptr, mut func: Ptr) {
    unsafe {
        // Adjust the offset of all negative variables (parameters) as
        // all pointers have been stored as having a size of 1 dword
        let mut n: u32 = 0u32;
        let mut adjustments_storage =
            std::pin::pin!(Storage::<32>::new(Some(array::Array::<i32>::destroy)));
        let adjustments = adjustments_storage.create(|dst| {
            array::init(dst);
        });
        let mut offset: u32 = (0i32 as u32);
        if (!(*func.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>()).is_null()) {
            {
                let mut tmp = std::pin::pin!(Storage::<4>::new(None));
                array::Array::<i32>::push_last(adjustments, tmp.put(offset as i32));
            }
            {
                let mut tmp_2 = std::pin::pin!(Storage::<4>::new(None));
                array::Array::<i32>::push_last(adjustments, tmp_2.put(1i32.wrapping_sub(2i32)));
            }
            offset = offset.wrapping_add(1i32 as u32);
        }
        if super::as_scriptfunction::as_c_script_function_does_return_on_stack(func) {
            {
                let mut tmp_3 = std::pin::pin!(Storage::<4>::new(None));
                array::Array::<i32>::push_last(adjustments, tmp_3.put(offset as i32));
            }
            {
                let mut tmp_4 = std::pin::pin!(Storage::<4>::new(None));
                array::Array::<i32>::push_last(adjustments, tmp_4.put(1i32.wrapping_sub(2i32)));
            }
            offset = offset.wrapping_add(1i32 as u32);
        }
        {
            n = (0i32 as u32);
            while (n < array::get_length(func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES))) {
                {
                    if (!(super::as_datatype::as_c_data_type_is_primitive(array::Array::<
                        array::DataType,
                    >::at(
                        func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                        n,
                    ))) || super::as_datatype::reference(array::Array::<array::DataType>::at(
                        func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                        n,
                    ))) {
                        {
                            let mut tmp_5 = std::pin::pin!(Storage::<4>::new(None));
                            array::Array::<i32>::push_last(adjustments, tmp_5.put(offset as i32));
                        }
                        {
                            let mut tmp_6 = std::pin::pin!(Storage::<4>::new(None));
                            array::Array::<i32>::push_last(
                                adjustments,
                                tmp_6.put(1i32.wrapping_sub(2i32)),
                            );
                        }
                        offset = offset.wrapping_add(1i32 as u32);
                    } else {
                        offset = offset.wrapping_add(
                            (super::as_datatype::as_c_data_type_get_size_on_stack_d_words(
                                array::Array::<array::DataType>::at(
                                    func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                                    n,
                                ),
                            ) as u32),
                        );
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        // Build look-up table with the adjustments for each stack position
        array::Array::<i32>::set_length(this.add(AS_C_READER_ADJUST_NEGATIVE_STACK_BY_POS), offset);
        super::records::fill(
            array::address_of(this.add(AS_C_READER_ADJUST_NEGATIVE_STACK_BY_POS)),
            0i32,
            (array::get_length(this.add(AS_C_READER_ADJUST_NEGATIVE_STACK_BY_POS)) as u64)
                .wrapping_mul(4u64),
        );
        {
            n = (0i32 as u32);
            while (n < array::get_length(adjustments)) {
                {
                    let mut pos: i32 = *array::Array::<i32>::at(adjustments, n).cast::<i32>();
                    let mut adjust: i32 =
                        *(array::Array::<i32>::at(adjustments, n.wrapping_add(1i32 as u32)))
                            .cast::<i32>();
                    {
                        let mut i: u32 = (pos.wrapping_add(1i32) as u32);
                        while (i < array::get_length(
                            this.add(AS_C_READER_ADJUST_NEGATIVE_STACK_BY_POS),
                        )) {
                            {
                                {
                                    let place = array::Array::<i32>::at(
                                        this.add(AS_C_READER_ADJUST_NEGATIVE_STACK_BY_POS),
                                        i,
                                    );
                                    *place.cast::<i32>() =
                                        (*place.cast::<i32>()).wrapping_add(adjust);
                                };
                            }
                            i = i.wrapping_add(1u32);
                        }
                    }
                }
                n = n.wrapping_add(2i32 as u32);
            }
        }
        // The bytecode has been stored as if all object variables take up only 1 dword.
        // It is necessary to adjust to the size according to the current platform.
        array::Array::<i32>::set_length(adjustments, (0i32 as u32));
        let mut highest_pos: i32 = 0i32;
        {
            n = (0i32 as u32);
            while (n < array::get_length(
                (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                    .add(SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_TYPES),
            )) {
                {
                    // Determine the size the variable currently occupies on the stack
                    let mut size: i32 = 2i32;
                    // objVariableTypes is null if the type is a null pointer
                    if ((!(*(array::Array::<Ptr>::at(
                        (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                            .add(SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_TYPES),
                        n,
                    ))
                    .cast::<Ptr>())
                    .is_null()
                        && ((super::dispatch::c_type_info_get_flags(
                            *(array::Array::<Ptr>::at(
                                (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                                    .add(SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_TYPES),
                                n,
                            ))
                            .cast::<Ptr>(),
                        ) & AS_OBJ_VALUE)
                            != 0u32))
                        && (n
                            >= *((*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                                .add(SCRIPT_FUNCTION_DATA_OBJ_VARIABLES_ON_HEAP))
                            .cast::<u32>()))
                    {
                        size = (super::dispatch::c_type_info_get_size(
                            *(array::Array::<Ptr>::at(
                                (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                                    .add(SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_TYPES),
                                n,
                            ))
                            .cast::<Ptr>(),
                        ) as i32);
                        if (size < 4i32) {
                            size = 1i32;
                        } else {
                            size = size.wrapping_div(4i32);
                        }
                    }
                    // Check if type has a different size than stored
                    if (size > 1i32) {
                        if (*(array::Array::<i32>::at(
                            (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                                .add(SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_POS),
                            n,
                        ))
                        .cast::<i32>()
                            > highest_pos)
                        {
                            highest_pos = *(array::Array::<i32>::at(
                                (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                                    .add(SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_POS),
                                n,
                            ))
                            .cast::<i32>();
                        }
                        array::Array::<i32>::push_last(
                            adjustments,
                            array::Array::<i32>::at(
                                (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                                    .add(SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_POS),
                                n,
                            ),
                        );
                        {
                            let mut tmp_7 = std::pin::pin!(Storage::<4>::new(None));
                            array::Array::<i32>::push_last(
                                adjustments,
                                tmp_7.put(size.wrapping_sub(1i32)),
                            );
                        }
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        // Count position 0 too
        array::Array::<i32>::set_length(
            this.add(AS_C_READER_ADJUST_BY_POS),
            (highest_pos.wrapping_add(1i32) as u32),
        );
        super::records::fill(
            array::address_of(this.add(AS_C_READER_ADJUST_BY_POS)),
            0i32,
            (array::get_length(this.add(AS_C_READER_ADJUST_BY_POS)) as u64).wrapping_mul(4u64),
        );
        // Build look-up table with the adjustments for each stack position
        {
            n = (0i32 as u32);
            while (n < array::get_length(adjustments)) {
                {
                    let mut pos_2: i32 = *array::Array::<i32>::at(adjustments, n).cast::<i32>();
                    let mut adjust_2: i32 =
                        *(array::Array::<i32>::at(adjustments, n.wrapping_add(1i32 as u32)))
                            .cast::<i32>();
                    {
                        let mut i_2: u32 = (pos_2 as u32);
                        while (i_2 < array::get_length(this.add(AS_C_READER_ADJUST_BY_POS))) {
                            {
                                {
                                    let place = array::Array::<i32>::at(
                                        this.add(AS_C_READER_ADJUST_BY_POS),
                                        i_2,
                                    );
                                    *place.cast::<i32>() =
                                        (*place.cast::<i32>()).wrapping_add(adjust_2);
                                };
                            }
                            i_2 = i_2.wrapping_add(1u32);
                        }
                    }
                }
                n = n.wrapping_add(2i32 as u32);
            }
        }
    }
}

// asCReader::AdjustStackPosition
#[unsafe(export_name = "_ZN9asCReader19AdjustStackPositionEi")]
pub(crate) unsafe extern "C" fn as_c_reader_adjust_stack_position(this: Ptr, mut pos: i32) -> i32 {
    unsafe {
        if (pos >= (array::get_length(this.add(AS_C_READER_ADJUST_BY_POS)) as i32)) {
            // It can be higher for primitives allocated on top of highest object variable
            if (array::get_length(this.add(AS_C_READER_ADJUST_BY_POS)) != 0u32) {
                pos = pos.wrapping_add(
                    ((*(array::Array::<i32>::at(
                        this.add(AS_C_READER_ADJUST_BY_POS),
                        (array::get_length(this.add(AS_C_READER_ADJUST_BY_POS)))
                            .wrapping_sub(1i32 as u32),
                    ))
                    .cast::<i32>() as i16) as i32),
                );
            }
        } else {
            if (pos >= 0i32) {
                pos = pos.wrapping_add(
                    ((*(array::Array::<i32>::at(this.add(AS_C_READER_ADJUST_BY_POS), (pos as u32)))
                        .cast::<i32>() as i16) as i32),
                );
            } else {
                if (pos.wrapping_neg()
                    >= (array::get_length(this.add(AS_C_READER_ADJUST_NEGATIVE_STACK_BY_POS))
                        as i32))
                {
                    self::as_c_reader_error(this, c_text(c"LoadByteCode failed. The bytecode is invalid. Number of bytes read from stream: %d"));
                } else {
                    pos = pos.wrapping_add(
                        ((*(array::Array::<i32>::at(
                            this.add(AS_C_READER_ADJUST_NEGATIVE_STACK_BY_POS),
                            (pos.wrapping_neg() as u32),
                        ))
                        .cast::<i32>() as i16) as i32),
                    );
                }
            }
        }
        pos
    }
}

// asCReader::GetCalledFunction
#[unsafe(export_name = "_ZN9asCReader17GetCalledFunctionEP17asCScriptFunctionj")]
pub(crate) unsafe extern "C" fn as_c_reader_get_called_function(
    this: Ptr,
    mut func: Ptr,
    mut program_pos: u32,
) -> Ptr {
    unsafe {
        let mut bc: u8 = *(array::Array::<u32>::at(
            (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                .add(SCRIPT_FUNCTION_DATA_BYTE_CODE),
            program_pos,
        ))
        .cast::<u8>();
        if (((((bc as i32) == (AS_BC_CALL as i32)) || ((bc as i32) == (AS_BC_CALLSYS as i32)))
            || ((bc as i32) == (AS_BC_THISCALL1 as i32)))
            || ((bc as i32) == (AS_BC_CALLINTF as i32)))
        {
            // Find the function from the function id in bytecode
            let mut func_id: i32 = *((array::Array::<u32>::at(
                (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                    .add(SCRIPT_FUNCTION_DATA_BYTE_CODE),
                program_pos,
            ))
            .wrapping_offset((1i32 as isize) * 4))
            .cast::<i32>();
            return *(array::Array::<Ptr>::at(
                (*this.add(AS_C_READER_ENGINE).cast::<Ptr>())
                    .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                (func_id as u32),
            ))
            .cast::<Ptr>();
        } else {
            if ((bc as i32) == (AS_BC_ALLOC as i32)) {
                // Find the function from the function id in the bytecode
                let mut func_id_2: i32 = *((array::Array::<u32>::at(
                    (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                        .add(SCRIPT_FUNCTION_DATA_BYTE_CODE),
                    program_pos.wrapping_add(2i32 as u32),
                ))
                .wrapping_offset((1i32 as isize) * 4))
                .cast::<i32>();
                return *(array::Array::<Ptr>::at(
                    (*this.add(AS_C_READER_ENGINE).cast::<Ptr>())
                        .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                    (func_id_2 as u32),
                ))
                .cast::<Ptr>();
            } else {
                if ((bc as i32) == (AS_BC_CALLBND as i32)) {
                    // Find the function from the engine's bind array
                    let mut func_id_3: i32 = *((array::Array::<u32>::at(
                        (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                            .add(SCRIPT_FUNCTION_DATA_BYTE_CODE),
                        program_pos,
                    ))
                    .wrapping_offset((1i32 as isize) * 4))
                    .cast::<i32>();
                    return *((*(array::Array::<Ptr>::at(
                        (*this.add(AS_C_READER_ENGINE).cast::<Ptr>())
                            .add(AS_C_SCRIPT_ENGINE_IMPORTED_FUNCTIONS),
                        ((func_id_3 & !1073741824i32) as u32),
                    ))
                    .cast::<Ptr>())
                    .add(S_BIND_INFO_IMPORTED_FUNCTION_SIGNATURE))
                    .cast::<Ptr>();
                } else {
                    if ((bc as i32) == (AS_BC_CALL_PTR as i32)) {
                        let mut v: u32 = 0u32;
                        let mut var: i32 = (*((array::Array::<u32>::at(
                            (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                                .add(SCRIPT_FUNCTION_DATA_BYTE_CODE),
                            program_pos,
                        ))
                        .wrapping_offset((1i32 as isize) * 2))
                        .cast::<i16>() as i32);
                        // Find the funcdef from the local variable
                        {
                            v = (0i32 as u32);
                            while (v < array::get_length(
                                (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                                    .add(SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_POS),
                            )) {
                                {
                                    if (*(array::Array::<i32>::at(
                                        (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                                            .add(SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_POS),
                                        v,
                                    ))
                                    .cast::<i32>()
                                        == var)
                                    {
                                        return *((super::as_typeinfo::cast_to_funcdef_type(
                                            *(array::Array::<Ptr>::at(
                                                (*func
                                                    .add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA)
                                                    .cast::<Ptr>())
                                                .add(SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_TYPES),
                                                v,
                                            ))
                                            .cast::<Ptr>(),
                                        ))
                                        .add(AS_C_FUNCDEF_TYPE_FUNCDEF))
                                        .cast::<Ptr>();
                                    }
                                }
                                v = v.wrapping_add(1u32);
                            }
                        }
                        // Look in parameters
                        let mut param_pos: i32 = 0i32;
                        if (!(*func.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>()).is_null())
                        {
                            param_pos = param_pos.wrapping_sub(2i32);
                        }
                        if super::as_scriptfunction::as_c_script_function_does_return_on_stack(func)
                        {
                            param_pos = param_pos.wrapping_sub(2i32);
                        }
                        {
                            v = (0i32 as u32);
                            while (v < array::get_length(
                                func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                            )) {
                                {
                                    if (var == param_pos) {
                                        if (super::as_datatype::as_c_data_type_is_funcdef(
                                            array::Array::<array::DataType>::at(
                                                func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                                                v,
                                            ),
                                        )) {
                                            return *((super::as_typeinfo::cast_to_funcdef_type(
                                                super::as_datatype::info(array::Array::<
                                                    array::DataType,
                                                >::at(
                                                    func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                                                    v,
                                                )),
                                            ))
                                            .add(AS_C_FUNCDEF_TYPE_FUNCDEF))
                                            .cast::<Ptr>();
                                        } else {
                                            *this.add(AS_C_READER_ERROR).cast::<bool>() = true;
                                            return null_mut::<u8>();
                                        }
                                    }
                                    param_pos = param_pos.wrapping_sub(
                                        super::as_datatype::as_c_data_type_get_size_on_stack_d_words(
                                            array::Array::<array::DataType>::at(
                                                func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                                                v,
                                            ),
                                        ),
                                    );
                                }
                                v = v.wrapping_add(1u32);
                            }
                        }
                    }
                }
            }
        }
        null_mut::<u8>()
    }
}

// asCReader::AdjustGetOffset
#[unsafe(export_name = "_ZN9asCReader15AdjustGetOffsetEiP17asCScriptFunctionj")]
pub(crate) unsafe extern "C" fn as_c_reader_adjust_get_offset(
    this: Ptr,
    mut offset: i32,
    mut func: Ptr,
    mut program_pos: u32,
) -> i32 {
    unsafe {
        // Get offset 0 doesn't need adjustment
        if (offset == 0i32) {
            return 0i32;
        }
        let mut bc_alloc: bool = false;
        // Find out which function that will be called
        let mut called_func: Ptr = null_mut::<u8>();
        let mut stack_delta: i32 = 0i32;
        {
            let mut n: u32 = program_pos;
            'cycle_1: while (array::get_length(
                (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                    .add(SCRIPT_FUNCTION_DATA_BYTE_CODE),
            ) != 0u32)
            {
                let mut bc: u8 = *(array::Array::<u32>::at(
                    (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                        .add(SCRIPT_FUNCTION_DATA_BYTE_CODE),
                    n,
                ))
                .cast::<u8>();
                if ((((((((bc as i32) == (AS_BC_CALL as i32))
                    || ((bc as i32) == (AS_BC_CALLSYS as i32)))
                    || ((bc as i32) == (AS_BC_THISCALL1 as i32)))
                    || ((bc as i32) == (AS_BC_CALLINTF as i32)))
                    || ((bc as i32) == (AS_BC_ALLOC as i32)))
                    || ((bc as i32) == (AS_BC_CALLBND as i32)))
                    || ((bc as i32) == (AS_BC_CALL_PTR as i32)))
                {
                    // The alloc instruction allocates the object memory
                    // so it doesn't take the this pointer as input
                    if ((bc as i32) == (AS_BC_ALLOC as i32)) {
                        bc_alloc = true;
                    }
                    called_func = self::as_c_reader_get_called_function(this, func, n);
                    break 'cycle_1;
                } else {
                    if (((bc as i32) == (AS_BC_REFCPY as i32))
                        || ((bc as i32) == (AS_BC_COPY as i32)))
                    {
                        return offset.wrapping_sub(1i32.wrapping_sub(2i32));
                    }
                }
                // Keep track of the stack size between the
                // instruction that needs to be adjusted and the call
                stack_delta = stack_delta.wrapping_add(forms::layout(bc as usize).stack_delta);
                n = n.wrapping_add(forms::layout(bc as usize).words as u32);
            }
        }
        if called_func.is_null() {
            self::as_c_reader_error(this, c_text(c"LoadByteCode failed. The bytecode is invalid. Number of bytes read from stream: %d"));
            return offset;
        }
        // Count the number of pointers pushed on the stack above the
        // current offset, and then adjust the offset accordingly
        let mut num_ptrs: u32 = (0i32 as u32);
        let mut curr_offset: i32 = stack_delta.wrapping_neg();
        if (((offset > curr_offset)
            && !super::dispatch::c_script_function_get_object_type(called_func).is_null())
            && !bc_alloc)
        {
            curr_offset = curr_offset.wrapping_add(1i32);
            if (curr_offset > 0i32) {
                num_ptrs = num_ptrs.wrapping_add(1u32);
            } else {
                if (stack_delta != 0i32) {
                    curr_offset = curr_offset.wrapping_add(1i32);
                }
            }
        }
        if ((offset > curr_offset)
            && super::as_scriptfunction::as_c_script_function_does_return_on_stack(called_func))
        {
            curr_offset = curr_offset.wrapping_add(1i32);
            if (curr_offset > 0i32) {
                num_ptrs = num_ptrs.wrapping_add(1u32);
            } else {
                if (stack_delta != 0i32) {
                    curr_offset = curr_offset.wrapping_add(1i32);
                }
            }
        }
        {
            let mut p: u32 = (0i32 as u32);
            'cycle_2: while (p < array::get_length(
                called_func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
            )) {
                {
                    if (offset <= curr_offset) {
                        break 'cycle_2;
                    }
                    if (!(super::as_datatype::as_c_data_type_is_primitive(array::Array::<
                        array::DataType,
                    >::at(
                        called_func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                        p,
                    ))) || super::as_datatype::reference(array::Array::<array::DataType>::at(
                        called_func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                        p,
                    ))) {
                        curr_offset = curr_offset.wrapping_add(1i32);
                        if (curr_offset > 0i32) {
                            num_ptrs = num_ptrs.wrapping_add(1u32);
                        } else {
                            if (stack_delta != 0i32) {
                                curr_offset = curr_offset.wrapping_add(1i32);
                            }
                        }
                        // The variable arg ? has an additiona 32bit integer with the typeid
                        if (super::as_datatype::any_type(array::Array::<array::DataType>::at(
                            called_func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                            p,
                        ))) {
                            curr_offset = curr_offset.wrapping_add(1i32);
                        }
                    } else {
                        curr_offset = curr_offset.wrapping_add(
                            super::as_datatype::as_c_data_type_get_size_on_stack_d_words(
                                array::Array::<array::DataType>::at(
                                    called_func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                                    p,
                                ),
                            ),
                        );
                    }
                }
                p = p.wrapping_add(1u32);
            }
        }
        ((offset as u32).wrapping_sub(num_ptrs.wrapping_mul(1i32.wrapping_sub(2i32) as u32)) as i32)
    }
}

// asCReader::FindTypeId
#[unsafe(export_name = "_ZN9asCReader10FindTypeIdEi")]
pub(crate) unsafe extern "C" fn as_c_reader_find_type_id(this: Ptr, mut idx: i32) -> i32 {
    unsafe {
        if ((idx >= 0i32)
            && (idx < (array::get_length(this.add(AS_C_READER_USED_TYPE_IDS)) as i32)))
        {
            *(array::Array::<i32>::at(this.add(AS_C_READER_USED_TYPE_IDS), (idx as u32)))
                .cast::<i32>()
        } else {
            self::as_c_reader_error(this, c_text(c"LoadByteCode failed. The bytecode is invalid. Number of bytes read from stream: %d"));
            0i32
        }
    }
}

// asCReader::FindType
#[unsafe(export_name = "_ZN9asCReader8FindTypeEi")]
pub(crate) unsafe extern "C" fn as_c_reader_find_type(this: Ptr, mut idx: i32) -> Ptr {
    unsafe {
        if ((idx < 0i32) || (idx >= (array::get_length(this.add(AS_C_READER_USED_TYPES)) as i32))) {
            self::as_c_reader_error(this, c_text(c"LoadByteCode failed. The bytecode is invalid. Number of bytes read from stream: %d"));
            return null_mut::<u8>();
        }
        *(array::Array::<Ptr>::at(this.add(AS_C_READER_USED_TYPES), (idx as u32))).cast::<Ptr>()
    }
}

// asCWriter::asCWriter
#[unsafe(export_name = "_ZN9asCWriterC1EP9asCModuleP15asIBinaryStreamP15asCScriptEngineb")]
pub(crate) unsafe extern "C" fn initialize_as_c_writer_as_c_writer(
    this: Ptr,
    mut module: Ptr,
    mut stream: Ptr,
    mut engine: Ptr,
    mut strip_debug: bool,
) {
    unsafe {
        *this.add(AS_C_WRITER_MODULE).cast::<Ptr>() = module;
        *this.add(AS_C_WRITER_STREAM).cast::<Ptr>() = stream;
        *this.add(AS_C_WRITER_ENGINE).cast::<Ptr>() = engine;
        *this.add(AS_C_WRITER_STRIP_DEBUG_INFO).cast::<bool>() = strip_debug;
        *this.add(AS_C_WRITER_ERROR).cast::<bool>() = false;
        *this.add(AS_C_WRITER_BYTES_WRITTEN).cast::<u32>() = (0i32 as u32);
        array::init(this.add(AS_C_WRITER_USED_TYPE_IDS));
        array::init(this.add(AS_C_WRITER_USED_TYPES));
        array::init(this.add(AS_C_WRITER_USED_FUNCTIONS));
        array::init(this.add(AS_C_WRITER_USED_GLOBAL_PROPERTIES));
        array::init(this.add(AS_C_WRITER_USED_STRING_CONSTANTS));
        super::map::Map::<Ptr, i32>::init(this.add(AS_C_WRITER_STRING_TO_INDEX_MAP));
        array::init(this.add(AS_C_WRITER_SAVED_FUNCTIONS));
        array::init(this.add(AS_C_WRITER_SAVED_DATA_TYPES));
        array::init(this.add(AS_C_WRITER_SAVED_STRINGS));
        super::map::Map::<super::map::Text, i32>::init(this.add(AS_C_WRITER_STRING_TO_ID_MAP));
        array::init(this.add(AS_C_WRITER_ADJUST_STACK_BY_POS));
        array::init(this.add(AS_C_WRITER_ADJUST_NEGATIVE_STACK_BY_POS));
        array::init(this.add(AS_C_WRITER_BYTECODE_NBR_BY_POS));
        array::init(this.add(AS_C_WRITER_USED_OBJECT_PROPERTIES));
        array::init(this.add(AS_C_WRITER_LIST_ADJUSTERS));
    }
}
#[unsafe(export_name = "_ZN9asCWriterC2EP9asCModuleP15asIBinaryStreamP15asCScriptEngineb")]
unsafe extern "C" fn base_initialize_as_c_writer_as_c_writer(
    this: Ptr,
    mut module: Ptr,
    mut stream: Ptr,
    mut engine: Ptr,
    mut strip_debug: bool,
) {
    unsafe { initialize_as_c_writer_as_c_writer(this, module, stream, engine, strip_debug) }
}

// asCWriter::Error
#[unsafe(export_name = "_ZN9asCWriter5ErrorEPKc")]
pub(crate) unsafe extern "C" fn as_c_writer_error(this: Ptr, mut msg: Ptr) -> i32 {
    unsafe {
        // Don't write if it has already been reported an error earlier
        if (!(*this.add(AS_C_WRITER_ERROR).cast::<bool>())) {
            let mut str_value_storage =
                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
            let str_value = str_value_storage.create(|dst| {
                super::as_string::init(dst);
            });
            super::as_string::format_unsigned(
                str_value,
                msg,
                *this.add(AS_C_WRITER_BYTES_WRITTEN).cast::<u32>(),
            );
            super::dispatch::c_script_engine_write_message(
                *this.add(AS_C_WRITER_ENGINE).cast::<Ptr>(),
                c_text(c""),
                0i32,
                0i32,
                AS_MSGTYPE_ERROR,
                super::as_string::address(str_value),
            );
            *this.add(AS_C_WRITER_ERROR).cast::<bool>() = true;
        }
        AS_ERROR
    }
}

// asCWriter::WriteData
#[unsafe(export_name = "_ZN9asCWriter9WriteDataEPKvj")]
pub(crate) unsafe extern "C" fn as_c_writer_write_data(
    this: Ptr,
    mut data: Ptr,
    mut size: u32,
) -> i32 {
    unsafe {
        let mut ret: i32 = 0i32;
        {
            let mut n: i32 = (size.wrapping_sub(1i32 as u32) as i32);
            while ((ret >= 0i32) && (n >= 0i32)) {
                {
                    ret = super::dispatch::i_binary_stream_write(
                        *this.add(AS_C_WRITER_STREAM).cast::<Ptr>(),
                        data.wrapping_offset(n as isize),
                        (1i32 as u32),
                    );
                }
                n = n.wrapping_sub(1i32);
            }
        }
        if (ret < 0i32) {
            self::as_c_writer_error(this, c_text(c"Unexpected end of file"));
        }
        {
            let place = this.add(AS_C_WRITER_BYTES_WRITTEN);
            *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(size);
        };
        ret
    }
}

// asCWriter::Write
#[unsafe(export_name = "_ZN9asCWriter5WriteEv")]
pub(crate) unsafe extern "C" fn as_c_writer_write(this: Ptr) -> i32 {
    unsafe {
        let mut i: u64 = 0u64;
        let mut count: u64 = 0u64;
        // Write the flag as 1byte even on platforms with 4byte booleans
        self::as_c_writer_write_encoded_int64(
            this,
            ((if *this.add(AS_C_WRITER_STRIP_DEBUG_INFO).cast::<bool>() {
                1i32
            } else {
                0i32
            }) as i64),
        );
        // Store enums
        {
            count = (array::get_length(
                (*this.add(AS_C_WRITER_MODULE).cast::<Ptr>()).add(AS_C_MODULE_ENUM_TYPES),
            ) as u64);
            self::as_c_writer_write_encoded_int64(this, (count as i64));
            {
                i = (0i32 as u64);
                while (i < count) {
                    {
                        self::as_c_writer_write_type_declaration(
                            this,
                            *(array::Array::<Ptr>::at(
                                (*this.add(AS_C_WRITER_MODULE).cast::<Ptr>())
                                    .add(AS_C_MODULE_ENUM_TYPES),
                                (i as u32),
                            ))
                            .cast::<Ptr>(),
                            1i32,
                        );
                        self::as_c_writer_write_type_declaration(
                            this,
                            *(array::Array::<Ptr>::at(
                                (*this.add(AS_C_WRITER_MODULE).cast::<Ptr>())
                                    .add(AS_C_MODULE_ENUM_TYPES),
                                (i as u32),
                            ))
                            .cast::<Ptr>(),
                            2i32,
                        );
                    }
                    i = i.wrapping_add(1u64);
                }
            }
        }
        // Store type declarations first
        {
            count = (array::get_length(
                (*this.add(AS_C_WRITER_MODULE).cast::<Ptr>()).add(AS_C_MODULE_CLASS_TYPES),
            ) as u64);
            self::as_c_writer_write_encoded_int64(this, (count as i64));
            {
                i = (0i32 as u64);
                while (i < count) {
                    {
                        // Store only the name of the class/interface types
                        self::as_c_writer_write_type_declaration(
                            this,
                            *(array::Array::<Ptr>::at(
                                (*this.add(AS_C_WRITER_MODULE).cast::<Ptr>())
                                    .add(AS_C_MODULE_CLASS_TYPES),
                                (i as u32),
                            ))
                            .cast::<Ptr>(),
                            1i32,
                        );
                    }
                    i = i.wrapping_add(1u64);
                }
            }
        }
        // Store func defs
        {
            count = (array::get_length(
                (*this.add(AS_C_WRITER_MODULE).cast::<Ptr>()).add(AS_C_MODULE_FUNC_DEFS),
            ) as u64);
            self::as_c_writer_write_encoded_int64(this, (count as i64));
            {
                i = (0i32 as u64);
                while (i < count) {
                    {
                        self::as_c_writer_write_function(
                            this,
                            *((*(array::Array::<Ptr>::at(
                                (*this.add(AS_C_WRITER_MODULE).cast::<Ptr>())
                                    .add(AS_C_MODULE_FUNC_DEFS),
                                (i as u32),
                            ))
                            .cast::<Ptr>())
                            .add(AS_C_FUNCDEF_TYPE_FUNCDEF))
                            .cast::<Ptr>(),
                        );
                    }
                    i = i.wrapping_add(1u64);
                }
            }
        }
        // Now store all interface methods
        {
            count = (array::get_length(
                (*this.add(AS_C_WRITER_MODULE).cast::<Ptr>()).add(AS_C_MODULE_CLASS_TYPES),
            ) as u64);
            {
                i = (0i32 as u64);
                while (i < count) {
                    {
                        if (super::as_objecttype::as_c_object_type_is_interface(
                            *(array::Array::<Ptr>::at(
                                (*this.add(AS_C_WRITER_MODULE).cast::<Ptr>())
                                    .add(AS_C_MODULE_CLASS_TYPES),
                                (i as u32),
                            ))
                            .cast::<Ptr>(),
                        )) {
                            self::as_c_writer_write_type_declaration(
                                this,
                                *(array::Array::<Ptr>::at(
                                    (*this.add(AS_C_WRITER_MODULE).cast::<Ptr>())
                                        .add(AS_C_MODULE_CLASS_TYPES),
                                    (i as u32),
                                ))
                                .cast::<Ptr>(),
                                2i32,
                            );
                        }
                    }
                    i = i.wrapping_add(1u64);
                }
            }
        }
        // Then store the class methods and behaviours
        {
            {
                i = (0i32 as u64);
                while (i < count) {
                    {
                        if (!(super::as_objecttype::as_c_object_type_is_interface(
                            *(array::Array::<Ptr>::at(
                                (*this.add(AS_C_WRITER_MODULE).cast::<Ptr>())
                                    .add(AS_C_MODULE_CLASS_TYPES),
                                (i as u32),
                            ))
                            .cast::<Ptr>(),
                        ))) {
                            self::as_c_writer_write_type_declaration(
                                this,
                                *(array::Array::<Ptr>::at(
                                    (*this.add(AS_C_WRITER_MODULE).cast::<Ptr>())
                                        .add(AS_C_MODULE_CLASS_TYPES),
                                    (i as u32),
                                ))
                                .cast::<Ptr>(),
                                2i32,
                            );
                        }
                    }
                    i = i.wrapping_add(1u64);
                }
            }
        }
        // Then store the class properties
        {
            {
                i = (0i32 as u64);
                while (i < count) {
                    {
                        if (!(super::as_objecttype::as_c_object_type_is_interface(
                            *(array::Array::<Ptr>::at(
                                (*this.add(AS_C_WRITER_MODULE).cast::<Ptr>())
                                    .add(AS_C_MODULE_CLASS_TYPES),
                                (i as u32),
                            ))
                            .cast::<Ptr>(),
                        ))) {
                            self::as_c_writer_write_type_declaration(
                                this,
                                *(array::Array::<Ptr>::at(
                                    (*this.add(AS_C_WRITER_MODULE).cast::<Ptr>())
                                        .add(AS_C_MODULE_CLASS_TYPES),
                                    (i as u32),
                                ))
                                .cast::<Ptr>(),
                                3i32,
                            );
                        }
                    }
                    i = i.wrapping_add(1u64);
                }
            }
        }
        // Store typedefs
        {
            count = (array::get_length(
                (*this.add(AS_C_WRITER_MODULE).cast::<Ptr>()).add(AS_C_MODULE_TYPE_DEFS),
            ) as u64);
            self::as_c_writer_write_encoded_int64(this, (count as i64));
            {
                i = (0i32 as u64);
                while (i < count) {
                    {
                        self::as_c_writer_write_type_declaration(
                            this,
                            *(array::Array::<Ptr>::at(
                                (*this.add(AS_C_WRITER_MODULE).cast::<Ptr>())
                                    .add(AS_C_MODULE_TYPE_DEFS),
                                (i as u32),
                            ))
                            .cast::<Ptr>(),
                            1i32,
                        );
                        self::as_c_writer_write_type_declaration(
                            this,
                            *(array::Array::<Ptr>::at(
                                (*this.add(AS_C_WRITER_MODULE).cast::<Ptr>())
                                    .add(AS_C_MODULE_TYPE_DEFS),
                                (i as u32),
                            ))
                            .cast::<Ptr>(),
                            2i32,
                        );
                    }
                    i = i.wrapping_add(1u64);
                }
            }
        }
        // scriptGlobals[]
        {
            count = (super::symbols::size(
                (*this.add(AS_C_WRITER_MODULE).cast::<Ptr>()).add(AS_C_MODULE_SCRIPT_GLOBALS),
            ) as u64);
            self::as_c_writer_write_encoded_int64(this, (count as i64));
            let mut it_storage = std::pin::pin!(Storage::<16>::new(None));
            let it = it_storage.create(|dst| {
                super::symbols::list(
                    dst,
                    (*this.add(AS_C_WRITER_MODULE).cast::<Ptr>()).add(AS_C_MODULE_SCRIPT_GLOBALS),
                );
            });
            while super::symbols::valid(it) {
                {
                    self::as_c_writer_write_global_property(this, super::symbols::current(it));
                }
                super::symbols::next(it, 0i32);
            }
        }
        // scriptFunctions[]
        {
            count = (0i32 as u64);
            {
                i = (0i32 as u64);
                while (i
                    < (array::get_length(
                        (*this.add(AS_C_WRITER_MODULE).cast::<Ptr>())
                            .add(AS_C_MODULE_SCRIPT_FUNCTIONS),
                    ) as u64))
                {
                    {
                        if (*((*(array::Array::<Ptr>::at(
                            (*this.add(AS_C_WRITER_MODULE).cast::<Ptr>())
                                .add(AS_C_MODULE_SCRIPT_FUNCTIONS),
                            (i as u32),
                        ))
                        .cast::<Ptr>())
                        .add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE))
                        .cast::<Ptr>())
                        .is_null()
                        {
                            count = count.wrapping_add(1u64);
                        }
                    }
                    i = i.wrapping_add(1u64);
                }
            }
            self::as_c_writer_write_encoded_int64(this, (count as i64));
            {
                i = (0i32 as u64);
                while (i
                    < (array::get_length(
                        (*this.add(AS_C_WRITER_MODULE).cast::<Ptr>())
                            .add(AS_C_MODULE_SCRIPT_FUNCTIONS),
                    ) as u64))
                {
                    {
                        if (*((*(array::Array::<Ptr>::at(
                            (*this.add(AS_C_WRITER_MODULE).cast::<Ptr>())
                                .add(AS_C_MODULE_SCRIPT_FUNCTIONS),
                            (i as u32),
                        ))
                        .cast::<Ptr>())
                        .add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE))
                        .cast::<Ptr>())
                        .is_null()
                        {
                            self::as_c_writer_write_function(
                                this,
                                *(array::Array::<Ptr>::at(
                                    (*this.add(AS_C_WRITER_MODULE).cast::<Ptr>())
                                        .add(AS_C_MODULE_SCRIPT_FUNCTIONS),
                                    (i as u32),
                                ))
                                .cast::<Ptr>(),
                            );
                        }
                    }
                    i = i.wrapping_add(1u64);
                }
            }
        }
        // globalFunctions[]
        {
            count = ((super::symbols::size(
                (*this.add(AS_C_WRITER_MODULE).cast::<Ptr>()).add(AS_C_MODULE_GLOBAL_FUNCTIONS),
            ) as i32) as u64);
            let mut func_it_storage = std::pin::pin!(Storage::<16>::new(None));
            let func_it = func_it_storage.create(|dst| {
                super::symbols::list(
                    dst,
                    (*this.add(AS_C_WRITER_MODULE).cast::<Ptr>()).add(AS_C_MODULE_GLOBAL_FUNCTIONS),
                );
            });
            self::as_c_writer_write_encoded_int64(this, (count as i64));
            while super::symbols::valid(func_it) {
                self::as_c_writer_write_function(this, super::symbols::current(func_it));
                super::symbols::next(func_it, 0i32);
            }
        }
        // bindInformations[]
        {
            count = (array::get_length(
                (*this.add(AS_C_WRITER_MODULE).cast::<Ptr>()).add(AS_C_MODULE_BIND_INFORMATIONS),
            ) as u64);
            self::as_c_writer_write_encoded_int64(this, (count as i64));
            {
                i = (0i32 as u64);
                while (i < count) {
                    {
                        self::as_c_writer_write_function(
                            this,
                            *((*(array::Array::<Ptr>::at(
                                (*this.add(AS_C_WRITER_MODULE).cast::<Ptr>())
                                    .add(AS_C_MODULE_BIND_INFORMATIONS),
                                (i as u32),
                            ))
                            .cast::<Ptr>())
                            .add(S_BIND_INFO_IMPORTED_FUNCTION_SIGNATURE))
                            .cast::<Ptr>(),
                        );
                        self::as_c_writer_write_string(
                            this,
                            (*(array::Array::<Ptr>::at(
                                (*this.add(AS_C_WRITER_MODULE).cast::<Ptr>())
                                    .add(AS_C_MODULE_BIND_INFORMATIONS),
                                (i as u32),
                            ))
                            .cast::<Ptr>())
                            .add(S_BIND_INFO_IMPORT_FROM_MODULE),
                        );
                    }
                    i = i.wrapping_add(1u64);
                }
            }
        }
        // usedTypes[]
        {
            count = (array::get_length(this.add(AS_C_WRITER_USED_TYPES)) as u64);
            self::as_c_writer_write_encoded_int64(this, (count as i64));
            {
                i = (0i32 as u64);
                while (i < count) {
                    {
                        self::as_c_writer_write_type_info(
                            this,
                            *(array::Array::<Ptr>::at(
                                this.add(AS_C_WRITER_USED_TYPES),
                                (i as u32),
                            ))
                            .cast::<Ptr>(),
                        );
                    }
                    i = i.wrapping_add(1u64);
                }
            }
        }
        // usedTypeIds[]
        self::as_c_writer_write_used_type_ids(this);
        // usedFunctions[]
        self::as_c_writer_write_used_functions(this);
        // usedGlobalProperties[]
        self::as_c_writer_write_used_global_props(this);
        // usedStringConstants[]
        self::as_c_writer_write_used_string_constants(this);
        // usedObjectProperties[]
        self::as_c_writer_write_used_object_props(this);
        (if *this.add(AS_C_WRITER_ERROR).cast::<bool>() {
            AS_ERROR
        } else {
            AS_SUCCESS
        })
    }
}

// asCWriter::FindStringConstantIndex
#[unsafe(export_name = "_ZN9asCWriter23FindStringConstantIndexEPv")]
pub(crate) unsafe extern "C" fn as_c_writer_find_string_constant_index(
    this: Ptr,
    mut str_value: Ptr,
) -> i32 {
    unsafe {
        let mut cursor: Ptr = null_mut::<u8>();
        if (super::map::Map::<Ptr, i32>::find(
            this.add(AS_C_WRITER_STRING_TO_INDEX_MAP),
            (&raw mut cursor).cast::<u8>(),
            (&raw mut str_value).cast::<u8>(),
        )) {
            return *cursor.add(AS_S_MAP_NODE_VALUE).cast::<i32>();
        }
        array::Array::<Ptr>::push_last(
            this.add(AS_C_WRITER_USED_STRING_CONSTANTS),
            (&raw mut str_value).cast::<u8>(),
        );
        let mut index: i32 = ((array::get_length(this.add(AS_C_WRITER_USED_STRING_CONSTANTS)))
            .wrapping_sub(1i32 as u32) as i32);
        super::map::Map::<Ptr, i32>::insert(
            this.add(AS_C_WRITER_STRING_TO_INDEX_MAP),
            (&raw mut str_value).cast::<u8>(),
            (&raw mut index).cast::<u8>(),
        );
        index
    }
}

// asCWriter::WriteUsedStringConstants
#[unsafe(export_name = "_ZN9asCWriter24WriteUsedStringConstantsEv")]
pub(crate) unsafe extern "C" fn as_c_writer_write_used_string_constants(this: Ptr) {
    unsafe {
        let mut count: u32 = array::get_length(this.add(AS_C_WRITER_USED_STRING_CONSTANTS));
        self::as_c_writer_write_encoded_int64(this, (count as i64));
        let mut str_value_storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
        let str_value = str_value_storage.create(|dst| {
            super::as_string::init(dst);
        });
        {
            let mut i: u32 = (0i32 as u32);
            while (i < count) {
                {
                    let mut length: u32 = 0u32;
                    super::dispatch::i_string_factory_get_raw_string_data(
                        *((*this.add(AS_C_WRITER_ENGINE).cast::<Ptr>())
                            .add(AS_C_SCRIPT_ENGINE_STRING_FACTORY))
                        .cast::<Ptr>(),
                        *(array::Array::<Ptr>::at(this.add(AS_C_WRITER_USED_STRING_CONSTANTS), i))
                            .cast::<Ptr>(),
                        null_mut::<u8>(),
                        (&raw mut length).cast::<u8>(),
                    );
                    super::as_string::set_length(str_value, (length as u64));
                    super::dispatch::i_string_factory_get_raw_string_data(
                        *((*this.add(AS_C_WRITER_ENGINE).cast::<Ptr>())
                            .add(AS_C_SCRIPT_ENGINE_STRING_FACTORY))
                        .cast::<Ptr>(),
                        *(array::Array::<Ptr>::at(this.add(AS_C_WRITER_USED_STRING_CONSTANTS), i))
                            .cast::<Ptr>(),
                        super::as_string::address(str_value),
                        (&raw mut length).cast::<u8>(),
                    );
                    self::as_c_writer_write_string(this, str_value);
                }
                i = i.wrapping_add(1u32);
            }
        }
    }
}

// asCWriter::WriteUsedFunctions
#[unsafe(export_name = "_ZN9asCWriter18WriteUsedFunctionsEv")]
pub(crate) unsafe extern "C" fn as_c_writer_write_used_functions(this: Ptr) {
    unsafe {
        let mut count: u32 = array::get_length(this.add(AS_C_WRITER_USED_FUNCTIONS));
        self::as_c_writer_write_encoded_int64(this, (count as i64));
        {
            let mut n: u32 = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_WRITER_USED_FUNCTIONS))) {
                {
                    let mut c: i8 = 0i8;
                    // Write enough data to be able to uniquely identify the function upon load
                    let mut func: Ptr =
                        *(array::Array::<Ptr>::at(this.add(AS_C_WRITER_USED_FUNCTIONS), n))
                            .cast::<Ptr>();
                    if (!func.is_null()) {
                        // Is the function from the module or the application?
                        c = (if !(*func.add(AS_C_SCRIPT_FUNCTION_MODULE).cast::<Ptr>()).is_null() {
                            109i8
                        } else {
                            97i8
                        });
                        // Functions and methods that are shared and not owned by the module can be
                        // stored as 's' to tell the reader that these are received from other modules.
                        if ((((c as i32) == (109i8 as i32))
                            && super::dispatch::c_script_function_is_shared(func))
                            && (array::Array::<Ptr>::index_of(
                                (*this.add(AS_C_WRITER_MODULE).cast::<Ptr>())
                                    .add(AS_C_MODULE_SCRIPT_FUNCTIONS),
                                (&raw mut func).cast::<u8>(),
                            ) < 0i32))
                        {
                            c = 115i8;
                        }
                        self::as_c_writer_write_data(
                            this,
                            (&raw mut c).cast::<u8>(),
                            (1i32 as u32),
                        );
                        self::as_c_writer_write_function_signature(this, func);
                    } else {
                        // null function pointer
                        c = 110i8;
                        self::as_c_writer_write_data(
                            this,
                            (&raw mut c).cast::<u8>(),
                            (1i32 as u32),
                        );
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
    }
}

// asCWriter::WriteFunctionSignature
#[unsafe(export_name = "_ZN9asCWriter22WriteFunctionSignatureEP17asCScriptFunction")]
pub(crate) unsafe extern "C" fn as_c_writer_write_function_signature(this: Ptr, mut func: Ptr) {
    unsafe {
        let mut i: u32 = 0u32;
        let mut count: u32 = 0u32;
        self::as_c_writer_write_string(this, func.add(AS_C_SCRIPT_FUNCTION_NAME));
        if (super::as_string::eq_c(func.add(AS_C_SCRIPT_FUNCTION_NAME), c_text(c"$dlgte"))) {
            // It's not necessary to write anything else
            return;
        }
        self::as_c_writer_write_data_type(this, func.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE));
        count = array::get_length(func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES));
        self::as_c_writer_write_encoded_int64(this, (count as i64));
        {
            i = (0i32 as u32);
            while (i < count) {
                {
                    self::as_c_writer_write_data_type(
                        this,
                        array::Array::<array::DataType>::at(
                            func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                            i,
                        ),
                    );
                }
                i = i.wrapping_add(1u32);
            }
        }
        // Only write the inout flags if any of them are set
        count = (0i32 as u32);
        {
            i = array::get_length(func.add(AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS));
            'cycle_2: while (i > (0i32 as u32)) {
                {
                    if ((*(array::Array::<u32>::at(
                        func.add(AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS),
                        i.wrapping_sub(1i32 as u32),
                    ))
                    .cast::<u32>() as i32)
                        != (AS_TM_NONE as i32))
                    {
                        count = i;
                        break 'cycle_2;
                    }
                }
                i = i.wrapping_sub(1u32);
            }
        }
        self::as_c_writer_write_encoded_int64(this, (count as i64));
        {
            i = (0i32 as u32);
            while (i < count) {
                {
                    self::as_c_writer_write_encoded_int64(
                        this,
                        (*(array::Array::<u32>::at(func.add(AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS), i))
                            .cast::<u32>() as i64),
                    );
                }
                i = i.wrapping_add(1u32);
            }
        }
        self::as_c_writer_write_encoded_int64(
            this,
            (*func.add(AS_C_SCRIPT_FUNCTION_FUNC_TYPE).cast::<i32>() as i64),
        );
        // Write the default args, from last to first
        count = (0i32 as u32);
        {
            i = array::get_length(func.add(AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS));
            while ({
                let previous = i;
                i = i.wrapping_sub(1u32);
                previous
            } > (0i32 as u32))
            {
                if (!(*(array::Array::<Ptr>::at(func.add(AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS), i))
                    .cast::<Ptr>())
                .is_null())
                {
                    count = count.wrapping_add(1u32);
                }
            }
        }
        self::as_c_writer_write_encoded_int64(this, (count as i64));
        {
            i = array::get_length(func.add(AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS));
            while ({
                let previous = i;
                i = i.wrapping_sub(1u32);
                previous
            } > (0i32 as u32))
            {
                if (!(*(array::Array::<Ptr>::at(func.add(AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS), i))
                    .cast::<Ptr>())
                .is_null())
                {
                    self::as_c_writer_write_string(
                        this,
                        *(array::Array::<Ptr>::at(func.add(AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS), i))
                            .cast::<Ptr>(),
                    );
                }
            }
        }
        self::as_c_writer_write_type_info(
            this,
            *func.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>(),
        );
        if (!(*func.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>()).is_null()) {
            let mut b: u8 = (0i32 as u8);
            b = ((b as i32).wrapping_add(
                (if super::dispatch::c_script_function_is_read_only(func) {
                    1i32
                } else {
                    0i32
                }),
            ) as u8);
            b = ((b as i32).wrapping_add(
                (if super::dispatch::c_script_function_is_private(func) {
                    2i32
                } else {
                    0i32
                }),
            ) as u8);
            b = ((b as i32).wrapping_add(
                (if super::dispatch::c_script_function_is_protected(func) {
                    4i32
                } else {
                    0i32
                }),
            ) as u8);
            self::as_c_writer_write_data(this, (&raw mut b).cast::<u8>(), (1i32 as u32));
        } else {
            if (*func.add(AS_C_SCRIPT_FUNCTION_FUNC_TYPE).cast::<i32>() == AS_FUNC_FUNCDEF) {
                if (!(*func.add(AS_C_SCRIPT_FUNCTION_NAME_SPACE).cast::<Ptr>()).is_null()) {
                    // This funcdef was declared as global entity
                    let mut b_2: u8 = (110i8 as u8);
                    self::as_c_writer_write_data(this, (&raw mut b_2).cast::<u8>(), (1i32 as u32));
                    self::as_c_writer_write_string(
                        this,
                        (*func.add(AS_C_SCRIPT_FUNCTION_NAME_SPACE).cast::<Ptr>())
                            .add(AS_S_NAME_SPACE_NAME),
                    );
                } else {
                    // This funcdef was declared as class member
                    let mut b_3: u8 = (111i8 as u8);
                    self::as_c_writer_write_data(this, (&raw mut b_3).cast::<u8>(), (1i32 as u32));
                    self::as_c_writer_write_type_info(
                        this,
                        *((*func.add(AS_C_SCRIPT_FUNCTION_FUNCDEF_TYPE).cast::<Ptr>())
                            .add(AS_C_FUNCDEF_TYPE_PARENT_CLASS))
                        .cast::<Ptr>(),
                    );
                }
            } else {
                self::as_c_writer_write_string(
                    this,
                    (*func.add(AS_C_SCRIPT_FUNCTION_NAME_SPACE).cast::<Ptr>())
                        .add(AS_S_NAME_SPACE_NAME),
                );
            }
        }
    }
}

// asCWriter::WriteFunction
#[unsafe(export_name = "_ZN9asCWriter13WriteFunctionEP17asCScriptFunction")]
pub(crate) unsafe extern "C" fn as_c_writer_write_function(this: Ptr, mut func: Ptr) {
    unsafe {
        let mut c: i8 = 0i8;
        // If there is no function, then store a null char
        if func.is_null() {
            c = 0i8;
            self::as_c_writer_write_data(this, (&raw mut c).cast::<u8>(), (1i32 as u32));
            return;
        }
        // First check if the function has been saved already
        {
            let mut f: u32 = (0i32 as u32);
            while (f < array::get_length(this.add(AS_C_WRITER_SAVED_FUNCTIONS))) {
                {
                    if (*(array::Array::<Ptr>::at(this.add(AS_C_WRITER_SAVED_FUNCTIONS), f))
                        .cast::<Ptr>()
                        == func)
                    {
                        c = 114i8;
                        self::as_c_writer_write_data(
                            this,
                            (&raw mut c).cast::<u8>(),
                            (1i32 as u32),
                        );
                        self::as_c_writer_write_encoded_int64(this, (f as i64));
                        return;
                    }
                }
                f = f.wrapping_add(1u32);
            }
        }
        // Keep a reference to the function in the list
        array::Array::<Ptr>::push_last(
            this.add(AS_C_WRITER_SAVED_FUNCTIONS),
            (&raw mut func).cast::<u8>(),
        );
        c = 102i8;
        self::as_c_writer_write_data(this, (&raw mut c).cast::<u8>(), (1i32 as u32));
        let mut i: u32 = 0u32;
        let mut count: u32 = 0u32;
        self::as_c_writer_write_function_signature(this, func);
        if (*func.add(AS_C_SCRIPT_FUNCTION_FUNC_TYPE).cast::<i32>() == AS_FUNC_SCRIPT) {
            let mut bits: i8 = (0i32 as i8);
            bits = ((bits as i32).wrapping_add(
                (if super::dispatch::c_script_function_is_shared(func) {
                    1i32
                } else {
                    0i32
                }),
            ) as i8);
            bits = ((bits as i32).wrapping_add(
                (if *func
                    .add(AS_C_SCRIPT_FUNCTION_DONT_CLEAN_UP_ON_EXCEPTION)
                    .cast::<bool>()
                {
                    2i32
                } else {
                    0i32
                }),
            ) as i8);
            if (array::Array::<Ptr>::index_of(
                (*this.add(AS_C_WRITER_MODULE).cast::<Ptr>()).add(AS_C_MODULE_EXTERNAL_FUNCTIONS),
                (&raw mut func).cast::<u8>(),
            ) >= 0i32)
            {
                bits = ((bits as i32).wrapping_add(4i32) as i8);
            }
            self::as_c_writer_write_data(this, (&raw mut bits).cast::<u8>(), (1i32 as u32));
            // For external shared functions the rest is not needed
            if (((bits as i32) & 4i32) != 0i32) {
                return;
            }
            // Calculate the adjustment by position lookup table
            self::as_c_writer_calculate_adjustment_by_pos(this, func);
            self::as_c_writer_write_byte_code(this, func);
            let mut var_space: u32 = (self::as_c_writer_adjust_stack_position(
                this,
                (*((*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                    .add(SCRIPT_FUNCTION_DATA_VARIABLE_SPACE))
                .cast::<u32>() as i32),
            ) as u32);
            self::as_c_writer_write_encoded_int64(this, (var_space as i64));
            count = array::get_length(
                (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                    .add(SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_POS),
            );
            self::as_c_writer_write_encoded_int64(this, (count as i64));
            {
                i = (0i32 as u32);
                while (i < count) {
                    {
                        self::as_c_writer_write_type_info(
                            this,
                            *(array::Array::<Ptr>::at(
                                (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                                    .add(SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_TYPES),
                                i,
                            ))
                            .cast::<Ptr>(),
                        );
                        self::as_c_writer_write_encoded_int64(
                            this,
                            (self::as_c_writer_adjust_stack_position(
                                this,
                                *(array::Array::<i32>::at(
                                    (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                                        .add(SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_POS),
                                    i,
                                ))
                                .cast::<i32>(),
                            ) as i64),
                        );
                    }
                    i = i.wrapping_add(1u32);
                }
            }
            if (count > (0i32 as u32)) {
                self::as_c_writer_write_encoded_int64(
                    this,
                    (*((*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                        .add(SCRIPT_FUNCTION_DATA_OBJ_VARIABLES_ON_HEAP))
                    .cast::<u32>() as i64),
                );
            }
            self::as_c_writer_write_encoded_int64(
                this,
                (array::get_length(
                    (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                        .add(SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_INFO),
                ) as i64),
            );
            {
                i = (0i32 as u32);
                while (i < array::get_length(
                    (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                        .add(SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_INFO),
                )) {
                    {
                        // The program position must be adjusted to be in number of instructions
                        self::as_c_writer_write_encoded_int64(
                            this,
                            (*(array::Array::<i32>::at(
                                this.add(AS_C_WRITER_BYTECODE_NBR_BY_POS),
                                *((super::array::raw_at::<12>(
                                    (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                                        .add(SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_INFO),
                                    i,
                                ))
                                .add(AS_S_OBJECT_VARIABLE_INFO_PROGRAM_POS))
                                .cast::<u32>(),
                            ))
                            .cast::<i32>() as i64),
                        );
                        self::as_c_writer_write_encoded_int64(
                            this,
                            (self::as_c_writer_adjust_stack_position(
                                this,
                                *((super::array::raw_at::<12>(
                                    (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                                        .add(SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_INFO),
                                    i,
                                ))
                                .add(AS_S_OBJECT_VARIABLE_INFO_VARIABLE_OFFSET))
                                .cast::<i32>(),
                            ) as i64),
                        );
                        self::as_c_writer_write_encoded_int64(
                            this,
                            (*((super::array::raw_at::<12>(
                                (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                                    .add(SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_INFO),
                                i,
                            ))
                            .add(AS_S_OBJECT_VARIABLE_INFO_OPTION))
                            .cast::<u32>() as i64),
                        );
                    }
                    i = i.wrapping_add(1u32);
                }
            }
            // The program position (every even number) needs to be adjusted
            // to be in number of instructions instead of DWORD offset
            if (!(*this.add(AS_C_WRITER_STRIP_DEBUG_INFO).cast::<bool>())) {
                let mut length: u32 = array::get_length(
                    (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                        .add(SCRIPT_FUNCTION_DATA_LINE_NUMBERS),
                );
                self::as_c_writer_write_encoded_int64(this, (length as i64));
                {
                    i = (0i32 as u32);
                    while (i < length) {
                        {
                            if ((i & (1i32 as u32)) == (0i32 as u32)) {
                                self::as_c_writer_write_encoded_int64(
                                    this,
                                    (*(array::Array::<i32>::at(
                                        this.add(AS_C_WRITER_BYTECODE_NBR_BY_POS),
                                        (*(array::Array::<i32>::at(
                                            (*func
                                                .add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA)
                                                .cast::<Ptr>())
                                            .add(SCRIPT_FUNCTION_DATA_LINE_NUMBERS),
                                            i,
                                        ))
                                        .cast::<i32>()
                                            as u32),
                                    ))
                                    .cast::<i32>() as i64),
                                );
                            } else {
                                self::as_c_writer_write_encoded_int64(
                                    this,
                                    (*(array::Array::<i32>::at(
                                        (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                                            .add(SCRIPT_FUNCTION_DATA_LINE_NUMBERS),
                                        i,
                                    ))
                                    .cast::<i32>() as i64),
                                );
                            }
                        }
                        i = i.wrapping_add(1u32);
                    }
                }
                // Write the array of script sections
                length = array::get_length(
                    (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                        .add(SCRIPT_FUNCTION_DATA_SECTION_IDXS),
                );
                self::as_c_writer_write_encoded_int64(this, (length as i64));
                {
                    i = (0i32 as u32);
                    while (i < length) {
                        {
                            if ((i & (1i32 as u32)) == (0i32 as u32)) {
                                self::as_c_writer_write_encoded_int64(
                                    this,
                                    (*(array::Array::<i32>::at(
                                        this.add(AS_C_WRITER_BYTECODE_NBR_BY_POS),
                                        (*(array::Array::<i32>::at(
                                            (*func
                                                .add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA)
                                                .cast::<Ptr>())
                                            .add(SCRIPT_FUNCTION_DATA_SECTION_IDXS),
                                            i,
                                        ))
                                        .cast::<i32>()
                                            as u32),
                                    ))
                                    .cast::<i32>() as i64),
                                );
                            } else {
                                if (*(array::Array::<i32>::at(
                                    (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                                        .add(SCRIPT_FUNCTION_DATA_SECTION_IDXS),
                                    i,
                                ))
                                .cast::<i32>()
                                    >= 0i32)
                                {
                                    self::as_c_writer_write_string(
                                        this,
                                        *(array::Array::<Ptr>::at(
                                            (*this.add(AS_C_WRITER_ENGINE).cast::<Ptr>())
                                                .add(AS_C_SCRIPT_ENGINE_SCRIPT_SECTION_NAMES),
                                            (*(array::Array::<i32>::at(
                                                (*func
                                                    .add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA)
                                                    .cast::<Ptr>())
                                                .add(SCRIPT_FUNCTION_DATA_SECTION_IDXS),
                                                i,
                                            ))
                                            .cast::<i32>()
                                                as u32),
                                        ))
                                        .cast::<Ptr>(),
                                    );
                                } else {
                                    c = (0i32 as i8);
                                    self::as_c_writer_write_data(
                                        this,
                                        (&raw mut c).cast::<u8>(),
                                        (1i32 as u32),
                                    );
                                }
                            }
                        }
                        i = i.wrapping_add(1u32);
                    }
                }
            }
            // Write the variable information
            if (!(*this.add(AS_C_WRITER_STRIP_DEBUG_INFO).cast::<bool>())) {
                self::as_c_writer_write_encoded_int64(
                    this,
                    (array::get_length(
                        (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                            .add(SCRIPT_FUNCTION_DATA_VARIABLES),
                    ) as i64),
                );
                {
                    i = (0i32 as u32);
                    while (i < array::get_length(
                        (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                            .add(SCRIPT_FUNCTION_DATA_VARIABLES),
                    )) {
                        {
                            // The program position must be adjusted to be in number of instructions
                            self::as_c_writer_write_encoded_int64(
                                this,
                                (*(array::Array::<i32>::at(
                                    this.add(AS_C_WRITER_BYTECODE_NBR_BY_POS),
                                    *((*(array::Array::<Ptr>::at(
                                        (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                                            .add(SCRIPT_FUNCTION_DATA_VARIABLES),
                                        i,
                                    ))
                                    .cast::<Ptr>())
                                    .add(AS_S_SCRIPT_VARIABLE_DECLARED_AT_PROGRAM_POS))
                                    .cast::<u32>(),
                                ))
                                .cast::<i32>() as i64),
                            );
                            // The stack position must be adjusted according to the pointer sizes
                            self::as_c_writer_write_encoded_int64(
                                this,
                                (self::as_c_writer_adjust_stack_position(
                                    this,
                                    *((*(array::Array::<Ptr>::at(
                                        (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                                            .add(SCRIPT_FUNCTION_DATA_VARIABLES),
                                        i,
                                    ))
                                    .cast::<Ptr>())
                                    .add(AS_S_SCRIPT_VARIABLE_STACK_OFFSET))
                                    .cast::<i32>(),
                                ) as i64),
                            );
                            self::as_c_writer_write_string(
                                this,
                                (*(array::Array::<Ptr>::at(
                                    (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                                        .add(SCRIPT_FUNCTION_DATA_VARIABLES),
                                    i,
                                ))
                                .cast::<Ptr>())
                                .add(AS_S_SCRIPT_VARIABLE_NAME),
                            );
                            self::as_c_writer_write_data_type(
                                this,
                                (*(array::Array::<Ptr>::at(
                                    (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                                        .add(SCRIPT_FUNCTION_DATA_VARIABLES),
                                    i,
                                ))
                                .cast::<Ptr>())
                                .add(AS_S_SCRIPT_VARIABLE_TYPE),
                            );
                        }
                        i = i.wrapping_add(1u32);
                    }
                }
            }
            // Store script section name
            if (!(*this.add(AS_C_WRITER_STRIP_DEBUG_INFO).cast::<bool>())) {
                if (*((*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                    .add(SCRIPT_FUNCTION_DATA_SCRIPT_SECTION_IDX))
                .cast::<i32>()
                    >= 0i32)
                {
                    self::as_c_writer_write_string(
                        this,
                        *(array::Array::<Ptr>::at(
                            (*this.add(AS_C_WRITER_ENGINE).cast::<Ptr>())
                                .add(AS_C_SCRIPT_ENGINE_SCRIPT_SECTION_NAMES),
                            (*((*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                                .add(SCRIPT_FUNCTION_DATA_SCRIPT_SECTION_IDX))
                            .cast::<i32>() as u32),
                        ))
                        .cast::<Ptr>(),
                    );
                } else {
                    c = (0i32 as i8);
                    self::as_c_writer_write_data(this, (&raw mut c).cast::<u8>(), (1i32 as u32));
                }
                self::as_c_writer_write_encoded_int64(
                    this,
                    (*((*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                        .add(SCRIPT_FUNCTION_DATA_DECLARED_AT))
                    .cast::<i32>() as i64),
                );
            }
            // Store the parameter names
            if (!(*this.add(AS_C_WRITER_STRIP_DEBUG_INFO).cast::<bool>())) {
                count = array::get_length(func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_NAMES));
                self::as_c_writer_write_encoded_int64(this, (count as i64));
                {
                    let mut n: u32 = (0i32 as u32);
                    while (n < count) {
                        {
                            self::as_c_writer_write_string(
                                this,
                                array::Array::<array::Text>::at(
                                    func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_NAMES),
                                    n,
                                ),
                            );
                        }
                        n = n.wrapping_add(1u32);
                    }
                }
            }
        } else {
            if ((*func.add(AS_C_SCRIPT_FUNCTION_FUNC_TYPE).cast::<i32>() == AS_FUNC_VIRTUAL)
                || (*func.add(AS_C_SCRIPT_FUNCTION_FUNC_TYPE).cast::<i32>() == AS_FUNC_INTERFACE))
            {
                // TODO: Do we really need to store this? It can probably be reconstructed by the reader
                self::as_c_writer_write_encoded_int64(
                    this,
                    (*func.add(AS_C_SCRIPT_FUNCTION_VF_TABLE_IDX).cast::<i32>() as i64),
                );
            } else {
                if (*func.add(AS_C_SCRIPT_FUNCTION_FUNC_TYPE).cast::<i32>() == AS_FUNC_FUNCDEF) {
                    let mut bits_2: i8 = (0i32 as i8);
                    bits_2 = ((bits_2 as i32).wrapping_add(
                        (if super::dispatch::c_script_function_is_shared(func) {
                            1i32
                        } else {
                            0i32
                        }),
                    ) as i8);
                    if (array::Array::<Ptr>::index_of(
                        (*this.add(AS_C_WRITER_MODULE).cast::<Ptr>())
                            .add(AS_C_MODULE_EXTERNAL_TYPES),
                        func.add(AS_C_SCRIPT_FUNCTION_FUNCDEF_TYPE),
                    ) >= 0i32)
                    {
                        bits_2 = ((bits_2 as i32).wrapping_add(2i32) as i8);
                    }
                    self::as_c_writer_write_data(
                        this,
                        (&raw mut bits_2).cast::<u8>(),
                        (1i32 as u32),
                    );
                }
            }
        }
    }
}

// asCWriter::WriteTypeDeclaration
#[unsafe(export_name = "_ZN9asCWriter20WriteTypeDeclarationEP11asCTypeInfoi")]
pub(crate) unsafe extern "C" fn as_c_writer_write_type_declaration(
    this: Ptr,
    mut type_value: Ptr,
    mut phase: i32,
) {
    unsafe {
        if (phase == 1i32) {
            self::as_c_writer_write_string(this, type_value.add(AS_C_TYPE_INFO_NAME));
            self::as_c_writer_write_data(this, type_value.add(AS_C_TYPE_INFO_FLAGS), (4i32 as u32));
            // TODO: Do we really need to store this? The reader should be able to
            // determine the correct size from the object type's flags
            if (((*type_value.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_SCRIPT_OBJECT)
                != 0u32)
                && (*type_value.add(AS_C_TYPE_INFO_SIZE).cast::<i32>() > 0i32))
            {
                // The size for script objects may vary from platform to platform so
                // only store 1 to diferentiate from interfaces that have size 0.
                self::as_c_writer_write_encoded_int64(this, (1i32 as i64));
            } else {
                // Enums, typedefs, and interfaces have fixed sizes independently
                // of platform so it is safe to serialize the size directly.
                self::as_c_writer_write_encoded_int64(
                    this,
                    (*type_value.add(AS_C_TYPE_INFO_SIZE).cast::<i32>() as i64),
                );
            }
            // namespace
            self::as_c_writer_write_string(
                this,
                (*type_value.add(AS_C_TYPE_INFO_NAME_SPACE).cast::<Ptr>())
                    .add(AS_S_NAME_SPACE_NAME),
            );
            // external shared flag
            if ((*type_value.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_SHARED) != 0u32) {
                let mut c: i8 = 32i8;
                if (array::Array::<Ptr>::index_of(
                    (*this.add(AS_C_WRITER_MODULE).cast::<Ptr>()).add(AS_C_MODULE_EXTERNAL_TYPES),
                    (&raw mut type_value).cast::<u8>(),
                ) >= 0i32)
                {
                    c = 101i8;
                }
                self::as_c_writer_write_data(this, (&raw mut c).cast::<u8>(), (1i32 as u32));
            }
        } else {
            if (phase == 2i32) {
                // external shared types doesn't need to save this
                if (((*type_value.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_SHARED) != 0u32)
                    && (array::Array::<Ptr>::index_of(
                        (*this.add(AS_C_WRITER_MODULE).cast::<Ptr>())
                            .add(AS_C_MODULE_EXTERNAL_TYPES),
                        (&raw mut type_value).cast::<u8>(),
                    ) >= 0i32))
                {
                    return;
                }
                if ((*type_value.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_ENUM) != 0u32) {
                    // enumValues[]
                    let mut t: Ptr = super::as_typeinfo::cast_to_enum_type(type_value);
                    let mut size: i32 =
                        (array::get_length(t.add(AS_C_ENUM_TYPE_ENUM_VALUES)) as i32);
                    self::as_c_writer_write_encoded_int64(this, (size as i64));
                    {
                        let mut n: i32 = 0i32;
                        while (n < size) {
                            {
                                self::as_c_writer_write_string(
                                    this,
                                    (*(array::Array::<Ptr>::at(
                                        t.add(AS_C_ENUM_TYPE_ENUM_VALUES),
                                        (n as u32),
                                    ))
                                    .cast::<Ptr>())
                                    .add(AS_S_ENUM_VALUE_NAME),
                                );
                                self::as_c_writer_write_data(
                                    this,
                                    (*(array::Array::<Ptr>::at(
                                        t.add(AS_C_ENUM_TYPE_ENUM_VALUES),
                                        (n as u32),
                                    ))
                                    .cast::<Ptr>())
                                    .add(AS_S_ENUM_VALUE_VALUE),
                                    (4i32 as u32),
                                );
                            }
                            n = n.wrapping_add(1i32);
                        }
                    }
                } else {
                    if ((*type_value.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_TYPEDEF)
                        != 0u32)
                    {
                        let mut td: Ptr = super::as_typeinfo::cast_to_typedef_type(type_value);
                        let mut t_2: u32 =
                            super::as_datatype::token(td.add(AS_C_TYPEDEF_TYPE_ALIAS_FOR_TYPE));
                        self::as_c_writer_write_encoded_int64(this, (t_2 as i64));
                    } else {
                        let mut t_3: Ptr = super::as_typeinfo::cast_to_object_type(type_value);
                        self::as_c_writer_write_type_info(
                            this,
                            *t_3.add(AS_C_OBJECT_TYPE_DERIVED_FROM).cast::<Ptr>(),
                        );
                        // interfaces[] / interfaceVFTOffsets[]
                        // TOOD: Is it really necessary to store the VFTOffsets? Can't the reader calculate those?
                        let mut size_2: i32 =
                            (array::get_length(t_3.add(AS_C_OBJECT_TYPE_INTERFACES)) as i32);
                        self::as_c_writer_write_encoded_int64(this, (size_2 as i64));
                        let mut n_2: u32 = 0u32;

                        {
                            n_2 = (0i32 as u32);
                            while (n_2 < array::get_length(t_3.add(AS_C_OBJECT_TYPE_INTERFACES))) {
                                {
                                    self::as_c_writer_write_type_info(
                                        this,
                                        *(array::Array::<Ptr>::at(
                                            t_3.add(AS_C_OBJECT_TYPE_INTERFACES),
                                            n_2,
                                        ))
                                        .cast::<Ptr>(),
                                    );
                                    self::as_c_writer_write_encoded_int64(
                                        this,
                                        (*(array::Array::<u32>::at(
                                            t_3.add(AS_C_OBJECT_TYPE_INTERFACE_VFT_OFFSETS),
                                            n_2,
                                        ))
                                        .cast::<u32>()
                                            as i64),
                                    );
                                }
                                n_2 = n_2.wrapping_add(1u32);
                            }
                        }
                        // behaviours
                        // TODO: Default behaviours should just be stored as a indicator
                        // to avoid storing the actual function object
                        if ((!super::as_objecttype::as_c_object_type_is_interface(t_3)
                            && (*type_value.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>()
                                != AS_OBJ_TYPEDEF))
                            && (*type_value.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() != AS_OBJ_ENUM))
                        {
                            self::as_c_writer_write_function(
                                this,
                                *(array::Array::<Ptr>::at(
                                    (*this.add(AS_C_WRITER_ENGINE).cast::<Ptr>())
                                        .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                                    (*t_3
                                        .add(AS_C_OBJECT_TYPE_BEH)
                                        .add(AS_S_TYPE_BEHAVIOUR_DESTRUCT)
                                        .cast::<i32>() as u32),
                                ))
                                .cast::<Ptr>(),
                            );
                            size_2 = (array::get_length(
                                t_3.add(AS_C_OBJECT_TYPE_BEH)
                                    .add(AS_S_TYPE_BEHAVIOUR_CONSTRUCTORS),
                            ) as i32);
                            self::as_c_writer_write_encoded_int64(this, (size_2 as i64));
                            {
                                n_2 = (0i32 as u32);
                                while (n_2
                                    < array::get_length(
                                        t_3.add(AS_C_OBJECT_TYPE_BEH)
                                            .add(AS_S_TYPE_BEHAVIOUR_CONSTRUCTORS),
                                    ))
                                {
                                    {
                                        self::as_c_writer_write_function(
                                            this,
                                            *(array::Array::<Ptr>::at(
                                                (*this.add(AS_C_WRITER_ENGINE).cast::<Ptr>())
                                                    .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                                                (*(array::Array::<i32>::at(
                                                    t_3.add(AS_C_OBJECT_TYPE_BEH)
                                                        .add(AS_S_TYPE_BEHAVIOUR_CONSTRUCTORS),
                                                    n_2,
                                                ))
                                                .cast::<i32>()
                                                    as u32),
                                            ))
                                            .cast::<Ptr>(),
                                        );
                                        self::as_c_writer_write_function(
                                            this,
                                            *(array::Array::<Ptr>::at(
                                                (*this.add(AS_C_WRITER_ENGINE).cast::<Ptr>())
                                                    .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                                                (*(array::Array::<i32>::at(
                                                    t_3.add(AS_C_OBJECT_TYPE_BEH)
                                                        .add(AS_S_TYPE_BEHAVIOUR_FACTORIES),
                                                    n_2,
                                                ))
                                                .cast::<i32>()
                                                    as u32),
                                            ))
                                            .cast::<Ptr>(),
                                        );
                                    }
                                    n_2 = n_2.wrapping_add(1u32);
                                }
                            }
                        }
                        // methods[]
                        // TODO: Avoid storing inherited methods in interfaces, as the reader
                        // can add those directly from the base interface
                        size_2 = (array::get_length(t_3.add(AS_C_OBJECT_TYPE_METHODS)) as i32);
                        self::as_c_writer_write_encoded_int64(this, (size_2 as i64));
                        {
                            n_2 = (0i32 as u32);
                            while (n_2 < array::get_length(t_3.add(AS_C_OBJECT_TYPE_METHODS))) {
                                {
                                    self::as_c_writer_write_function(
                                        this,
                                        *(array::Array::<Ptr>::at(
                                            (*this.add(AS_C_WRITER_ENGINE).cast::<Ptr>())
                                                .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                                            (*(array::Array::<i32>::at(
                                                t_3.add(AS_C_OBJECT_TYPE_METHODS),
                                                n_2,
                                            ))
                                            .cast::<i32>()
                                                as u32),
                                        ))
                                        .cast::<Ptr>(),
                                    );
                                }
                                n_2 = n_2.wrapping_add(1u32);
                            }
                        }
                        // virtualFunctionTable[]
                        // TODO: Is it really necessary to store this? Can't it be easily rebuilt by the reader
                        size_2 =
                            (array::get_length(t_3.add(AS_C_OBJECT_TYPE_VIRTUAL_FUNCTION_TABLE))
                                as i32);
                        self::as_c_writer_write_encoded_int64(this, (size_2 as i64));
                        {
                            n_2 = (0i32 as u32);
                            while (n_2 < (size_2 as u32)) {
                                {
                                    self::as_c_writer_write_function(
                                        this,
                                        *(array::Array::<Ptr>::at(
                                            t_3.add(AS_C_OBJECT_TYPE_VIRTUAL_FUNCTION_TABLE),
                                            n_2,
                                        ))
                                        .cast::<Ptr>(),
                                    );
                                }
                                n_2 = n_2.wrapping_add(1u32);
                            }
                        }
                    }
                }
            } else {
                if (phase == 3i32) {
                    // external shared types doesn't need to save this
                    if (((*type_value.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_SHARED)
                        != 0u32)
                        && (array::Array::<Ptr>::index_of(
                            (*this.add(AS_C_WRITER_MODULE).cast::<Ptr>())
                                .add(AS_C_MODULE_EXTERNAL_TYPES),
                            (&raw mut type_value).cast::<u8>(),
                        ) >= 0i32))
                    {
                        return;
                    }
                    // properties[]
                    let mut t_4: Ptr = super::as_typeinfo::cast_to_object_type(type_value);

                    let mut size_3: u32 = array::get_length(t_4.add(AS_C_OBJECT_TYPE_PROPERTIES));
                    self::as_c_writer_write_encoded_int64(this, (size_3 as i64));
                    {
                        let mut n_3: u32 = (0i32 as u32);
                        while (n_3 < array::get_length(t_4.add(AS_C_OBJECT_TYPE_PROPERTIES))) {
                            {
                                self::as_c_writer_write_object_property(
                                    this,
                                    *(array::Array::<Ptr>::at(
                                        t_4.add(AS_C_OBJECT_TYPE_PROPERTIES),
                                        n_3,
                                    ))
                                    .cast::<Ptr>(),
                                );
                            }
                            n_3 = n_3.wrapping_add(1u32);
                        }
                    }
                }
            }
        }
    }
}

// asCWriter::WriteEncodedInt64
#[unsafe(export_name = "_ZN9asCWriter17WriteEncodedInt64El")]
pub(crate) unsafe extern "C" fn as_c_writer_write_encoded_int64(this: Ptr, mut i: i64) {
    unsafe {
        let mut sign_bit: u8 = ((if ((i & (1i32 as i64).wrapping_shl(63i32 as u32)) != 0i64) {
            128i32
        } else {
            0i32
        }) as u8);
        if (sign_bit != 0u8) {
            i = i.wrapping_neg();
        }
        let mut b: u8 = 0u8;
        if (i < (1i32.wrapping_shl(6i32 as u32) as i64)) {
            b = ((sign_bit as i64).wrapping_add(i) as u8);
            self::as_c_writer_write_data(this, (&raw mut b).cast::<u8>(), (1i32 as u32));
        } else {
            if (i < (1i32.wrapping_shl(13i32 as u32) as i64)) {
                b = ((64i32.wrapping_add(sign_bit as i32) as i64)
                    .wrapping_add(i.wrapping_shr(8i32 as u32)) as u8);
                self::as_c_writer_write_data(this, (&raw mut b).cast::<u8>(), (1i32 as u32));
                b = ((i & (255i32 as i64)) as u8);
                self::as_c_writer_write_data(this, (&raw mut b).cast::<u8>(), (1i32 as u32));
            } else {
                if (i < (1i32.wrapping_shl(20i32 as u32) as i64)) {
                    b = ((96i32.wrapping_add(sign_bit as i32) as i64)
                        .wrapping_add(i.wrapping_shr(16i32 as u32)) as u8);
                    self::as_c_writer_write_data(this, (&raw mut b).cast::<u8>(), (1i32 as u32));
                    b = ((i.wrapping_shr(8i32 as u32) & (255i32 as i64)) as u8);
                    self::as_c_writer_write_data(this, (&raw mut b).cast::<u8>(), (1i32 as u32));
                    b = ((i & (255i32 as i64)) as u8);
                    self::as_c_writer_write_data(this, (&raw mut b).cast::<u8>(), (1i32 as u32));
                } else {
                    if (i < (1i32.wrapping_shl(27i32 as u32) as i64)) {
                        b = ((112i32.wrapping_add(sign_bit as i32) as i64)
                            .wrapping_add(i.wrapping_shr(24i32 as u32))
                            as u8);
                        self::as_c_writer_write_data(
                            this,
                            (&raw mut b).cast::<u8>(),
                            (1i32 as u32),
                        );
                        b = ((i.wrapping_shr(16i32 as u32) & (255i32 as i64)) as u8);
                        self::as_c_writer_write_data(
                            this,
                            (&raw mut b).cast::<u8>(),
                            (1i32 as u32),
                        );
                        b = ((i.wrapping_shr(8i32 as u32) & (255i32 as i64)) as u8);
                        self::as_c_writer_write_data(
                            this,
                            (&raw mut b).cast::<u8>(),
                            (1i32 as u32),
                        );
                        b = ((i & (255i32 as i64)) as u8);
                        self::as_c_writer_write_data(
                            this,
                            (&raw mut b).cast::<u8>(),
                            (1i32 as u32),
                        );
                    } else {
                        if (i < (1i32 as i64).wrapping_shl(34i32 as u32)) {
                            b = ((120i32.wrapping_add(sign_bit as i32) as i64)
                                .wrapping_add(i.wrapping_shr(32i32 as u32))
                                as u8);
                            self::as_c_writer_write_data(
                                this,
                                (&raw mut b).cast::<u8>(),
                                (1i32 as u32),
                            );
                            b = ((i.wrapping_shr(24i32 as u32) & (255i32 as i64)) as u8);
                            self::as_c_writer_write_data(
                                this,
                                (&raw mut b).cast::<u8>(),
                                (1i32 as u32),
                            );
                            b = ((i.wrapping_shr(16i32 as u32) & (255i32 as i64)) as u8);
                            self::as_c_writer_write_data(
                                this,
                                (&raw mut b).cast::<u8>(),
                                (1i32 as u32),
                            );
                            b = ((i.wrapping_shr(8i32 as u32) & (255i32 as i64)) as u8);
                            self::as_c_writer_write_data(
                                this,
                                (&raw mut b).cast::<u8>(),
                                (1i32 as u32),
                            );
                            b = ((i & (255i32 as i64)) as u8);
                            self::as_c_writer_write_data(
                                this,
                                (&raw mut b).cast::<u8>(),
                                (1i32 as u32),
                            );
                        } else {
                            if (i < (1i32 as i64).wrapping_shl(41i32 as u32)) {
                                b = ((124i32.wrapping_add(sign_bit as i32) as i64)
                                    .wrapping_add(i.wrapping_shr(40i32 as u32))
                                    as u8);
                                self::as_c_writer_write_data(
                                    this,
                                    (&raw mut b).cast::<u8>(),
                                    (1i32 as u32),
                                );
                                b = ((i.wrapping_shr(32i32 as u32) & (255i32 as i64)) as u8);
                                self::as_c_writer_write_data(
                                    this,
                                    (&raw mut b).cast::<u8>(),
                                    (1i32 as u32),
                                );
                                b = ((i.wrapping_shr(24i32 as u32) & (255i32 as i64)) as u8);
                                self::as_c_writer_write_data(
                                    this,
                                    (&raw mut b).cast::<u8>(),
                                    (1i32 as u32),
                                );
                                b = ((i.wrapping_shr(16i32 as u32) & (255i32 as i64)) as u8);
                                self::as_c_writer_write_data(
                                    this,
                                    (&raw mut b).cast::<u8>(),
                                    (1i32 as u32),
                                );
                                b = ((i.wrapping_shr(8i32 as u32) & (255i32 as i64)) as u8);
                                self::as_c_writer_write_data(
                                    this,
                                    (&raw mut b).cast::<u8>(),
                                    (1i32 as u32),
                                );
                                b = ((i & (255i32 as i64)) as u8);
                                self::as_c_writer_write_data(
                                    this,
                                    (&raw mut b).cast::<u8>(),
                                    (1i32 as u32),
                                );
                            } else {
                                if (i < (1i32 as i64).wrapping_shl(48i32 as u32)) {
                                    b = ((126i32.wrapping_add(sign_bit as i32) as i64)
                                        .wrapping_add(i.wrapping_shr(48i32 as u32))
                                        as u8);
                                    self::as_c_writer_write_data(
                                        this,
                                        (&raw mut b).cast::<u8>(),
                                        (1i32 as u32),
                                    );
                                    b = ((i.wrapping_shr(40i32 as u32) & (255i32 as i64)) as u8);
                                    self::as_c_writer_write_data(
                                        this,
                                        (&raw mut b).cast::<u8>(),
                                        (1i32 as u32),
                                    );
                                    b = ((i.wrapping_shr(32i32 as u32) & (255i32 as i64)) as u8);
                                    self::as_c_writer_write_data(
                                        this,
                                        (&raw mut b).cast::<u8>(),
                                        (1i32 as u32),
                                    );
                                    b = ((i.wrapping_shr(24i32 as u32) & (255i32 as i64)) as u8);
                                    self::as_c_writer_write_data(
                                        this,
                                        (&raw mut b).cast::<u8>(),
                                        (1i32 as u32),
                                    );
                                    b = ((i.wrapping_shr(16i32 as u32) & (255i32 as i64)) as u8);
                                    self::as_c_writer_write_data(
                                        this,
                                        (&raw mut b).cast::<u8>(),
                                        (1i32 as u32),
                                    );
                                    b = ((i.wrapping_shr(8i32 as u32) & (255i32 as i64)) as u8);
                                    self::as_c_writer_write_data(
                                        this,
                                        (&raw mut b).cast::<u8>(),
                                        (1i32 as u32),
                                    );
                                    b = ((i & (255i32 as i64)) as u8);
                                    self::as_c_writer_write_data(
                                        this,
                                        (&raw mut b).cast::<u8>(),
                                        (1i32 as u32),
                                    );
                                } else {
                                    b = (127i32.wrapping_add(sign_bit as i32) as u8);
                                    self::as_c_writer_write_data(
                                        this,
                                        (&raw mut b).cast::<u8>(),
                                        (1i32 as u32),
                                    );
                                    b = ((i.wrapping_shr(56i32 as u32) & (255i32 as i64)) as u8);
                                    self::as_c_writer_write_data(
                                        this,
                                        (&raw mut b).cast::<u8>(),
                                        (1i32 as u32),
                                    );
                                    b = ((i.wrapping_shr(48i32 as u32) & (255i32 as i64)) as u8);
                                    self::as_c_writer_write_data(
                                        this,
                                        (&raw mut b).cast::<u8>(),
                                        (1i32 as u32),
                                    );
                                    b = ((i.wrapping_shr(40i32 as u32) & (255i32 as i64)) as u8);
                                    self::as_c_writer_write_data(
                                        this,
                                        (&raw mut b).cast::<u8>(),
                                        (1i32 as u32),
                                    );
                                    b = ((i.wrapping_shr(32i32 as u32) & (255i32 as i64)) as u8);
                                    self::as_c_writer_write_data(
                                        this,
                                        (&raw mut b).cast::<u8>(),
                                        (1i32 as u32),
                                    );
                                    b = ((i.wrapping_shr(24i32 as u32) & (255i32 as i64)) as u8);
                                    self::as_c_writer_write_data(
                                        this,
                                        (&raw mut b).cast::<u8>(),
                                        (1i32 as u32),
                                    );
                                    b = ((i.wrapping_shr(16i32 as u32) & (255i32 as i64)) as u8);
                                    self::as_c_writer_write_data(
                                        this,
                                        (&raw mut b).cast::<u8>(),
                                        (1i32 as u32),
                                    );
                                    b = ((i.wrapping_shr(8i32 as u32) & (255i32 as i64)) as u8);
                                    self::as_c_writer_write_data(
                                        this,
                                        (&raw mut b).cast::<u8>(),
                                        (1i32 as u32),
                                    );
                                    b = ((i & (255i32 as i64)) as u8);
                                    self::as_c_writer_write_data(
                                        this,
                                        (&raw mut b).cast::<u8>(),
                                        (1i32 as u32),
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

// asCWriter::WriteString
#[unsafe(export_name = "_ZN9asCWriter11WriteStringEP9asCString")]
pub(crate) unsafe extern "C" fn as_c_writer_write_string(this: Ptr, mut str_value: Ptr) {
    unsafe {
        // First check if the string hasn't been saved already
        let mut cursor: Ptr = null_mut::<u8>();
        if (super::map::Map::<super::map::Text, i32>::find(
            this.add(AS_C_WRITER_STRING_TO_ID_MAP),
            (&raw mut cursor).cast::<u8>(),
            str_value,
        )) {
            // Save a reference to the existing string
            // The lowest bit is set to 1 to indicate a reference
            self::as_c_writer_write_encoded_int64(
                this,
                (((*cursor.add(AS_S_MAP_NODE_VALUE_2).cast::<i32>()).wrapping_mul(2i32))
                    .wrapping_add(1i32) as i64),
            );
            return;
        }
        // Save a new string
        // The lowest bit is set to 0 to indicate a new string
        let mut len: u32 = (super::as_string::length(str_value) as u32);
        self::as_c_writer_write_encoded_int64(this, (len.wrapping_mul(2i32 as u32) as i64));
        if (len > (0i32 as u32)) {
            super::dispatch::i_binary_stream_write(
                *this.add(AS_C_WRITER_STREAM).cast::<Ptr>(),
                super::as_string::address(str_value),
                len,
            );
            {
                let place = this.add(AS_C_WRITER_BYTES_WRITTEN);
                *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(len);
            };
            array::Array::<array::Text>::push_last(this.add(AS_C_WRITER_SAVED_STRINGS), str_value);
            {
                let mut tmp = std::pin::pin!(Storage::<4>::new(None));
                super::map::Map::<super::map::Text, i32>::insert(
                    this.add(AS_C_WRITER_STRING_TO_ID_MAP),
                    str_value,
                    tmp.put(
                        (array::get_length(this.add(AS_C_WRITER_SAVED_STRINGS)) as i32)
                            .wrapping_sub(1i32),
                    ),
                );
            }
        }
    }
}

// asCWriter::WriteGlobalProperty
#[unsafe(export_name = "_ZN9asCWriter19WriteGlobalPropertyEP17asCGlobalProperty")]
pub(crate) unsafe extern "C" fn as_c_writer_write_global_property(this: Ptr, mut prop: Ptr) {
    unsafe {
        // TODO: We might be able to avoid storing the name and type of the global
        // properties twice if we merge this with the WriteUsedGlobalProperties.
        self::as_c_writer_write_string(this, prop.add(AS_C_GLOBAL_PROPERTY_NAME));
        self::as_c_writer_write_string(
            this,
            (*prop.add(AS_C_GLOBAL_PROPERTY_NAME_SPACE).cast::<Ptr>()).add(AS_S_NAME_SPACE_NAME),
        );
        self::as_c_writer_write_data_type(this, prop.add(AS_C_GLOBAL_PROPERTY_TYPE));
        // Store the initialization function
        self::as_c_writer_write_function(
            this,
            super::as_globalproperty::as_c_global_property_get_init_func(prop),
        );
    }
}

// asCWriter::WriteObjectProperty
#[unsafe(export_name = "_ZN9asCWriter19WriteObjectPropertyEP17asCObjectProperty")]
pub(crate) unsafe extern "C" fn as_c_writer_write_object_property(this: Ptr, mut prop: Ptr) {
    unsafe {
        self::as_c_writer_write_string(this, prop.add(AS_C_OBJECT_PROPERTY_NAME));
        self::as_c_writer_write_data_type(this, prop.add(AS_C_OBJECT_PROPERTY_TYPE));
        let mut flags: i32 = 0i32;
        if (*prop.add(AS_C_OBJECT_PROPERTY_IS_PRIVATE).cast::<bool>()) {
            flags = (flags | 1i32);
        }
        if (*prop.add(AS_C_OBJECT_PROPERTY_IS_PROTECTED).cast::<bool>()) {
            flags = (flags | 2i32);
        }
        if (*prop.add(AS_C_OBJECT_PROPERTY_IS_INHERITED).cast::<bool>()) {
            flags = (flags | 4i32);
        }
        self::as_c_writer_write_encoded_int64(this, (flags as i64));
    }
}

// asCWriter::WriteDataType
#[unsafe(export_name = "_ZN9asCWriter13WriteDataTypeEPK11asCDataType")]
pub(crate) unsafe extern "C" fn as_c_writer_write_data_type(this: Ptr, mut dt: Ptr) {
    unsafe {
        // First check if the datatype has already been saved
        {
            let mut n: u32 = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_WRITER_SAVED_DATA_TYPES))) {
                {
                    if (super::as_datatype::as_c_data_type_equal(
                        dt,
                        array::Array::<array::DataType>::at(
                            this.add(AS_C_WRITER_SAVED_DATA_TYPES),
                            n,
                        ),
                    )) {
                        self::as_c_writer_write_encoded_int64(
                            this,
                            (n.wrapping_add(1i32 as u32) as i64),
                        );
                        return;
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        // Indicate a new type with a null byte
        let mut c: u32 = (0i32 as u32);
        self::as_c_writer_write_encoded_int64(this, (c as i64));
        // Save the new datatype
        array::Array::<array::DataType>::push_last(this.add(AS_C_WRITER_SAVED_DATA_TYPES), dt);
        let mut t: i32 = (super::as_datatype::token(dt) as i32);
        self::as_c_writer_write_encoded_int64(this, (t as i64));
        if (t == (TT_IDENTIFIER as i32)) {
            self::as_c_writer_write_type_info(this, super::as_datatype::info(dt));
        }
        // Endianess safe bitmask
        let mut bits: i8 = (0i32 as i8);
        bits = (((bits as i32)
            | (super::as_datatype::object_handle(dt) as i32).wrapping_shl(0i32 as u32))
            as i8);
        bits = (((bits as i32)
            | (super::as_datatype::as_c_data_type_is_handle_to_const(dt) as i32)
                .wrapping_shl(1i32 as u32)) as i8);
        bits = (((bits as i32)
            | (super::as_datatype::reference(dt) as i32).wrapping_shl(2i32 as u32))
            as i8);
        bits = (((bits as i32)
            | (super::as_datatype::as_c_data_type_is_read_only(dt) as i32)
                .wrapping_shl(3i32 as u32)) as i8);
        self::as_c_writer_write_data(this, (&raw mut bits).cast::<u8>(), (1i32 as u32));
    }
}

// asCWriter::WriteTypeInfo
#[unsafe(export_name = "_ZN9asCWriter13WriteTypeInfoEP11asCTypeInfo")]
pub(crate) unsafe extern "C" fn as_c_writer_write_type_info(this: Ptr, mut ti: Ptr) {
    unsafe {
        let mut ch: i8 = 0i8;
        if (!ti.is_null()) {
            // Check for template instances/specializations
            let mut ot: Ptr = super::as_typeinfo::cast_to_object_type(ti);
            if (!ot.is_null()
                && (array::get_length(ot.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES)) != 0u32))
            {
                // Check for list pattern type or template type
                if ((*ot.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_LIST_PATTERN) != 0u32) {
                    ch = 108i8;
                    self::as_c_writer_write_data(this, (&raw mut ch).cast::<u8>(), (1i32 as u32));
                    self::as_c_writer_write_type_info(
                        this,
                        super::as_datatype::info(array::Array::<array::DataType>::at(
                            ot.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES),
                            (0i32 as u32),
                        )),
                    );
                } else {
                    ch = 97i8;
                    self::as_c_writer_write_data(this, (&raw mut ch).cast::<u8>(), (1i32 as u32));
                    self::as_c_writer_write_string(this, ot.add(AS_C_TYPE_INFO_NAME));
                    self::as_c_writer_write_string(
                        this,
                        (*ot.add(AS_C_TYPE_INFO_NAME_SPACE).cast::<Ptr>())
                            .add(AS_S_NAME_SPACE_NAME),
                    );
                    self::as_c_writer_write_encoded_int64(
                        this,
                        (array::get_length(ot.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES)) as i64),
                    );
                    {
                        let mut n: u32 = (0i32 as u32);
                        while (n < array::get_length(ot.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES))) {
                            {
                                if (!(super::as_datatype::as_c_data_type_is_primitive(
                                    array::Array::<array::DataType>::at(
                                        ot.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES),
                                        n,
                                    ),
                                )) || super::as_datatype::as_c_data_type_is_enum_type(
                                    array::Array::<array::DataType>::at(
                                        ot.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES),
                                        n,
                                    ),
                                )) {
                                    ch = 115i8;
                                    self::as_c_writer_write_data(
                                        this,
                                        (&raw mut ch).cast::<u8>(),
                                        (1i32 as u32),
                                    );
                                    self::as_c_writer_write_data_type(
                                        this,
                                        array::Array::<array::DataType>::at(
                                            ot.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES),
                                            n,
                                        ),
                                    );
                                } else {
                                    ch = 116i8;
                                    self::as_c_writer_write_data(
                                        this,
                                        (&raw mut ch).cast::<u8>(),
                                        (1i32 as u32),
                                    );
                                    let mut t: u32 = super::as_datatype::token(array::Array::<
                                        array::DataType,
                                    >::at(
                                        ot.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES),
                                        n,
                                    ));
                                    self::as_c_writer_write_encoded_int64(this, (t as i64));
                                }
                            }
                            n = n.wrapping_add(1u32);
                        }
                    }
                }
            } else {
                if ((*ti.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_TEMPLATE_SUBTYPE) != 0u32)
                {
                    ch = 115i8;
                    self::as_c_writer_write_data(this, (&raw mut ch).cast::<u8>(), (1i32 as u32));
                    self::as_c_writer_write_string(this, ti.add(AS_C_TYPE_INFO_NAME));
                } else {
                    if super::dispatch::c_type_info_get_parent_type(ti).is_null() {
                        ch = 111i8;
                        self::as_c_writer_write_data(
                            this,
                            (&raw mut ch).cast::<u8>(),
                            (1i32 as u32),
                        );
                        self::as_c_writer_write_string(this, ti.add(AS_C_TYPE_INFO_NAME));
                        self::as_c_writer_write_string(
                            this,
                            (*ti.add(AS_C_TYPE_INFO_NAME_SPACE).cast::<Ptr>())
                                .add(AS_S_NAME_SPACE_NAME),
                        );
                    } else {
                        ch = 99i8;
                        self::as_c_writer_write_data(
                            this,
                            (&raw mut ch).cast::<u8>(),
                            (1i32 as u32),
                        );
                        self::as_c_writer_write_string(this, ti.add(AS_C_TYPE_INFO_NAME));
                        self::as_c_writer_write_type_info(
                            this,
                            *super::as_typeinfo::cast_to_funcdef_type(ti)
                                .add(AS_C_FUNCDEF_TYPE_PARENT_CLASS)
                                .cast::<Ptr>(),
                        );
                    }
                }
            }
        } else {
            ch = 0i8;
            self::as_c_writer_write_data(this, (&raw mut ch).cast::<u8>(), (1i32 as u32));
        }
    }
}

// asCWriter::CalculateAdjustmentByPos
#[unsafe(export_name = "_ZN9asCWriter24CalculateAdjustmentByPosEP17asCScriptFunction")]
pub(crate) unsafe extern "C" fn as_c_writer_calculate_adjustment_by_pos(this: Ptr, mut func: Ptr) {
    unsafe {
        // Adjust the offset of all negative variables (parameters) so all pointers will have a size of 1 dword
        let mut n: u32 = 0u32;
        let mut adjustments_storage =
            std::pin::pin!(Storage::<32>::new(Some(array::Array::<i32>::destroy)));
        let adjustments = adjustments_storage.create(|dst| {
            array::init(dst);
        });
        let mut offset: u32 = (0i32 as u32);
        if (!(*func.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>()).is_null()) {
            {
                let mut tmp = std::pin::pin!(Storage::<4>::new(None));
                array::Array::<i32>::push_last(adjustments, tmp.put(offset as i32));
            }
            {
                let mut tmp_2 = std::pin::pin!(Storage::<4>::new(None));
                array::Array::<i32>::push_last(adjustments, tmp_2.put(1i32.wrapping_sub(2i32)));
            }
            offset = offset.wrapping_add(2i32 as u32);
        }
        if super::as_scriptfunction::as_c_script_function_does_return_on_stack(func) {
            {
                let mut tmp_3 = std::pin::pin!(Storage::<4>::new(None));
                array::Array::<i32>::push_last(adjustments, tmp_3.put(offset as i32));
            }
            {
                let mut tmp_4 = std::pin::pin!(Storage::<4>::new(None));
                array::Array::<i32>::push_last(adjustments, tmp_4.put(1i32.wrapping_sub(2i32)));
            }
            offset = offset.wrapping_add(2i32 as u32);
        }
        {
            n = (0i32 as u32);
            while (n < array::get_length(func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES))) {
                {
                    if (!(super::as_datatype::as_c_data_type_is_primitive(array::Array::<
                        array::DataType,
                    >::at(
                        func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                        n,
                    ))) || super::as_datatype::reference(array::Array::<array::DataType>::at(
                        func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                        n,
                    ))) {
                        {
                            let mut tmp_5 = std::pin::pin!(Storage::<4>::new(None));
                            array::Array::<i32>::push_last(adjustments, tmp_5.put(offset as i32));
                        }
                        {
                            let mut tmp_6 = std::pin::pin!(Storage::<4>::new(None));
                            array::Array::<i32>::push_last(
                                adjustments,
                                tmp_6.put(1i32.wrapping_sub(2i32)),
                            );
                        }
                        offset = offset.wrapping_add(2i32 as u32);
                    } else {
                        offset = offset.wrapping_add(
                            (super::as_datatype::as_c_data_type_get_size_on_stack_d_words(
                                array::Array::<array::DataType>::at(
                                    func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                                    n,
                                ),
                            ) as u32),
                        );
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        // Build look-up table with the adjustments for each stack position
        array::Array::<i32>::set_length(this.add(AS_C_WRITER_ADJUST_NEGATIVE_STACK_BY_POS), offset);
        super::records::fill(
            array::address_of(this.add(AS_C_WRITER_ADJUST_NEGATIVE_STACK_BY_POS)),
            0i32,
            (array::get_length(this.add(AS_C_WRITER_ADJUST_NEGATIVE_STACK_BY_POS)) as u64)
                .wrapping_mul(4u64),
        );
        {
            n = (0i32 as u32);
            while (n < array::get_length(adjustments)) {
                {
                    let mut pos: i32 = *array::Array::<i32>::at(adjustments, n).cast::<i32>();
                    let mut adjust: i32 =
                        *(array::Array::<i32>::at(adjustments, n.wrapping_add(1i32 as u32)))
                            .cast::<i32>();
                    {
                        let mut i: u32 = (pos.wrapping_add(1i32) as u32);
                        while (i < array::get_length(
                            this.add(AS_C_WRITER_ADJUST_NEGATIVE_STACK_BY_POS),
                        )) {
                            {
                                {
                                    let place = array::Array::<i32>::at(
                                        this.add(AS_C_WRITER_ADJUST_NEGATIVE_STACK_BY_POS),
                                        i,
                                    );
                                    *place.cast::<i32>() =
                                        (*place.cast::<i32>()).wrapping_add(adjust);
                                };
                            }
                            i = i.wrapping_add(1u32);
                        }
                    }
                }
                n = n.wrapping_add(2i32 as u32);
            }
        }
        // Adjust the offset of all positive variables so that all object types and handles have a size of 1 dword
        // This is similar to how the adjustment is done in the asCReader::TranslateFunction, only the reverse
        array::Array::<i32>::set_length(adjustments, (0i32 as u32));
        {
            n = (0i32 as u32);
            while (n < array::get_length(
                (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                    .add(SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_TYPES),
            )) {
                {
                    // Determine the size the variable currently occupies on the stack
                    let mut size: i32 = 2i32;
                    // objVariableTypes is null if the variable type is a null pointer
                    if ((!(*(array::Array::<Ptr>::at(
                        (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                            .add(SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_TYPES),
                        n,
                    ))
                    .cast::<Ptr>())
                    .is_null()
                        && ((super::dispatch::c_type_info_get_flags(
                            *(array::Array::<Ptr>::at(
                                (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                                    .add(SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_TYPES),
                                n,
                            ))
                            .cast::<Ptr>(),
                        ) & AS_OBJ_VALUE)
                            != 0u32))
                        && (n
                            >= *((*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                                .add(SCRIPT_FUNCTION_DATA_OBJ_VARIABLES_ON_HEAP))
                            .cast::<u32>()))
                    {
                        size = (super::dispatch::c_type_info_get_size(
                            *(array::Array::<Ptr>::at(
                                (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                                    .add(SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_TYPES),
                                n,
                            ))
                            .cast::<Ptr>(),
                        ) as i32);
                        if (size < 4i32) {
                            size = 1i32;
                        } else {
                            size = size.wrapping_div(4i32);
                        }
                    }
                    // If larger than 1 dword, adjust the offsets accordingly
                    if (size > 1i32) {
                        // How much needs to be adjusted?
                        array::Array::<i32>::push_last(
                            adjustments,
                            array::Array::<i32>::at(
                                (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                                    .add(SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_POS),
                                n,
                            ),
                        );
                        {
                            let mut tmp_7 = std::pin::pin!(Storage::<4>::new(None));
                            array::Array::<i32>::push_last(
                                adjustments,
                                tmp_7.put(size.wrapping_sub(1i32).wrapping_neg()),
                            );
                        }
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        // Build look-up table with the adjustments for each stack position
        array::Array::<i32>::set_length(
            this.add(AS_C_WRITER_ADJUST_STACK_BY_POS),
            (*((*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                .add(SCRIPT_FUNCTION_DATA_STACK_NEEDED))
            .cast::<i32>() as u32),
        );
        super::records::fill(
            array::address_of(this.add(AS_C_WRITER_ADJUST_STACK_BY_POS)),
            0i32,
            (array::get_length(this.add(AS_C_WRITER_ADJUST_STACK_BY_POS)) as u64)
                .wrapping_mul(4u64),
        );
        {
            n = (0i32 as u32);
            while (n < array::get_length(adjustments)) {
                {
                    let mut pos_2: i32 = *array::Array::<i32>::at(adjustments, n).cast::<i32>();
                    let mut adjust_2: i32 =
                        *(array::Array::<i32>::at(adjustments, n.wrapping_add(1i32 as u32)))
                            .cast::<i32>();
                    {
                        let mut i_2: u32 = (pos_2 as u32);
                        while (i_2 < array::get_length(this.add(AS_C_WRITER_ADJUST_STACK_BY_POS))) {
                            {
                                {
                                    let place = array::Array::<i32>::at(
                                        this.add(AS_C_WRITER_ADJUST_STACK_BY_POS),
                                        i_2,
                                    );
                                    *place.cast::<i32>() =
                                        (*place.cast::<i32>()).wrapping_add(adjust_2);
                                };
                            }
                            i_2 = i_2.wrapping_add(1u32);
                        }
                    }
                }
                n = n.wrapping_add(2i32 as u32);
            }
        }
        // Compute the sequence number of each bytecode instruction in order to update the jump offsets
        let mut length: u32 = array::get_length(
            (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                .add(SCRIPT_FUNCTION_DATA_BYTE_CODE),
        );
        let mut bc: Ptr = array::address_of(
            (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                .add(SCRIPT_FUNCTION_DATA_BYTE_CODE),
        );
        array::Array::<i32>::set_length(this.add(AS_C_WRITER_BYTECODE_NBR_BY_POS), length);
        let mut num: u32 = 0u32;
        {
            {
                {
                    offset = (0i32 as u32);
                    offset
                };
                {
                    num = (0i32 as u32);
                    num
                }
            };
            while (offset < length) {
                *(array::Array::<i32>::at(this.add(AS_C_WRITER_BYTECODE_NBR_BY_POS), offset))
                    .cast::<i32>() = (num as i32);
                offset = offset.wrapping_add(
                    (forms::layout(
                        *(bc.wrapping_offset((offset as isize) * 4)).cast::<u8>() as usize
                    )
                    .words as u32),
                );
                num = num.wrapping_add(1u32);
            }
        }
    }
}

// asCWriter::AdjustStackPosition
#[unsafe(export_name = "_ZN9asCWriter19AdjustStackPositionEi")]
pub(crate) unsafe extern "C" fn as_c_writer_adjust_stack_position(this: Ptr, mut pos: i32) -> i32 {
    unsafe {
        if (pos >= (array::get_length(this.add(AS_C_WRITER_ADJUST_STACK_BY_POS)) as i32)) {
            // This happens for example if the function only have temporary variables
            // The adjustByPos can also be empty if the function doesn't have any variables at all, but receive a handle by parameter
            if (array::get_length(this.add(AS_C_WRITER_ADJUST_STACK_BY_POS)) > (0i32 as u32)) {
                pos = pos.wrapping_add(
                    *(array::Array::<i32>::at(
                        this.add(AS_C_WRITER_ADJUST_STACK_BY_POS),
                        (array::get_length(this.add(AS_C_WRITER_ADJUST_STACK_BY_POS)))
                            .wrapping_sub(1i32 as u32),
                    ))
                    .cast::<i32>(),
                );
            }
        } else {
            if (pos >= 0i32) {
                pos = pos.wrapping_add(
                    *(array::Array::<i32>::at(
                        this.add(AS_C_WRITER_ADJUST_STACK_BY_POS),
                        (pos as u32),
                    ))
                    .cast::<i32>(),
                );
            } else {
                pos = pos.wrapping_sub(
                    ((*(array::Array::<i32>::at(
                        this.add(AS_C_WRITER_ADJUST_NEGATIVE_STACK_BY_POS),
                        (pos.wrapping_neg() as u32),
                    ))
                    .cast::<i32>() as i16) as i32),
                );
            }
        }
        pos
    }
}

// asCWriter::AdjustGetOffset
#[unsafe(export_name = "_ZN9asCWriter15AdjustGetOffsetEiP17asCScriptFunctionj")]
pub(crate) unsafe extern "C" fn as_c_writer_adjust_get_offset(
    this: Ptr,
    mut offset: i32,
    mut func: Ptr,
    mut program_pos: u32,
) -> i32 {
    unsafe {
        // Get offset 0 doesn't need adjustment
        if (offset == 0i32) {
            return 0i32;
        }
        let mut bc_alloc: bool = false;
        // Find out which function that will be called
        let mut called_func: Ptr = null_mut::<u8>();
        let mut stack_delta: i32 = 0i32;
        {
            let mut n: u32 = program_pos;
            'cycle_1: while (n < array::get_length(
                (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                    .add(SCRIPT_FUNCTION_DATA_BYTE_CODE),
            )) {
                let mut bc: u8 = *(array::Array::<u32>::at(
                    (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                        .add(SCRIPT_FUNCTION_DATA_BYTE_CODE),
                    n,
                ))
                .cast::<u8>();
                if (((((bc as i32) == (AS_BC_CALL as i32))
                    || ((bc as i32) == (AS_BC_CALLSYS as i32)))
                    || ((bc as i32) == (AS_BC_THISCALL1 as i32)))
                    || ((bc as i32) == (AS_BC_CALLINTF as i32)))
                {
                    // Find the function from the function id in bytecode
                    let mut func_id: i32 = *((array::Array::<u32>::at(
                        (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                            .add(SCRIPT_FUNCTION_DATA_BYTE_CODE),
                        n,
                    ))
                    .wrapping_offset((1i32 as isize) * 4))
                    .cast::<i32>();
                    called_func = *(array::Array::<Ptr>::at(
                        (*this.add(AS_C_WRITER_ENGINE).cast::<Ptr>())
                            .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                        (func_id as u32),
                    ))
                    .cast::<Ptr>();
                    break 'cycle_1;
                } else {
                    if ((bc as i32) == (AS_BC_ALLOC as i32)) {
                        // The alloc instruction doesn't take the object pointer on the stack,
                        // as the memory will be allocated by the instruction itself
                        bc_alloc = true;
                        // Find the function from the function id in the bytecode
                        let mut func_id_2: i32 = *((array::Array::<u32>::at(
                            (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                                .add(SCRIPT_FUNCTION_DATA_BYTE_CODE),
                            n.wrapping_add(2i32 as u32),
                        ))
                        .wrapping_offset((1i32 as isize) * 4))
                        .cast::<i32>();
                        called_func = *(array::Array::<Ptr>::at(
                            (*this.add(AS_C_WRITER_ENGINE).cast::<Ptr>())
                                .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                            (func_id_2 as u32),
                        ))
                        .cast::<Ptr>();
                        break 'cycle_1;
                    } else {
                        if ((bc as i32) == (AS_BC_CALLBND as i32)) {
                            // Find the function from the engine's bind array
                            let mut func_id_3: i32 = *((array::Array::<u32>::at(
                                (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                                    .add(SCRIPT_FUNCTION_DATA_BYTE_CODE),
                                n,
                            ))
                            .wrapping_offset((1i32 as isize) * 4))
                            .cast::<i32>();
                            called_func = *((*(array::Array::<Ptr>::at(
                                (*this.add(AS_C_WRITER_ENGINE).cast::<Ptr>())
                                    .add(AS_C_SCRIPT_ENGINE_IMPORTED_FUNCTIONS),
                                ((func_id_3 & !1073741824i32) as u32),
                            ))
                            .cast::<Ptr>())
                            .add(S_BIND_INFO_IMPORTED_FUNCTION_SIGNATURE))
                            .cast::<Ptr>();
                            break 'cycle_1;
                        } else {
                            if ((bc as i32) == (AS_BC_CALL_PTR as i32)) {
                                let mut var: i32 = (*((array::Array::<u32>::at(
                                    (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                                        .add(SCRIPT_FUNCTION_DATA_BYTE_CODE),
                                    n,
                                ))
                                .wrapping_offset((1i32 as isize) * 2))
                                .cast::<i16>()
                                    as i32);
                                let mut v: u32 = 0u32;
                                // Find the funcdef from the local variable
                                {
                                    v = (0i32 as u32);
                                    'cycle_2: while (v < array::get_length(
                                        (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                                            .add(SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_POS),
                                    )) {
                                        {
                                            if (*(array::Array::<i32>::at(
                                                (*func
                                                    .add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA)
                                                    .cast::<Ptr>())
                                                .add(SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_POS),
                                                v,
                                            ))
                                            .cast::<i32>()
                                                == var)
                                            {
                                                called_func = *((super::as_typeinfo::cast_to_funcdef_type(
                                                    *(array::Array::<Ptr>::at(
                                                        (*func
                                                            .add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA)
                                                            .cast::<Ptr>())
                                                        .add(
                                                            SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_TYPES,
                                                        ),
                                                        v,
                                                    ))
                                                    .cast::<Ptr>(),
                                                ))
                                                .add(AS_C_FUNCDEF_TYPE_FUNCDEF))
                                                .cast::<Ptr>();
                                                break 'cycle_2;
                                            }
                                        }
                                        v = v.wrapping_add(1u32);
                                    }
                                }
                                if called_func.is_null() {
                                    // Look in parameters
                                    let mut param_pos: i32 = 0i32;
                                    if (!(*func
                                        .add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE)
                                        .cast::<Ptr>())
                                    .is_null())
                                    {
                                        param_pos = param_pos.wrapping_sub(2i32);
                                    }
                                    if super::as_scriptfunction::as_c_script_function_does_return_on_stack(func) {
                                        param_pos = param_pos.wrapping_sub(2i32);
                                    }
                                    {
                                        v = (0i32 as u32);
                                        'cycle_3: while (v < array::get_length(
                                            func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                                        )) {
                                            {
                                                if (var == param_pos) {
                                                    called_func = *((super::as_typeinfo::cast_to_funcdef_type(super::as_datatype::info(array::Array::<array::DataType>::at(
                                                        func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                                                        v,
                                                    ))))
                                                    .add(AS_C_FUNCDEF_TYPE_FUNCDEF))
                                                    .cast::<Ptr>();
                                                    break 'cycle_3;
                                                }
                                                param_pos = param_pos.wrapping_sub(super::as_datatype::as_c_data_type_get_size_on_stack_d_words(array::Array::<array::DataType>::at(
                                                    func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                                                    v,
                                                )));
                                            }
                                            v = v.wrapping_add(1u32);
                                        }
                                    }
                                }
                                break 'cycle_1;
                            } else {
                                if (((bc as i32) == (AS_BC_REFCPY as i32))
                                    || ((bc as i32) == (AS_BC_COPY as i32)))
                                {
                                    return offset.wrapping_add(1i32.wrapping_sub(2i32));
                                }
                            }
                        }
                    }
                }
                // Keep track of the stack size between the
                // instruction that needs to be adjusted and the call
                stack_delta = stack_delta.wrapping_add(forms::layout(bc as usize).stack_delta);
                n = n.wrapping_add(forms::layout(bc as usize).words as u32);
            }
        }

        // Count the number of pointers pushed on the stack above the
        // current offset, and then adjust the offset accordingly
        let mut num_ptrs: u32 = (0i32 as u32);
        let mut curr_offset: i32 = stack_delta.wrapping_neg();
        if (((offset > curr_offset)
            && !super::dispatch::c_script_function_get_object_type(called_func).is_null())
            && !bc_alloc)
        {
            curr_offset = curr_offset.wrapping_add(2i32);
            if (curr_offset > 0i32) {
                num_ptrs = num_ptrs.wrapping_add(1u32);
            }
        }
        if ((offset > curr_offset)
            && super::as_scriptfunction::as_c_script_function_does_return_on_stack(called_func))
        {
            curr_offset = curr_offset.wrapping_add(2i32);
            if (curr_offset > 0i32) {
                num_ptrs = num_ptrs.wrapping_add(1u32);
            }
        }
        {
            let mut p: u32 = (0i32 as u32);
            'cycle_4: while (p < array::get_length(
                called_func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
            )) {
                {
                    if (offset <= curr_offset) {
                        break 'cycle_4;
                    }
                    if (!(super::as_datatype::as_c_data_type_is_primitive(array::Array::<
                        array::DataType,
                    >::at(
                        called_func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                        p,
                    ))) || super::as_datatype::reference(array::Array::<array::DataType>::at(
                        called_func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                        p,
                    ))) {
                        // objects and references are passed by pointer
                        curr_offset = curr_offset.wrapping_add(2i32);
                        if (curr_offset > 0i32) {
                            num_ptrs = num_ptrs.wrapping_add(1u32);
                        }
                        // The variable arg ? has an additional 32bit int with the typeid
                        if (super::as_datatype::any_type(array::Array::<array::DataType>::at(
                            called_func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                            p,
                        ))) {
                            curr_offset = curr_offset.wrapping_add(1i32);
                        }
                    } else {
                        curr_offset = curr_offset.wrapping_add(
                            super::as_datatype::as_c_data_type_get_size_on_stack_d_words(
                                array::Array::<array::DataType>::at(
                                    called_func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                                    p,
                                ),
                            ),
                        );
                    }
                }
                p = p.wrapping_add(1u32);
            }
        }

        ((offset as u32).wrapping_add(num_ptrs.wrapping_mul(1i32.wrapping_sub(2i32) as u32)) as i32)
    }
}

// asCWriter::WriteByteCode
#[unsafe(export_name = "_ZN9asCWriter13WriteByteCodeEP17asCScriptFunction")]
pub(crate) unsafe extern "C" fn as_c_writer_write_byte_code(this: Ptr, mut func: Ptr) {
    unsafe {
        // Composite fields are encoded as a pair of instructions. Keep
        // the pending half on this stack so nested and concurrent saves
        // cannot consume each other's state.
        let mut composite = false;
        let mut bc: Ptr = array::address_of(
            (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                .add(SCRIPT_FUNCTION_DATA_BYTE_CODE),
        );
        let mut length: u64 = (array::get_length(
            (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                .add(SCRIPT_FUNCTION_DATA_BYTE_CODE),
        ) as u64);
        // The length cannot be stored, because it is platform dependent,
        // instead we store the number of instructions
        let mut count: u32 = ((*(array::Array::<i32>::at(
            this.add(AS_C_WRITER_BYTECODE_NBR_BY_POS),
            (array::get_length(this.add(AS_C_WRITER_BYTECODE_NBR_BY_POS)))
                .wrapping_sub(1i32 as u32),
        ))
        .cast::<i32>())
        .wrapping_add(1i32) as u32);
        self::as_c_writer_write_encoded_int64(this, (count as i64));
        let mut start_bc: Ptr = bc;
        while (length != 0u64) {
            let mut tmp_bc_storage = std::pin::pin!(Storage::<16>::new(None));
            let tmp_bc = tmp_bc_storage.zeroed();
            let mut c: u32 = (*bc.cast::<u8>() as u32);
            // Copy the instruction to a temp buffer so we can work on it before saving
            super::records::copy(
                tmp_bc,
                bc,
                (forms::layout(c as usize).words as u64).wrapping_mul(4u64),
            );
            if (c == AS_BC_ALLOC) {
                // Translate the object type
                let mut ot: Ptr = *(tmp_bc.wrapping_offset((1i32 as isize) * 4)).cast::<Ptr>();
                *(tmp_bc.wrapping_offset((1i32 as isize) * 4)).cast::<u64>() =
                    (self::as_c_writer_find_type_info_idx(this, ot) as u64);
                // Translate the constructor func id, unless it is 0
                if (*(array_element::<4>(tmp_bc, 1i32.wrapping_add(2i32) as isize)).cast::<i32>()
                    != 0i32)
                {
                    // Increment 1 to the translated function id, as 0 will be reserved for no function
                    *(array_element::<4>(tmp_bc, 1i32.wrapping_add(2i32) as isize)).cast::<i32>() =
                        1i32.wrapping_add(self::as_c_writer_find_function_index(
                            this,
                            *(array::Array::<Ptr>::at(
                                (*this.add(AS_C_WRITER_ENGINE).cast::<Ptr>())
                                    .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                                (*(array_element::<4>(tmp_bc, 1i32.wrapping_add(2i32) as isize))
                                    .cast::<i32>() as u32),
                            ))
                            .cast::<Ptr>(),
                        ));
                }
            } else {
                if (((c == AS_BC_REFCPY) || (c == AS_BC_REF_CPY_V)) || (c == AS_BC_OBJTYPE)) {
                    // Translate object type pointers into indices
                    *(tmp_bc.wrapping_offset((1i32 as isize) * 4)).cast::<u64>() =
                        (self::as_c_writer_find_type_info_idx(
                            this,
                            *(tmp_bc.wrapping_offset((1i32 as isize) * 4)).cast::<Ptr>(),
                        ) as u64);
                } else {
                    if (c == AS_BC_JIT_ENTRY) {
                        // We don't store the JIT argument
                        *(tmp_bc.wrapping_offset((1i32 as isize) * 4)).cast::<u64>() =
                            (0i32 as u64);
                    } else {
                        if ((c == AS_BC_TYPEID) || (c == AS_BC_CAST)) {
                            // Translate type ids into indices
                            *(tmp_bc.wrapping_offset((1i32 as isize) * 4)).cast::<i32>() =
                                self::as_c_writer_find_type_id_idx(
                                    this,
                                    *(tmp_bc.wrapping_offset((1i32 as isize) * 4)).cast::<i32>(),
                                );
                        } else {
                            if ((c == AS_BC_ADD_SI) || (c == AS_BC_LOAD_THIS_R)) {
                                // Translate property offsets into indices
                                *(tmp_bc.wrapping_offset((1i32 as isize) * 2)).cast::<i16>() =
                                    (property_index(
                                        &mut composite,
                                        this,
                                        *(tmp_bc.wrapping_offset((1i32 as isize) * 2))
                                            .cast::<i16>(),
                                        *(tmp_bc.wrapping_offset((1i32 as isize) * 4))
                                            .cast::<i32>(),
                                        bc,
                                    ) as i16);
                                // Translate type ids into indices
                                *(tmp_bc.wrapping_offset((1i32 as isize) * 4)).cast::<i32>() =
                                    self::as_c_writer_find_type_id_idx(
                                        this,
                                        *(tmp_bc.wrapping_offset((1i32 as isize) * 4))
                                            .cast::<i32>(),
                                    );
                            } else {
                                if ((c == AS_BC_LOAD_R_OBJ_R) || (c == AS_BC_LOAD_V_OBJ_R)) {
                                    let mut ot_2: Ptr =
                                        super::as_scriptengine::as_c_script_engine_get_object_type_from_type_id(
                                            *this.add(AS_C_WRITER_ENGINE).cast::<Ptr>(),
                                            *(tmp_bc.wrapping_offset((2i32 as isize) * 4))
                                                .cast::<i32>(),
                                        );
                                    if ((*ot_2.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>()
                                        & AS_OBJ_LIST_PATTERN)
                                        != 0u32)
                                    {
                                        // List patterns have a different way of translating the offsets
                                        let mut list_adj: Ptr = *(array::Array::<Ptr>::at(
                                            this.add(AS_C_WRITER_LIST_ADJUSTERS),
                                            (array::get_length(
                                                this.add(AS_C_WRITER_LIST_ADJUSTERS),
                                            ))
                                            .wrapping_sub(1i32 as u32),
                                        ))
                                        .cast::<Ptr>();
                                        *(tmp_bc.wrapping_offset((2i32 as isize) * 2))
                                            .cast::<i16>() = (self::s_list_adjuster_adjust_offset_2(
                                            list_adj,
                                            (*(tmp_bc.wrapping_offset((2i32 as isize) * 2))
                                                .cast::<i16>()
                                                as i32),
                                            ot_2,
                                        )
                                            as i16);
                                    } else {
                                        // Translate property offsets into indices
                                        *(tmp_bc.wrapping_offset((2i32 as isize) * 2))
                                            .cast::<i16>() = (property_index(
                                            &mut composite,
                                            this,
                                            *(tmp_bc.wrapping_offset((2i32 as isize) * 2))
                                                .cast::<i16>(),
                                            *(tmp_bc.wrapping_offset((2i32 as isize) * 4))
                                                .cast::<i32>(),
                                            bc,
                                        )
                                            as i16);
                                    }
                                    // Translate type ids into indices
                                    *(tmp_bc.wrapping_offset((2i32 as isize) * 4)).cast::<i32>() =
                                        self::as_c_writer_find_type_id_idx(
                                            this,
                                            *(tmp_bc.wrapping_offset((2i32 as isize) * 4))
                                                .cast::<i32>(),
                                        );
                                } else {
                                    if (c == AS_BC_COPY) {
                                        // Translate type ids into indices
                                        *(tmp_bc.wrapping_offset((1i32 as isize) * 4))
                                            .cast::<i32>() = self::as_c_writer_find_type_id_idx(
                                            this,
                                            *(tmp_bc.wrapping_offset((1i32 as isize) * 4))
                                                .cast::<i32>(),
                                        );
                                        *(tmp_bc.wrapping_offset((1i32 as isize) * 2))
                                            .cast::<u16>() = (0i32 as u16);
                                    } else {
                                        if (c == AS_BC_RET) {
                                            *(tmp_bc.wrapping_offset((1i32 as isize) * 2))
                                                .cast::<u16>() = (0i32 as u16);
                                        } else {
                                            if ((((c == AS_BC_CALL) || (c == AS_BC_CALLINTF))
                                                || (c == AS_BC_CALLSYS))
                                                || (c == AS_BC_THISCALL1))
                                            {
                                                // Translate the function id
                                                *(tmp_bc.wrapping_offset((1i32 as isize) * 4))
                                                    .cast::<i32>() =
                                                    self::as_c_writer_find_function_index(
                                                        this,
                                                        *(array::Array::<Ptr>::at(
                                                            (*this
                                                                .add(AS_C_WRITER_ENGINE)
                                                                .cast::<Ptr>())
                                                            .add(
                                                                AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS,
                                                            ),
                                                            (*(tmp_bc.wrapping_offset(
                                                                (1i32 as isize) * 4,
                                                            ))
                                                            .cast::<i32>()
                                                                as u32),
                                                        ))
                                                        .cast::<Ptr>(),
                                                    );
                                            } else {
                                                if (c == AS_BC_FUNC_PTR) {
                                                    // Translate the function pointer
                                                    *(tmp_bc
                                                        .wrapping_offset((1i32 as isize) * 4))
                                                    .cast::<u64>() =
                                                        (self::as_c_writer_find_function_index(
                                                            this,
                                                            *(tmp_bc.wrapping_offset(
                                                                (1i32 as isize) * 4,
                                                            ))
                                                            .cast::<Ptr>(),
                                                        )
                                                            as u64);
                                                } else {
                                                    if (c == AS_BC_CALLBND) {
                                                        // Translate the function id
                                                        let mut func_id: i32 =
                                                            (*tmp_bc.wrapping_add(4).cast::<u32>()
                                                                as i32);
                                                        {
                                                            let mut n: u32 = (0i32 as u32);
                                                            'cycle_2: while (n < array::get_length(
                                                                (*this
                                                                    .add(AS_C_WRITER_MODULE)
                                                                    .cast::<Ptr>())
                                                                .add(AS_C_MODULE_BIND_INFORMATIONS),
                                                            )) {
                                                                {
                                                                    if (*((*((*(array::Array::<Ptr>::at(
                                                                        (*this.add(AS_C_WRITER_MODULE).cast::<Ptr>()).add(AS_C_MODULE_BIND_INFORMATIONS),
                                                                        n,
                                                                    ))
                                                                    .cast::<Ptr>())
                                                                    .add(S_BIND_INFO_IMPORTED_FUNCTION_SIGNATURE))
                                                                    .cast::<Ptr>())
                                                                    .add(AS_C_SCRIPT_FUNCTION_ID))
                                                                    .cast::<i32>()
                                                                        == func_id)
                                                                    {
                                                                        func_id = (n as i32);
                                                                        break 'cycle_2;
                                                                    }
                                                                }
                                                                n = n.wrapping_add(1u32);
                                                            }
                                                        }
                                                        *tmp_bc.wrapping_add(4).cast::<u32>() =
                                                            (func_id as u32);
                                                    } else {
                                                        if ((((((((c == AS_BC_PGA)
                                                            || (c == AS_BC_PSH_G_PTR))
                                                            || (c == AS_BC_LDG))
                                                            || (c == AS_BC_PSH_G4))
                                                            || (c == AS_BC_LD_G_RD_R4))
                                                            || (c == AS_BC_CPY_GTO_V4))
                                                            || (c == AS_BC_CPY_VTO_G4))
                                                            || (c == AS_BC_SET_G4))
                                                        {
                                                            // Check if the address is a global property or a string constant
                                                            let mut ptr_2: Ptr = *(tmp_bc
                                                                .wrapping_offset(
                                                                    (1i32 as isize) * 4,
                                                                ))
                                                            .cast::<Ptr>();
                                                            if (super::map::Map::<Ptr,Ptr>::find(
                                                                (*this.add(AS_C_WRITER_ENGINE).cast::<Ptr>()).add(AS_C_SCRIPT_ENGINE_VAR_ADDRESS_MAP),
                                                                null_mut::<u8>(),
                                                                (&raw mut ptr_2).cast::<u8>(),
                                                            )) {
                                                                // Translate global variable pointers into indices
                                                                // Flag the first bit to signal global property
                                                                *(tmp_bc.wrapping_offset((1i32 as isize) * 4)).cast::<u64>() = (((self::as_c_writer_find_global_prop_ptr_index(
                                                                    this,
                                                                    *(tmp_bc.wrapping_offset((1i32 as isize) * 4)).cast::<Ptr>(),
                                                                ))
                                                                .wrapping_shl(1i32 as u32))
                                                                .wrapping_add(1i32)
                                                                    as u64);
                                                            } else {
                                                                // Translate string constants into indices
                                                                // Leave the first bit clear to signal string constant
                                                                *(tmp_bc.wrapping_offset((1i32 as isize) * 4)).cast::<u64>() = ((self::as_c_writer_find_string_constant_index(
                                                                    this,
                                                                    *(tmp_bc.wrapping_offset((1i32 as isize) * 4)).cast::<Ptr>(),
                                                                ))
                                                                .wrapping_shl(1i32 as u32)
                                                                    as u64);
                                                            }
                                                        } else {
                                                            if (((((((((c == AS_BC_JMP)
                                                                || (c == AS_BC_JZ))
                                                                || (c == AS_BC_JNZ))
                                                                || (c == AS_BC_J_LOW_Z))
                                                                || (c == AS_BC_J_LOW_NZ))
                                                                || (c == AS_BC_JS))
                                                                || (c == AS_BC_JNS))
                                                                || (c == AS_BC_JP))
                                                                || (c == AS_BC_JNP))
                                                            {
                                                                // Get the DWORD offset from arg
                                                                let mut offset: i32 = *(tmp_bc
                                                                    .wrapping_offset(
                                                                        (1i32 as isize) * 4,
                                                                    ))
                                                                .cast::<i32>();
                                                                // Determine instruction number for next instruction and destination
                                                                let mut bc_seq_num: i32 = (*(array::Array::<i32>::at(
                                                                    this.add(AS_C_WRITER_BYTECODE_NBR_BY_POS),
                                                                    ((((bc as isize - start_bc as isize) / 4) as i64) as u32),
                                                                ))
                                                                .cast::<i32>())
                                                                .wrapping_add(1i32);
                                                                let mut target_bc: Ptr = (bc
                                                                    .wrapping_offset(
                                                                        (2i32 as isize) * 4,
                                                                    ))
                                                                .wrapping_offset(
                                                                    (offset as isize) * 4,
                                                                );
                                                                let mut target_bc_seq_num: i32 = *(array::Array::<i32>::at(
                                                                    this.add(AS_C_WRITER_BYTECODE_NBR_BY_POS),
                                                                    ((((target_bc as isize - start_bc as isize) / 4) as i64) as u32),
                                                                ))
                                                                .cast::<i32>();
                                                                // Set the offset in number of instructions
                                                                *(tmp_bc.wrapping_offset(
                                                                    (1i32 as isize) * 4,
                                                                ))
                                                                .cast::<i32>() = target_bc_seq_num
                                                                    .wrapping_sub(bc_seq_num);
                                                            } else {
                                                                if ((((c == AS_BC_GETOBJ)
                                                                    || (c == AS_BC_GETOBJREF))
                                                                    || (c == AS_BC_GETREF))
                                                                    || (c == AS_BC_CHK_NULL_S))
                                                                {
                                                                    *(tmp_bc.wrapping_offset((1i32 as isize) * 2)).cast::<u16>() = (self::as_c_writer_adjust_get_offset(
                                                                        this,
                                                                        (*(tmp_bc.wrapping_offset((1i32 as isize) * 2)).cast::<u16>() as i32),
                                                                        func,
                                                                        ((((bc as isize - start_bc as isize) / 4) as i64) as u32),
                                                                    )
                                                                        as u16);
                                                                } else {
                                                                    if (c == AS_BC_ALLOC_MEM) {
                                                                        *(tmp_bc
                                                                            .wrapping_offset(
                                                                                (1i32 as isize) * 4,
                                                                            ))
                                                                        .cast::<u32>() =
                                                                            (0i32 as u32);
                                                                        // Determine the type of the list pattern from the variable
                                                                        let mut var: i16 =
                                                                            (*(tmp_bc
                                                                                .wrapping_offset(
                                                                                    (1i32 as isize)
                                                                                        * 2,
                                                                                ))
                                                                            .cast::<u16>()
                                                                                as i16);
                                                                        let mut ot_3: Ptr =
                                                                            super::as_typeinfo::cast_to_object_type(super::as_scriptfunction::as_c_script_function_get_type_info_of_local_var(func, var));
                                                                        // Create this helper object to adjust the offset of the elements accessed in the buffer
                                                                        {
                                                                            let mut tmp = std::pin::pin!(
                                                                                Storage::<8>::new(
                                                                                    None
                                                                                )
                                                                            );
                                                                            array::Array::<Ptr>::push_last(
                                                                                this.add(AS_C_WRITER_LIST_ADJUSTERS),
                                                                                tmp.put({
                                                                                    let placement = as_memory::allocate(
                                                                                        72u64
                                                                                    );
                                                                                    self::initialize_s_list_adjuster_s_list_adjuster_2(placement, ot_3);
                                                                                    placement
                                                                                }),
                                                                            );
                                                                        }
                                                                    } else {
                                                                        if (c == AS_BC_FREE) {
                                                                            // Translate object type pointers into indices
                                                                            let mut ot_4: Ptr = *(tmp_bc.wrapping_offset((1i32 as isize) * 4)).cast::<Ptr>();
                                                                            *(tmp_bc.wrapping_offset((1i32 as isize) * 4)).cast::<u64>() =
                                                                                (self::as_c_writer_find_type_info_idx(this, ot_4) as u64);
                                                                            // Pop and destroy the list adjuster helper that was created with asBC_AllocMem
                                                                            if (!ot_4.is_null()
                                                                                && ((*ot_4.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_LIST_PATTERN) != 0u32))
                                                                            {
                                                                                let mut list: Ptr = array::Array::<Ptr>::pop_last(this.add(AS_C_WRITER_LIST_ADJUSTERS));
                                                                                {
                                                                                    let mut tmp_2: Ptr = list;
                                                                                    super::array::Array::<super::array::Record<16>>::destroy(list);
                                                                                    as_memory::release(
                                                                                        tmp_2
                                                                                    );
                                                                                }
                                                                            }
                                                                        } else {
                                                                            if (c == AS_BC_SET_LIST_SIZE) {
                                                                                // Adjust the offset in the initialization list
                                                                                let mut list_adj_2: Ptr = *(array::Array::<Ptr>::at(
                                                                                    this.add(AS_C_WRITER_LIST_ADJUSTERS),
                                                                                    (array::get_length(this.add(AS_C_WRITER_LIST_ADJUSTERS))).wrapping_sub(1i32 as u32),
                                                                                ))
                                                                                .cast::<Ptr>();
                                                                                *tmp_bc.wrapping_add(4).cast::<u32>() = (self::s_list_adjuster_adjust_offset_2(
                                                                                    list_adj_2,
                                                                                    (*tmp_bc.wrapping_add(4).cast::<u32>() as i32),
                                                                                    *list_adj_2.add(S_LIST_ADJUSTER_PATTERN_TYPE_2).cast::<Ptr>(),
                                                                                )
                                                                                    as u32);
                                                                                // Tell the adjuster how many repeated values there are
                                                                                self::s_list_adjuster_set_repeat_count_2(list_adj_2, *tmp_bc.wrapping_add(8).cast::<u32>());
                                                                            } else {
                                                                                if (c == AS_BC_PSH_LIST_ELMNT) {
                                                                                    // Adjust the offset in the initialization list
                                                                                    let mut list_adj_3: Ptr = *(array::Array::<Ptr>::at(
                                                                                        this.add(AS_C_WRITER_LIST_ADJUSTERS),
                                                                                        (array::get_length(this.add(AS_C_WRITER_LIST_ADJUSTERS))).wrapping_sub(1i32 as u32),
                                                                                    ))
                                                                                    .cast::<Ptr>();
                                                                                    *tmp_bc.wrapping_add(4).cast::<u32>() = (self::s_list_adjuster_adjust_offset_2(
                                                                                        list_adj_3,
                                                                                        (*tmp_bc.wrapping_add(4).cast::<u32>() as i32),
                                                                                        *list_adj_3.add(S_LIST_ADJUSTER_PATTERN_TYPE_2).cast::<Ptr>(),
                                                                                    )
                                                                                        as u32);
                                                                                } else {
                                                                                    if (c == AS_BC_SET_LIST_TYPE) {
                                                                                        // Adjust the offset in the initialization list
                                                                                        let mut list_adj_4: Ptr = *(array::Array::<Ptr>::at(
                                                                                            this.add(AS_C_WRITER_LIST_ADJUSTERS),
                                                                                            (array::get_length(this.add(AS_C_WRITER_LIST_ADJUSTERS)))
                                                                                                .wrapping_sub(1i32 as u32),
                                                                                        ))
                                                                                        .cast::<Ptr>();
                                                                                        *tmp_bc.wrapping_add(4).cast::<u32>() = (self::s_list_adjuster_adjust_offset_2(
                                                                                            list_adj_4,
                                                                                            (*tmp_bc.wrapping_add(4).cast::<u32>() as i32),
                                                                                            *list_adj_4.add(S_LIST_ADJUSTER_PATTERN_TYPE_2).cast::<Ptr>(),
                                                                                        )
                                                                                            as u32);
                                                                                        // Inform the adjuster of the type id of the next element
                                                                                        self::s_list_adjuster_set_next_type_2(
                                                                                            list_adj_4,
                                                                                            (*tmp_bc.wrapping_add(8).cast::<u32>() as i32),
                                                                                        );
                                                                                        // Translate the type id
                                                                                        *tmp_bc.wrapping_add(8).cast::<u32>() = (self::as_c_writer_find_type_id_idx(
                                                                                            this,
                                                                                            (*tmp_bc.wrapping_add(8).cast::<u32>() as i32),
                                                                                        )
                                                                                            as u32);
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
                        }
                    }
                }
            }
            // Adjust the variable offsets
            'choice_3: {
                match (forms::layout(c as usize).form as i32) {
                    key if key == (AS_BCTYPE_W_W_ARG as i32)
                        || key == (AS_BCTYPE_R_W_DW_ARG as i32)
                        || key == (AS_BCTYPE_W_W_QW_ARG as i32)
                        || key == (AS_BCTYPE_R_W_ARG as i32)
                        || key == (AS_BCTYPE_W_W_DW_ARG as i32)
                        || key == (AS_BCTYPE_W_W_W_ARG as i32)
                        || key == (AS_BCTYPE_R_W_QW_ARG as i32)
                        || key == (AS_BCTYPE_R_W_W_DW_ARG as i32)
                        || key == (AS_BCTYPE_R_W_DW_DW_ARG as i32) =>
                    {
                        *(tmp_bc.wrapping_offset((1i32 as isize) * 2)).cast::<i16>() =
                            (self::as_c_writer_adjust_stack_position(
                                this,
                                (*(tmp_bc.wrapping_offset((1i32 as isize) * 2)).cast::<i16>()
                                    as i32),
                            ) as i16);
                    }
                    key if key == (AS_BCTYPE_W_W_R_W_ARG as i32)
                        || key == (AS_BCTYPE_W_W_R_W_DW_ARG as i32)
                        || key == (AS_BCTYPE_R_W_R_W_ARG as i32) =>
                    {
                        *(tmp_bc.wrapping_offset((1i32 as isize) * 2)).cast::<i16>() =
                            (self::as_c_writer_adjust_stack_position(
                                this,
                                (*(tmp_bc.wrapping_offset((1i32 as isize) * 2)).cast::<i16>()
                                    as i32),
                            ) as i16);
                        *(tmp_bc.wrapping_offset((2i32 as isize) * 2)).cast::<i16>() =
                            (self::as_c_writer_adjust_stack_position(
                                this,
                                (*(tmp_bc.wrapping_offset((2i32 as isize) * 2)).cast::<i16>()
                                    as i32),
                            ) as i16);
                    }
                    key if key == (AS_BCTYPE_W_W_R_W_R_W_ARG as i32) => {
                        *(tmp_bc.wrapping_offset((1i32 as isize) * 2)).cast::<i16>() =
                            (self::as_c_writer_adjust_stack_position(
                                this,
                                (*(tmp_bc.wrapping_offset((1i32 as isize) * 2)).cast::<i16>()
                                    as i32),
                            ) as i16);
                        *(tmp_bc.wrapping_offset((2i32 as isize) * 2)).cast::<i16>() =
                            (self::as_c_writer_adjust_stack_position(
                                this,
                                (*(tmp_bc.wrapping_offset((2i32 as isize) * 2)).cast::<i16>()
                                    as i32),
                            ) as i16);
                        *(tmp_bc.wrapping_offset((3i32 as isize) * 2)).cast::<i16>() =
                            (self::as_c_writer_adjust_stack_position(
                                this,
                                (*(tmp_bc.wrapping_offset((3i32 as isize) * 2)).cast::<i16>()
                                    as i32),
                            ) as i16);
                    }
                    _ => {}
                }
            }
            // Now store the instruction in the smallest possible way
            'choice_4: {
                match (forms::layout(c as usize).form as i32) {
                    key if key == (AS_BCTYPE_NO_ARG as i32) => {
                        {
                            // Just write 1 byte
                            let mut b: u8 = (c as u8);
                            self::as_c_writer_write_data(
                                this,
                                (&raw mut b).cast::<u8>(),
                                (1i32 as u32),
                            );
                        }
                    }
                    key if key == (AS_BCTYPE_W_ARG as i32)
                        || key == (AS_BCTYPE_W_W_ARG as i32)
                        || key == (AS_BCTYPE_R_W_ARG as i32) =>
                    {
                        {
                            // Write the instruction code
                            let mut b_2: u8 = (c as u8);
                            self::as_c_writer_write_data(
                                this,
                                (&raw mut b_2).cast::<u8>(),
                                (1i32 as u32),
                            );
                            // Write the argument
                            let mut w: i16 =
                                *(tmp_bc.wrapping_offset((1i32 as isize) * 2)).cast::<i16>();
                            self::as_c_writer_write_encoded_int64(this, (w as i64));
                        }
                    }
                    key if key == (AS_BCTYPE_R_W_DW_ARG as i32)
                        || key == (AS_BCTYPE_W_W_DW_ARG as i32)
                        || key == (AS_BCTYPE_W_DW_ARG as i32) =>
                    {
                        {
                            // Write the instruction code
                            let mut b_3: u8 = (c as u8);
                            self::as_c_writer_write_data(
                                this,
                                (&raw mut b_3).cast::<u8>(),
                                (1i32 as u32),
                            );
                            // Write the word argument
                            let mut w_2: i16 =
                                *(tmp_bc.wrapping_offset((1i32 as isize) * 2)).cast::<i16>();
                            self::as_c_writer_write_encoded_int64(this, (w_2 as i64));
                            // Write the dword argument
                            self::as_c_writer_write_encoded_int64(
                                this,
                                ((*tmp_bc.wrapping_add(4).cast::<u32>() as i32) as i64),
                            );
                        }
                    }
                    key if key == (AS_BCTYPE_DW_ARG as i32) => {
                        {
                            // Write the instruction code
                            let mut b_4: u8 = (c as u8);
                            self::as_c_writer_write_data(
                                this,
                                (&raw mut b_4).cast::<u8>(),
                                (1i32 as u32),
                            );
                            // Write the argument
                            self::as_c_writer_write_encoded_int64(
                                this,
                                ((*tmp_bc.wrapping_add(4).cast::<u32>() as i32) as i64),
                            );
                        }
                    }
                    key if key == (AS_BCTYPE_DW_DW_ARG as i32) => {
                        {
                            // Write the instruction code
                            let mut b_5: u8 = (c as u8);
                            self::as_c_writer_write_data(
                                this,
                                (&raw mut b_5).cast::<u8>(),
                                (1i32 as u32),
                            );
                            // Write the dword argument
                            self::as_c_writer_write_encoded_int64(
                                this,
                                ((*tmp_bc.wrapping_add(4).cast::<u32>() as i32) as i64),
                            );
                            // Write the dword argument
                            self::as_c_writer_write_encoded_int64(
                                this,
                                ((*tmp_bc.wrapping_add(8).cast::<u32>() as i32) as i64),
                            );
                        }
                    }
                    key if key == (AS_BCTYPE_W_W_R_W_R_W_ARG as i32) => {
                        {
                            // Write the instruction code
                            let mut b_6: u8 = (c as u8);
                            self::as_c_writer_write_data(
                                this,
                                (&raw mut b_6).cast::<u8>(),
                                (1i32 as u32),
                            );
                            // Write the first argument
                            let mut w_3: i16 =
                                *(tmp_bc.wrapping_offset((1i32 as isize) * 2)).cast::<i16>();
                            self::as_c_writer_write_encoded_int64(this, (w_3 as i64));
                            // Write the second argument
                            w_3 = *(tmp_bc.wrapping_offset((2i32 as isize) * 2)).cast::<i16>();
                            self::as_c_writer_write_encoded_int64(this, (w_3 as i64));
                            // Write the third argument
                            w_3 = *(tmp_bc.wrapping_offset((3i32 as isize) * 2)).cast::<i16>();
                            self::as_c_writer_write_encoded_int64(this, (w_3 as i64));
                        }
                    }
                    key if key == (AS_BCTYPE_W_W_R_W_ARG as i32)
                        || key == (AS_BCTYPE_R_W_R_W_ARG as i32)
                        || key == (AS_BCTYPE_W_W_W_ARG as i32) =>
                    {
                        {
                            // Write the instruction code
                            let mut b_7: u8 = (c as u8);
                            self::as_c_writer_write_data(
                                this,
                                (&raw mut b_7).cast::<u8>(),
                                (1i32 as u32),
                            );
                            // Write the first argument
                            let mut w_4: i16 =
                                *(tmp_bc.wrapping_offset((1i32 as isize) * 2)).cast::<i16>();
                            self::as_c_writer_write_encoded_int64(this, (w_4 as i64));
                            // Write the second argument
                            w_4 = *(tmp_bc.wrapping_offset((2i32 as isize) * 2)).cast::<i16>();
                            self::as_c_writer_write_encoded_int64(this, (w_4 as i64));
                        }
                    }
                    key if key == (AS_BCTYPE_W_W_R_W_DW_ARG as i32)
                        || key == (AS_BCTYPE_R_W_W_DW_ARG as i32) =>
                    {
                        {
                            // Write the instruction code
                            let mut b_8: u8 = (c as u8);
                            self::as_c_writer_write_data(
                                this,
                                (&raw mut b_8).cast::<u8>(),
                                (1i32 as u32),
                            );
                            // Write the first argument
                            let mut w_5: i16 =
                                *(tmp_bc.wrapping_offset((1i32 as isize) * 2)).cast::<i16>();
                            self::as_c_writer_write_encoded_int64(this, (w_5 as i64));
                            // Write the second argument
                            w_5 = *(tmp_bc.wrapping_offset((2i32 as isize) * 2)).cast::<i16>();
                            self::as_c_writer_write_encoded_int64(this, (w_5 as i64));
                            // Write the third argument
                            let mut dw: i32 = (*tmp_bc.wrapping_add(8).cast::<u32>() as i32);
                            self::as_c_writer_write_encoded_int64(this, (dw as i64));
                        }
                    }
                    key if key == (AS_BCTYPE_QW_ARG as i32) => {
                        {
                            // Write the instruction code
                            let mut b_9: u8 = (c as u8);
                            self::as_c_writer_write_data(
                                this,
                                (&raw mut b_9).cast::<u8>(),
                                (1i32 as u32),
                            );
                            // Write the argument
                            let mut qw: u64 = *tmp_bc.wrapping_add(4).cast::<u64>();
                            self::as_c_writer_write_encoded_int64(this, (qw as i64));
                        }
                    }
                    key if key == (AS_BCTYPE_QW_DW_ARG as i32) => {
                        {
                            // Write the instruction code
                            let mut b_10: u8 = (c as u8);
                            self::as_c_writer_write_data(
                                this,
                                (&raw mut b_10).cast::<u8>(),
                                (1i32 as u32),
                            );
                            // Write the argument
                            let mut qw_2: u64 = *tmp_bc.wrapping_add(4).cast::<u64>();
                            self::as_c_writer_write_encoded_int64(this, (qw_2 as i64));
                            // Write the second argument
                            let mut dw_2: i32 = (*tmp_bc.wrapping_add(12).cast::<u32>() as i32);
                            self::as_c_writer_write_encoded_int64(this, (dw_2 as i64));
                        }
                    }
                    key if key == (AS_BCTYPE_R_W_QW_ARG as i32)
                        || key == (AS_BCTYPE_W_W_QW_ARG as i32) =>
                    {
                        {
                            // Write the instruction code
                            let mut b_11: u8 = (c as u8);
                            self::as_c_writer_write_data(
                                this,
                                (&raw mut b_11).cast::<u8>(),
                                (1i32 as u32),
                            );
                            // Write the first argument
                            let mut w_6: i16 =
                                *(tmp_bc.wrapping_offset((1i32 as isize) * 2)).cast::<i16>();
                            self::as_c_writer_write_encoded_int64(this, (w_6 as i64));
                            // Write the argument
                            let mut qw_3: u64 = *tmp_bc.wrapping_add(4).cast::<u64>();
                            self::as_c_writer_write_encoded_int64(this, (qw_3 as i64));
                        }
                    }
                    key if key == (AS_BCTYPE_R_W_DW_DW_ARG as i32) => {
                        {
                            // Write the instruction code
                            let mut b_12: u8 = (c as u8);
                            self::as_c_writer_write_data(
                                this,
                                (&raw mut b_12).cast::<u8>(),
                                (1i32 as u32),
                            );
                            // Write the short argument
                            let mut w_7: i16 =
                                *(tmp_bc.wrapping_offset((1i32 as isize) * 2)).cast::<i16>();
                            self::as_c_writer_write_encoded_int64(this, (w_7 as i64));
                            // Write the dword argument
                            self::as_c_writer_write_encoded_int64(
                                this,
                                ((*tmp_bc.wrapping_add(4).cast::<u32>() as i32) as i64),
                            );
                            // Write the dword argument
                            self::as_c_writer_write_encoded_int64(
                                this,
                                ((*tmp_bc.wrapping_add(8).cast::<u32>() as i32) as i64),
                            );
                        }
                    }
                    _ => {
                        {
                            // Store the bc as is
                            {
                                let mut n_2: i32 = 0i32;
                                while (n_2 < forms::layout(c as usize).words) {
                                    {
                                        self::as_c_writer_write_data(
                                            this,
                                            array_element::<4>(tmp_bc, n_2 as isize),
                                            (4i32 as u32),
                                        );
                                    }
                                    n_2 = n_2.wrapping_add(1i32);
                                }
                            }
                        }
                    }
                }
            }
            // Move to the next instruction
            bc = bc.wrapping_offset((forms::layout(c as usize).words as isize) * 4);
            length = length.wrapping_sub(forms::layout(c as usize).words as u64);
        }
    }
}

// asCWriter::SListAdjuster::SListAdjuster
#[unsafe(export_name = "_ZN9asCWriter13SListAdjusterC1EP13asCObjectType")]
pub(crate) unsafe extern "C" fn initialize_s_list_adjuster_s_list_adjuster_2(
    this: Ptr,
    mut ot: Ptr,
) {
    unsafe {
        array::init(this.add(S_LIST_ADJUSTER_STACK_2));
        *this.add(S_LIST_ADJUSTER_PATTERN_TYPE_2).cast::<Ptr>() = ot;
        *this.add(S_LIST_ADJUSTER_REPEAT_COUNT_2).cast::<u32>() = (0i32 as u32);
        *this.add(S_LIST_ADJUSTER_ENTRIES).cast::<u32>() = (0i32 as u32);
        *this.add(S_LIST_ADJUSTER_LAST_OFFSET_2).cast::<i32>() = 1i32.wrapping_neg();
        *this.add(S_LIST_ADJUSTER_NEXT_OFFSET_2).cast::<i32>() = 0i32;
        *this.add(S_LIST_ADJUSTER_NEXT_TYPE_ID_2).cast::<i32>() = 1i32.wrapping_neg();

        // Find the first expected value in the list
        let mut node: Ptr = *((*(array::Array::<Ptr>::at(
            (*ot.add(AS_C_TYPE_INFO_ENGINE).cast::<Ptr>()).add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
            (*((super::as_datatype::as_c_data_type_get_behaviour(
                array::Array::<array::DataType>::at(
                    (*this.add(S_LIST_ADJUSTER_PATTERN_TYPE_2).cast::<Ptr>())
                        .add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES),
                    (0i32 as u32),
                ),
            ))
            .add(AS_S_TYPE_BEHAVIOUR_LIST_FACTORY))
            .cast::<i32>() as u32),
        ))
        .cast::<Ptr>())
        .add(AS_C_SCRIPT_FUNCTION_LIST_PATTERN))
        .cast::<Ptr>();

        *this.add(S_LIST_ADJUSTER_PATTERN_NODE_2).cast::<Ptr>() =
            *node.add(AS_S_LIST_PATTERN_NODE_NEXT).cast::<Ptr>();
    }
}
#[unsafe(export_name = "_ZN9asCWriter13SListAdjusterC2EP13asCObjectType")]
unsafe extern "C" fn base_initialize_s_list_adjuster_s_list_adjuster_2(this: Ptr, mut ot: Ptr) {
    unsafe { initialize_s_list_adjuster_s_list_adjuster_2(this, ot) }
}

// asCWriter::SListAdjuster::AdjustOffset
#[unsafe(export_name = "_ZN9asCWriter13SListAdjuster12AdjustOffsetEiP13asCObjectType")]
pub(crate) unsafe extern "C" fn s_list_adjuster_adjust_offset_2(
    this: Ptr,
    mut offset: i32,
    mut _list_pattern_type: Ptr,
) -> i32 {
    unsafe {
        {
            _list_pattern_type;
        };

        // If it is the same offset being accessed again, just return the same adjusted value
        if (offset == *this.add(S_LIST_ADJUSTER_LAST_OFFSET_2).cast::<i32>()) {
            return ((*this.add(S_LIST_ADJUSTER_ENTRIES).cast::<u32>()).wrapping_sub(1i32 as u32)
                as i32);
        }

        // Update last offset for next call
        *this.add(S_LIST_ADJUSTER_LAST_OFFSET_2).cast::<i32>() = offset;
        // What is being expected at this position?
        if (((*((*this.add(S_LIST_ADJUSTER_PATTERN_NODE_2).cast::<Ptr>())
            .add(AS_S_LIST_PATTERN_NODE_TYPE))
        .cast::<u32>() as i32)
            == (AS_LPT_REPEAT as i32))
            || ((*((*this.add(S_LIST_ADJUSTER_PATTERN_NODE_2).cast::<Ptr>())
                .add(AS_S_LIST_PATTERN_NODE_TYPE))
            .cast::<u32>() as i32)
                == (AS_LPT_REPEAT_SAME as i32)))
        {
            // Don't move the patternNode yet because the caller must make a call to SetRepeatCount too
            *this.add(S_LIST_ADJUSTER_NEXT_OFFSET_2).cast::<i32>() = offset.wrapping_add(4i32);
            return ({
                let place = this.add(S_LIST_ADJUSTER_ENTRIES);
                let previous = *place.cast::<u32>();
                *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(1u32);
                previous
            } as i32);
        } else {
            if ((*((*this.add(S_LIST_ADJUSTER_PATTERN_NODE_2).cast::<Ptr>())
                .add(AS_S_LIST_PATTERN_NODE_TYPE))
            .cast::<u32>() as i32)
                == (AS_LPT_TYPE as i32))
            {
                let mut dt: Ptr = (*this.add(S_LIST_ADJUSTER_PATTERN_NODE_2).cast::<Ptr>())
                    .add(AS_S_LIST_PATTERN_DATA_TYPE_NODE_DATA_TYPE);
                if ((super::as_datatype::token(dt) as i32) == (TT_QUESTION as i32)) {
                    // The bytecode need to inform the type that will
                    // come next and then adjust that position too before
                    // we can move to the next node
                    if (*this.add(S_LIST_ADJUSTER_NEXT_TYPE_ID_2).cast::<i32>()
                        != 1i32.wrapping_neg())
                    {
                        *this.add(S_LIST_ADJUSTER_NEXT_OFFSET_2).cast::<i32>() =
                            offset.wrapping_add(4i32);
                        if (*this.add(S_LIST_ADJUSTER_REPEAT_COUNT_2).cast::<u32>() > (0i32 as u32))
                        {
                            {
                                let place = this.add(S_LIST_ADJUSTER_REPEAT_COUNT_2);
                                *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_sub(1u32);
                            };
                        }
                        // Only move the patternNode if we're not expecting any more repeated entries
                        if (*this.add(S_LIST_ADJUSTER_REPEAT_COUNT_2).cast::<u32>()
                            == (0i32 as u32))
                        {
                            *this.add(S_LIST_ADJUSTER_PATTERN_NODE_2).cast::<Ptr>() =
                                *((*this.add(S_LIST_ADJUSTER_PATTERN_NODE_2).cast::<Ptr>())
                                    .add(AS_S_LIST_PATTERN_NODE_NEXT))
                                .cast::<Ptr>();
                        }
                        *this.add(S_LIST_ADJUSTER_NEXT_TYPE_ID_2).cast::<i32>() =
                            1i32.wrapping_neg();
                    }
                } else {
                    if (*this.add(S_LIST_ADJUSTER_REPEAT_COUNT_2).cast::<u32>() > (0i32 as u32)) {
                        // Was any value skipped?
                        let mut size: u32 = 0u32;
                        if (super::as_datatype::object_handle(dt)
                            || (!super::as_datatype::info(dt).is_null()
                                && ((*super::as_datatype::info(dt)
                                    .add(AS_C_TYPE_INFO_FLAGS)
                                    .cast::<u32>()
                                    & AS_OBJ_REF)
                                    != 0u32)))
                        {
                            size = (2i32.wrapping_mul(4i32) as u32);
                        } else {
                            size = (super::as_datatype::as_c_data_type_get_size_in_memory_bytes(dt)
                                as u32);
                        }
                        let mut count: i32 = 0i32;
                        while (*this.add(S_LIST_ADJUSTER_NEXT_OFFSET_2).cast::<i32>() <= offset) {
                            count = count.wrapping_add(1i32);
                            {
                                let place = this.add(S_LIST_ADJUSTER_NEXT_OFFSET_2);
                                *place.cast::<i32>() =
                                    ((*place.cast::<i32>() as u32).wrapping_add(size) as i32);
                            };
                            // Align the offset on 4 byte boundaries
                            if ((size >= (4i32 as u32))
                                && ((*this.add(S_LIST_ADJUSTER_NEXT_OFFSET_2).cast::<i32>()
                                    & 3i32)
                                    != 0i32))
                            {
                                {
                                    let place = this.add(S_LIST_ADJUSTER_NEXT_OFFSET_2);
                                    *place.cast::<i32>() =
                                        (*place.cast::<i32>()).wrapping_add(4i32.wrapping_sub(
                                            (*this.add(S_LIST_ADJUSTER_NEXT_OFFSET_2).cast::<i32>()
                                                & 3i32),
                                        ));
                                };
                            }
                        }
                        if ({
                            count = count.wrapping_sub(1i32);
                            count
                        } > 0i32)
                        {
                            // Skip these values
                            {
                                let place = this.add(S_LIST_ADJUSTER_REPEAT_COUNT_2);
                                *place.cast::<u32>() =
                                    (*place.cast::<u32>()).wrapping_sub(count as u32);
                            };
                            {
                                let place = this.add(S_LIST_ADJUSTER_ENTRIES);
                                *place.cast::<u32>() =
                                    (*place.cast::<u32>()).wrapping_add(count as u32);
                            };
                        }
                        *this.add(S_LIST_ADJUSTER_NEXT_OFFSET_2).cast::<i32>() =
                            ((offset as u32).wrapping_add(size) as i32);
                        {
                            let place = this.add(S_LIST_ADJUSTER_REPEAT_COUNT_2);
                            *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_sub(1u32);
                        };
                    }
                    // Only move the patternNode if we're not expecting any more repeated entries
                    if (*this.add(S_LIST_ADJUSTER_REPEAT_COUNT_2).cast::<u32>() == (0i32 as u32)) {
                        *this.add(S_LIST_ADJUSTER_PATTERN_NODE_2).cast::<Ptr>() =
                            *((*this.add(S_LIST_ADJUSTER_PATTERN_NODE_2).cast::<Ptr>())
                                .add(AS_S_LIST_PATTERN_NODE_NEXT))
                            .cast::<Ptr>();
                    }
                }
                return ({
                    let place = this.add(S_LIST_ADJUSTER_ENTRIES);
                    let previous = *place.cast::<u32>();
                    *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(1u32);
                    previous
                } as i32);
            } else {
                if ((*((*this.add(S_LIST_ADJUSTER_PATTERN_NODE_2).cast::<Ptr>())
                    .add(AS_S_LIST_PATTERN_NODE_TYPE))
                .cast::<u32>() as i32)
                    == (AS_LPT_START as i32))
                {
                    if (*this.add(S_LIST_ADJUSTER_REPEAT_COUNT_2).cast::<u32>() > (0i32 as u32)) {
                        {
                            let place = this.add(S_LIST_ADJUSTER_REPEAT_COUNT_2);
                            *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_sub(1u32);
                        };
                    }
                    let mut info_storage = std::pin::pin!(Storage::<16>::new(None));
                    let info = info_storage.create(|dst| {
                        {
                            zero_bytes(dst, 16);
                            *dst.add(S_INFO_REPEAT_COUNT_2).cast::<u32>() =
                                *this.add(S_LIST_ADJUSTER_REPEAT_COUNT_2).cast::<u32>();
                            *dst.add(S_INFO_START_NODE_2).cast::<Ptr>() =
                                *this.add(S_LIST_ADJUSTER_PATTERN_NODE_2).cast::<Ptr>();
                        };
                    });
                    super::array::Array::<super::array::Record<16>>::push_last(
                        this.add(S_LIST_ADJUSTER_STACK_2),
                        info,
                    );
                    *this.add(S_LIST_ADJUSTER_REPEAT_COUNT_2).cast::<u32>() = (0i32 as u32);
                    *this.add(S_LIST_ADJUSTER_PATTERN_NODE_2).cast::<Ptr>() =
                        *((*this.add(S_LIST_ADJUSTER_PATTERN_NODE_2).cast::<Ptr>())
                            .add(AS_S_LIST_PATTERN_NODE_NEXT))
                        .cast::<Ptr>();
                    {
                        let place = this.add(S_LIST_ADJUSTER_LAST_OFFSET_2);
                        *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_sub(1i32);
                    };
                    return self::s_list_adjuster_adjust_offset_2(this, offset, _list_pattern_type);
                } else {
                    if ((*((*this.add(S_LIST_ADJUSTER_PATTERN_NODE_2).cast::<Ptr>())
                        .add(AS_S_LIST_PATTERN_NODE_TYPE))
                    .cast::<u32>() as i32)
                        == (AS_LPT_END as i32))
                    {
                        let mut info_2_storage = std::pin::pin!(Storage::<16>::new(None));
                        let info_2 = info_2_storage.create(|dst| {
                            super::array::Array::<super::array::Record<16>>::pop_into(
                                dst,
                                this.add(S_LIST_ADJUSTER_STACK_2),
                            );
                        });
                        *this.add(S_LIST_ADJUSTER_REPEAT_COUNT_2).cast::<u32>() =
                            *info_2.add(S_INFO_REPEAT_COUNT_2).cast::<u32>();
                        if (*this.add(S_LIST_ADJUSTER_REPEAT_COUNT_2).cast::<u32>() != 0u32) {
                            *this.add(S_LIST_ADJUSTER_PATTERN_NODE_2).cast::<Ptr>() =
                                *info_2.add(S_INFO_START_NODE_2).cast::<Ptr>();
                        } else {
                            *this.add(S_LIST_ADJUSTER_PATTERN_NODE_2).cast::<Ptr>() =
                                *((*this.add(S_LIST_ADJUSTER_PATTERN_NODE_2).cast::<Ptr>())
                                    .add(AS_S_LIST_PATTERN_NODE_NEXT))
                                .cast::<Ptr>();
                        }
                        {
                            let place = this.add(S_LIST_ADJUSTER_LAST_OFFSET_2);
                            *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_sub(1i32);
                        };
                        return self::s_list_adjuster_adjust_offset_2(
                            this,
                            offset,
                            _list_pattern_type,
                        );
                    }
                }
            }
        }
        0i32
    }
}

// asCWriter::SListAdjuster::SetRepeatCount
#[unsafe(export_name = "_ZN9asCWriter13SListAdjuster14SetRepeatCountEj")]
pub(crate) unsafe extern "C" fn s_list_adjuster_set_repeat_count_2(this: Ptr, mut rc: u32) {
    unsafe {
        // Now move to the next patternNode
        *this.add(S_LIST_ADJUSTER_PATTERN_NODE_2).cast::<Ptr>() =
            *((*this.add(S_LIST_ADJUSTER_PATTERN_NODE_2).cast::<Ptr>())
                .add(AS_S_LIST_PATTERN_NODE_NEXT))
            .cast::<Ptr>();
        *this.add(S_LIST_ADJUSTER_REPEAT_COUNT_2).cast::<u32>() = rc;
    }
}

// asCWriter::SListAdjuster::SetNextType
#[unsafe(export_name = "_ZN9asCWriter13SListAdjuster11SetNextTypeEi")]
pub(crate) unsafe extern "C" fn s_list_adjuster_set_next_type_2(this: Ptr, mut type_id: i32) {
    unsafe {
        // Inform the type id for the next adjustment
        *this.add(S_LIST_ADJUSTER_NEXT_TYPE_ID_2).cast::<i32>() = type_id;
    }
}

// asCWriter::WriteUsedTypeIds
#[unsafe(export_name = "_ZN9asCWriter16WriteUsedTypeIdsEv")]
pub(crate) unsafe extern "C" fn as_c_writer_write_used_type_ids(this: Ptr) {
    unsafe {
        let mut count: u32 = array::get_length(this.add(AS_C_WRITER_USED_TYPE_IDS));
        self::as_c_writer_write_encoded_int64(this, (count as i64));
        {
            let mut n: u32 = (0i32 as u32);
            while (n < count) {
                {
                    let mut dt_storage =
                        std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
                    let dt = dt_storage.create(|dst| {
                        super::as_scriptengine::as_c_script_engine_get_data_type_from_type_id(
                            dst,
                            *this.add(AS_C_WRITER_ENGINE).cast::<Ptr>(),
                            *(array::Array::<i32>::at(this.add(AS_C_WRITER_USED_TYPE_IDS), n))
                                .cast::<i32>(),
                        );
                    });
                    self::as_c_writer_write_data_type(this, dt);
                }
                n = n.wrapping_add(1u32);
            }
        }
    }
}

// asCWriter::FindGlobalPropPtrIndex
#[unsafe(export_name = "_ZN9asCWriter22FindGlobalPropPtrIndexEPv")]
pub(crate) unsafe extern "C" fn as_c_writer_find_global_prop_ptr_index(
    this: Ptr,
    mut ptr_2: Ptr,
) -> i32 {
    unsafe {
        let mut i: i32 = array::Array::<Ptr>::index_of(
            this.add(AS_C_WRITER_USED_GLOBAL_PROPERTIES),
            (&raw mut ptr_2).cast::<u8>(),
        );
        if (i >= 0i32) {
            return i;
        }
        array::Array::<Ptr>::push_last(
            this.add(AS_C_WRITER_USED_GLOBAL_PROPERTIES),
            (&raw mut ptr_2).cast::<u8>(),
        );
        (array::get_length(this.add(AS_C_WRITER_USED_GLOBAL_PROPERTIES)) as i32).wrapping_sub(1i32)
    }
}

// asCWriter::WriteUsedGlobalProps
#[unsafe(export_name = "_ZN9asCWriter20WriteUsedGlobalPropsEv")]
pub(crate) unsafe extern "C" fn as_c_writer_write_used_global_props(this: Ptr) {
    unsafe {
        let mut c: i32 = (array::get_length(this.add(AS_C_WRITER_USED_GLOBAL_PROPERTIES)) as i32);
        self::as_c_writer_write_encoded_int64(this, (c as i64));
        {
            let mut n: i32 = 0i32;
            while (n < c) {
                {
                    let mut p: Ptr = *(array::Array::<Ptr>::at(
                        this.add(AS_C_WRITER_USED_GLOBAL_PROPERTIES),
                        (n as u32),
                    ))
                    .cast::<Ptr>();
                    // Find the property descriptor from the address
                    let mut prop: Ptr = null_mut::<u8>();
                    let mut cursor: Ptr = null_mut::<u8>();
                    if ({
                        let mut tmp = std::pin::pin!(Storage::<8>::new(None));
                        super::map::Map::<Ptr, Ptr>::find(
                            (*this.add(AS_C_WRITER_ENGINE).cast::<Ptr>())
                                .add(AS_C_SCRIPT_ENGINE_VAR_ADDRESS_MAP),
                            (&raw mut cursor).cast::<u8>(),
                            tmp.put(p),
                        )
                    }) {
                        prop = *(super::map::Map::<Ptr, Ptr>::value(
                            (*this.add(AS_C_WRITER_ENGINE).cast::<Ptr>())
                                .add(AS_C_SCRIPT_ENGINE_VAR_ADDRESS_MAP),
                            cursor,
                        ))
                        .cast::<Ptr>();
                    }

                    // Store the name and type of the property so we can find it again on loading
                    self::as_c_writer_write_string(this, prop.add(AS_C_GLOBAL_PROPERTY_NAME));
                    self::as_c_writer_write_string(
                        this,
                        (*prop.add(AS_C_GLOBAL_PROPERTY_NAME_SPACE).cast::<Ptr>())
                            .add(AS_S_NAME_SPACE_NAME),
                    );
                    self::as_c_writer_write_data_type(this, prop.add(AS_C_GLOBAL_PROPERTY_TYPE));
                    // Also store whether the property is a module property or a registered property
                    let mut module_prop: i8 = (0i32 as i8);
                    if (*prop.add(AS_C_GLOBAL_PROPERTY_REAL_ADDRESS).cast::<Ptr>()).is_null() {
                        module_prop = (1i32 as i8);
                    }
                    self::as_c_writer_write_data(
                        this,
                        (&raw mut module_prop).cast::<u8>(),
                        (1i32 as u32),
                    );
                }
                n = n.wrapping_add(1i32);
            }
        }
    }
}

// asCWriter::WriteUsedObjectProps
#[unsafe(export_name = "_ZN9asCWriter20WriteUsedObjectPropsEv")]
pub(crate) unsafe extern "C" fn as_c_writer_write_used_object_props(this: Ptr) {
    unsafe {
        let mut c: i32 = (array::get_length(this.add(AS_C_WRITER_USED_OBJECT_PROPERTIES)) as i32);
        self::as_c_writer_write_encoded_int64(this, (c as i64));
        {
            let mut n: u32 = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_WRITER_USED_OBJECT_PROPERTIES))) {
                {
                    self::as_c_writer_write_type_info(
                        this,
                        *((super::array::raw_at::<16>(
                            this.add(AS_C_WRITER_USED_OBJECT_PROPERTIES),
                            n,
                        ))
                        .add(S_OBJ_PROP_OBJ_TYPE_2))
                        .cast::<Ptr>(),
                    );
                    self::as_c_writer_write_string(
                        this,
                        (*((super::array::raw_at::<16>(
                            this.add(AS_C_WRITER_USED_OBJECT_PROPERTIES),
                            n,
                        ))
                        .add(S_OBJ_PROP_PROP_2))
                        .cast::<Ptr>())
                        .add(AS_C_OBJECT_PROPERTY_NAME),
                    );
                }
                n = n.wrapping_add(1u32);
            }
        }
    }
}

// asCWriter::FindObjectPropIndex
unsafe fn property_index(
    composite: &mut bool,
    this: Ptr,
    mut offset: i16,
    mut type_id: i32,
    mut bc: Ptr,
) -> i32 {
    unsafe {
        // If the last property was a composite property, then just return 0, because it won't be translated
        if std::mem::take(composite) {
            return 0i32;
        }
        let mut obj_type: Ptr =
            super::as_scriptengine::as_c_script_engine_get_object_type_from_type_id(
                *this.add(AS_C_WRITER_ENGINE).cast::<Ptr>(),
                type_id,
            );
        let mut obj_prop: Ptr = null_mut::<u8>();
        // Look for composite properties first
        {
            let mut n: u32 = (0i32 as u32);
            while (obj_prop.is_null()
                && (n < array::get_length(obj_type.add(AS_C_OBJECT_TYPE_PROPERTIES))))
            {
                'body_1: {
                    // TODO: Composite: Perhaps it would be better to add metadata to the bytecode instruction to give the exact property.
                    // That would also allow me to remove the typeId from the bytecode instruction itself
                    // Or perhaps a new bytecode instruction all together for accessing composite properties
                    // One that would do both offsets and indirection in a single go.
                    // TODO: Composite: Need to be able to handle instructions replaced in bytecode optimizations too
                    if (*((*(array::Array::<Ptr>::at(
                        obj_type.add(AS_C_OBJECT_TYPE_PROPERTIES),
                        n,
                    ))
                    .cast::<Ptr>())
                    .add(AS_C_OBJECT_PROPERTY_COMPOSITE_OFFSET))
                    .cast::<i32>()
                        == (offset as i32))
                    {
                        // This is a potential composite property. Need to check the following instructions to be sure
                        obj_prop = *(array::Array::<Ptr>::at(
                            obj_type.add(AS_C_OBJECT_TYPE_PROPERTIES),
                            n,
                        ))
                        .cast::<Ptr>();
                        let mut bc_temp: Ptr = bc;
                        bc_temp = bc_temp.wrapping_offset(
                            (forms::layout(*bc_temp.cast::<u8>() as usize).words as isize) * 4,
                        );
                        if (*obj_prop
                            .add(AS_C_OBJECT_PROPERTY_IS_COMPOSITE_INDIRECT)
                            .cast::<bool>())
                        {
                            // The next instruction would be a asBC_RDSPtr
                            if ((*bc_temp.cast::<u8>() as i32) != (AS_BC_RDS_PTR as i32)) {
                                obj_prop = null_mut::<u8>();
                                break 'body_1;
                            }
                            bc_temp = bc_temp.wrapping_offset(
                                (forms::layout(*bc_temp.cast::<u8>() as usize).words as isize) * 4,
                            );
                        }
                        // The next instruction would be asBC_ADDSi
                        if ((*bc_temp.cast::<u8>() as i32) != (AS_BC_ADD_SI as i32)) {
                            obj_prop = null_mut::<u8>();
                            break 'body_1;
                        }
                        // Make sure the offset is the expected one
                        if ((*(bc_temp.wrapping_offset((1i32 as isize) * 2)).cast::<i16>() as i32)
                            != *obj_prop.add(AS_C_OBJECT_PROPERTY_BYTE_OFFSET).cast::<i32>())
                        {
                            obj_prop = null_mut::<u8>();
                            break 'body_1;
                        }
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        // If none of the composite properties matched, then look for ordinary property
        {
            let mut n_2: u32 = (0i32 as u32);
            while (obj_prop.is_null()
                && (n_2 < array::get_length(obj_type.add(AS_C_OBJECT_TYPE_PROPERTIES))))
            {
                {
                    if ((*((*(array::Array::<Ptr>::at(
                        obj_type.add(AS_C_OBJECT_TYPE_PROPERTIES),
                        n_2,
                    ))
                    .cast::<Ptr>())
                    .add(AS_C_OBJECT_PROPERTY_BYTE_OFFSET))
                    .cast::<i32>()
                        == (offset as i32))
                        && !((*((*(array::Array::<Ptr>::at(
                            obj_type.add(AS_C_OBJECT_TYPE_PROPERTIES),
                            n_2,
                        ))
                        .cast::<Ptr>())
                        .add(AS_C_OBJECT_PROPERTY_COMPOSITE_OFFSET))
                        .cast::<i32>()
                            != 0i32)
                            || *((*(array::Array::<Ptr>::at(
                                obj_type.add(AS_C_OBJECT_TYPE_PROPERTIES),
                                n_2,
                            ))
                            .cast::<Ptr>())
                            .add(AS_C_OBJECT_PROPERTY_IS_COMPOSITE_INDIRECT))
                            .cast::<bool>()))
                    {
                        obj_prop = *(array::Array::<Ptr>::at(
                            obj_type.add(AS_C_OBJECT_TYPE_PROPERTIES),
                            n_2,
                        ))
                        .cast::<Ptr>();
                    }
                }
                n_2 = n_2.wrapping_add(1u32);
            }
        }

        // Remember if this is a composite property as the next call will then be for the same property
        if ((*obj_prop
            .add(AS_C_OBJECT_PROPERTY_COMPOSITE_OFFSET)
            .cast::<i32>()
            != 0i32)
            || *obj_prop
                .add(AS_C_OBJECT_PROPERTY_IS_COMPOSITE_INDIRECT)
                .cast::<bool>())
        {
            *composite = true;
        }
        // Now check if the same property has already been accessed
        {
            let mut n_3: u32 = (0i32 as u32);
            while (n_3 < array::get_length(this.add(AS_C_WRITER_USED_OBJECT_PROPERTIES))) {
                {
                    if ((*((super::array::raw_at::<16>(
                        this.add(AS_C_WRITER_USED_OBJECT_PROPERTIES),
                        n_3,
                    ))
                    .add(S_OBJ_PROP_OBJ_TYPE_2))
                    .cast::<Ptr>()
                        == obj_type)
                        && (*((super::array::raw_at::<16>(
                            this.add(AS_C_WRITER_USED_OBJECT_PROPERTIES),
                            n_3,
                        ))
                        .add(S_OBJ_PROP_PROP_2))
                        .cast::<Ptr>()
                            == obj_prop))
                    {
                        return (n_3 as i32);
                    }
                }
                n_3 = n_3.wrapping_add(1u32);
            }
        }
        // Insert the new property
        let mut prop_storage = std::pin::pin!(Storage::<16>::new(None));
        let prop = prop_storage.create(|dst| {
            {
                zero_bytes(dst, 16);
                *dst.add(S_OBJ_PROP_OBJ_TYPE_2).cast::<Ptr>() = obj_type;
                *dst.add(S_OBJ_PROP_PROP_2).cast::<Ptr>() = obj_prop;
            };
        });
        super::array::Array::<super::array::Record<16>>::push_last(
            this.add(AS_C_WRITER_USED_OBJECT_PROPERTIES),
            prop,
        );
        (array::get_length(this.add(AS_C_WRITER_USED_OBJECT_PROPERTIES)) as i32).wrapping_sub(1i32)
    }
}

// asCWriter::FindFunctionIndex
#[unsafe(export_name = "_ZN9asCWriter17FindFunctionIndexEP17asCScriptFunction")]
pub(crate) unsafe extern "C" fn as_c_writer_find_function_index(this: Ptr, mut func: Ptr) -> i32 {
    unsafe {
        {
            let mut n: u32 = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_WRITER_USED_FUNCTIONS))) {
                {
                    if (*(array::Array::<Ptr>::at(this.add(AS_C_WRITER_USED_FUNCTIONS), n))
                        .cast::<Ptr>()
                        == func)
                    {
                        return (n as i32);
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        array::Array::<Ptr>::push_last(
            this.add(AS_C_WRITER_USED_FUNCTIONS),
            (&raw mut func).cast::<u8>(),
        );
        (array::get_length(this.add(AS_C_WRITER_USED_FUNCTIONS)) as i32).wrapping_sub(1i32)
    }
}

// asCWriter::FindTypeIdIdx
#[unsafe(export_name = "_ZN9asCWriter13FindTypeIdIdxEi")]
pub(crate) unsafe extern "C" fn as_c_writer_find_type_id_idx(this: Ptr, mut type_id: i32) -> i32 {
    unsafe {
        let mut n: u32 = 0u32;
        {
            n = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_WRITER_USED_TYPE_IDS))) {
                {
                    if (*(array::Array::<i32>::at(this.add(AS_C_WRITER_USED_TYPE_IDS), n))
                        .cast::<i32>()
                        == type_id)
                    {
                        return (n as i32);
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        array::Array::<i32>::push_last(
            this.add(AS_C_WRITER_USED_TYPE_IDS),
            (&raw mut type_id).cast::<u8>(),
        );
        (array::get_length(this.add(AS_C_WRITER_USED_TYPE_IDS)) as i32).wrapping_sub(1i32)
    }
}

// asCWriter::FindTypeInfoIdx
#[unsafe(export_name = "_ZN9asCWriter15FindTypeInfoIdxEP11asCTypeInfo")]
pub(crate) unsafe extern "C" fn as_c_writer_find_type_info_idx(this: Ptr, mut obj: Ptr) -> i32 {
    unsafe {
        let mut n: u32 = 0u32;
        {
            n = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_WRITER_USED_TYPES))) {
                {
                    if (*(array::Array::<Ptr>::at(this.add(AS_C_WRITER_USED_TYPES), n))
                        .cast::<Ptr>()
                        == obj)
                    {
                        return (n as i32);
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        array::Array::<Ptr>::push_last(
            this.add(AS_C_WRITER_USED_TYPES),
            (&raw mut obj).cast::<u8>(),
        );
        (array::get_length(this.add(AS_C_WRITER_USED_TYPES)) as i32).wrapping_sub(1i32)
    }
}

// asCWriter member lifetime follows declaration order, reversed on destruction.
#[unsafe(export_name = "_ZN9asCWriterD1Ev")]
pub(super) unsafe extern "C" fn dispose_as_c_writer(this: Ptr) {
    unsafe {
        super::array::Array::<Ptr>::destroy(this.add(560));
        super::array::Array::<super::array::Record<16>>::destroy(this.add(528));
        super::array::Array::<i32>::destroy(this.add(496));
        super::array::Array::<i32>::destroy(this.add(464));
        super::array::Array::<i32>::destroy(this.add(432));
        super::map::Map::<super::map::Text, i32>::dispose(this.add(352));
        super::array::Array::<super::array::Text>::destroy(this.add(320));
        super::array::Array::<super::array::DataType>::destroy(this.add(288));
        super::array::Array::<Ptr>::destroy(this.add(256));
        super::map::Map::<Ptr, i32>::dispose(this.add(192));
        super::array::Array::<Ptr>::destroy(this.add(160));
        super::array::Array::<Ptr>::destroy(this.add(128));
        super::array::Array::<Ptr>::destroy(this.add(96));
        super::array::Array::<Ptr>::destroy(this.add(64));
        super::array::Array::<i32>::destroy(this.add(32));
    }
}
#[unsafe(export_name = "_ZN9asCWriterD2Ev")]
unsafe extern "C" fn base_dispose_as_c_writer(this: Ptr) {
    unsafe { dispose_as_c_writer(this) }
}

// asCReader member lifetime follows declaration order, reversed on destruction.
#[unsafe(export_name = "_ZN9asCReaderD1Ev")]
pub(super) unsafe extern "C" fn dispose_as_c_reader(this: Ptr) {
    unsafe {
        super::array::Array::<Ptr>::destroy(this.add(512));
        super::map::Map::<Ptr, bool>::dispose(this.add(448));
        super::map::Map::<Ptr, bool>::dispose(this.add(384));
        super::array::Array::<super::array::Record<16>>::destroy(this.add(352));
        super::array::Array::<i32>::destroy(this.add(320));
        super::array::Array::<i32>::destroy(this.add(288));
        super::array::Array::<super::array::Text>::destroy(this.add(256));
        super::array::Array::<super::array::DataType>::destroy(this.add(224));
        super::array::Array::<Ptr>::destroy(this.add(192));
        super::array::Array::<Ptr>::destroy(this.add(160));
        super::array::Array::<Ptr>::destroy(this.add(128));
        super::array::Array::<Ptr>::destroy(this.add(96));
        super::array::Array::<Ptr>::destroy(this.add(64));
        super::array::Array::<i32>::destroy(this.add(32));
    }
}
#[unsafe(export_name = "_ZN9asCReaderD2Ev")]
unsafe extern "C" fn base_dispose_as_c_reader(this: Ptr) {
    unsafe { dispose_as_c_reader(this) }
}
