//! Altered Rust implementation of AngelScript 2.32 as_scriptfunction.cpp.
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
#[path = "scriptfunction/lifetime.rs"]
pub(super) mod lifetime;
#[path = "scriptfunction/pattern.rs"]
pub(super) mod pattern;
const AS_C_SCRIPT_ENGINE_FUNCTION_BEHAVIOURS: usize = 624;
const AS_C_TYPE_INFO_ENGINE: usize = 64;
const AS_C_TYPE_INFO_FLAGS: usize = 48;
const AS_C_TYPE_INFO_NAME: usize = 8;
const AS_C_SCRIPT_ENGINE_REGISTERED_GLOBAL_FUNCS: usize = 1360;
const AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS: usize = 1928;
const AS_C_SCRIPT_FUNCTION_NAME: usize = 72;
const AS_C_SCRIPT_FUNCTION_RETURN_TYPE: usize = 96;
const AS_C_SCRIPT_FUNCTION_FUNC_FOR_DELEGATE: usize = 304;
const AS_C_SCRIPT_FUNCTION_OBJ_FOR_DELEGATE: usize = 296;
const AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES: usize = 120;
const AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS: usize = 184;
const AS_C_SCRIPT_FUNCTION_DONT_CLEAN_UP_ON_EXCEPTION: usize = 328;
const AS_C_SCRIPT_FUNCTION_SYS_FUNC_INTF: usize = 336;
const AS_S_SYSTEM_FUNCTION_INTERFACE_AUXILIARY: usize = 88;
const AS_C_SCRIPT_FUNCTION_OBJECT_TYPE: usize = 256;
const AS_C_SCRIPT_FUNCTION_LIST_PATTERN: usize = 312;
const AS_S_LIST_PATTERN_NODE_NEXT: usize = 16;
const AS_C_SCRIPT_NODE_FIRST_CHILD: usize = 48;
const AS_C_SCRIPT_NODE_NODE_TYPE: usize = 0;
const AS_C_SCRIPT_NODE_TOKEN_POS: usize = 8;
const AS_C_SCRIPT_NODE_TOKEN_LENGTH: usize = 16;
const AS_C_SCRIPT_FUNCTION_ENGINE: usize = 24;
const AS_C_SCRIPT_ENGINE_DEFAULT_NAMESPACE: usize = 5032;
const AS_C_SCRIPT_NODE_NEXT: usize = 32;
const AS_C_SCRIPT_FUNCTION_FUNC_TYPE: usize = 272;
const AS_C_SCRIPT_FUNCTION_EXTERNAL_REF_COUNT: usize = 8;
const AS_C_SCRIPT_FUNCTION_INTERNAL_REF_COUNT: usize = 12;
const AS_C_SCRIPT_FUNCTION_SCRIPT_DATA: usize = 320;
const AS_C_SCRIPT_FUNCTION_MODULE: usize = 32;
const AS_C_SCRIPT_FUNCTION_SIGNATURE_ID: usize = 264;
const AS_C_SCRIPT_FUNCTION_VF_TABLE_IDX: usize = 332;
const AS_C_SCRIPT_FUNCTION_GC_FLAG: usize = 16;
const AS_C_SCRIPT_FUNCTION_USER_DATA: usize = 40;
const AS_C_SCRIPT_FUNCTION_ID: usize = 268;
const AS_C_SCRIPT_FUNCTION_ACCESS_MASK: usize = 276;
const AS_C_SCRIPT_ENGINE_NAME_SPACES: usize = 5256;
pub(super) const AS_C_SCRIPT_FUNCTION_NAME_SPACE: usize = 280;
const AS_C_SCRIPT_FUNCTION_FUNCDEF_TYPE: usize = 288;
const AS_C_SCRIPT_ENGINE_GC: usize = 4432;
const SCRIPT_FUNCTION_DATA_STACK_NEEDED: usize = 144;
const SCRIPT_FUNCTION_DATA_VARIABLE_SPACE: usize = 32;
const SCRIPT_FUNCTION_DATA_SCRIPT_SECTION_IDX: usize = 224;
const SCRIPT_FUNCTION_DATA_DECLARED_AT: usize = 228;
const SCRIPT_FUNCTION_DATA_JIT_FUNCTION: usize = 152;
const SCRIPT_FUNCTION_DATA_VARIABLES: usize = 160;
const SCRIPT_FUNCTION_DATA_BYTE_CODE: usize = 0;
const AS_C_SCRIPT_ENGINE_CLEAN_FUNCTION_FUNCS: usize = 5440;
const S_FUNCTION_CLEAN_TYPE: usize = 0;
const S_FUNCTION_CLEAN_CLEAN_FUNC: usize = 8;
const AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS: usize = 216;
const AS_C_FUNCDEF_TYPE_FUNCDEF: usize = 120;
const AS_C_MODULE_NAME: usize = 8;
const AS_S_NAME_SPACE_NAME: usize = 0;
const AS_C_SCRIPT_FUNCTION_TRAITS: usize = 248;
const AS_C_TYPE_INFO_NAME_SPACE: usize = 32;
const AS_C_FUNCDEF_TYPE_PARENT_CLASS: usize = 128;
const AS_C_SCRIPT_FUNCTION_PARAMETER_NAMES: usize = 152;
const AS_S_LIST_PATTERN_NODE_TYPE: usize = 8;
const AS_S_LIST_PATTERN_DATA_TYPE_NODE_DATA_TYPE: usize = 24;
const SCRIPT_FUNCTION_DATA_LINE_NUMBERS: usize = 192;
const SCRIPT_FUNCTION_DATA_SECTION_IDXS: usize = 232;
const AS_S_SCRIPT_VARIABLE_NAME: usize = 0;
const AS_S_SCRIPT_VARIABLE_TYPE: usize = 24;
const AS_C_THREAD_LOCAL_DATA_STRING: usize = 32;
const AS_S_SCRIPT_VARIABLE_STACK_OFFSET: usize = 48;
const AS_S_SCRIPT_VARIABLE_DECLARED_AT_PROGRAM_POS: usize = 52;
const SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_POS: usize = 72;
const SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_TYPES: usize = 40;
const AS_C_SCRIPT_ENGINE_SIGNATURE_IDS: usize = 1992;
const AS_C_SCRIPT_ENGINE_STRING_FACTORY: usize = 1576;
const AS_C_GLOBAL_PROPERTY_ID: usize = 48;
const AS_C_SCRIPT_ENGINE_JIT_COMPILER: usize = 5248;
const AS_C_SCRIPT_ENGINE_SCRIPT_SECTION_NAMES: usize = 4336;
const AS_C_CONFIG_GROUP_GROUP_NAME: usize = 0;
const AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK: usize = 5536;
const AS_C_SCRIPT_ENGINE_VAR_ADDRESS_MAP: usize = 1864;
const AS_S_MAP_NODE_VALUE: usize = 40;
const AS_OBJ_REF: u32 = 1u32;
const AS_OBJ_GC: u32 = 4u32;
const AS_BEHAVE_ADDREF: u32 = 5u32;
const AS_CALL_THISCALL: u32 = 3u32;
const AS_BEHAVE_RELEASE: u32 = 6u32;
const AS_BEHAVE_GETREFCOUNT: u32 = 9u32;
const AS_BEHAVE_SETGCFLAG: u32 = 10u32;
const AS_BEHAVE_GETGCFLAG: u32 = 11u32;
const AS_BEHAVE_ENUMREFS: u32 = 12u32;
const AS_BEHAVE_RELEASEREFS: u32 = 13u32;
const AS_CALL_CDECL: u32 = 0u32;
const AS_FUNC_DELEGATE: i32 = 6i32;
const AS_INVALID_ARG: i32 = -5i32;
const AS_LPT_START: u32 = 2u32;
const AS_LPT_END: u32 = 3u32;
const SN_IDENTIFIER: u32 = 5u32;
const AS_LPT_REPEAT: u32 = 0u32;
const AS_LPT_REPEAT_SAME: u32 = 1u32;
const SN_DATA_TYPE: u32 = 4u32;
const SN_LIST_PATTERN: u32 = 42u32;
const AS_FUNC_SCRIPT: i32 = 1i32;
const AS_FUNC_DUMMY: i32 = -1i32;
const TT_VOID: u32 = 80u32;
const AS_TRAIT_CONST: u32 = 4u32;
const AS_TRAIT_PRIVATE: u32 = 8u32;
const AS_TRAIT_PROTECTED: u32 = 16u32;
const AS_OBJ_VALUE: u32 = 2u32;
const AS_BEHAVE_CONSTRUCT: u32 = 0u32;
const AS_BEHAVE_FACTORY: u32 = 3u32;
const AS_BEHAVE_DESTRUCT: u32 = 2u32;
const AS_TM_INREF: u32 = 1u32;
const AS_TM_OUTREF: u32 = 2u32;
const AS_TM_INOUTREF: u32 = 3u32;
const AS_LPT_TYPE: u32 = 4u32;
const AS_NOT_SUPPORTED: i32 = -7i32;
const AS_SUCCESS: i32 = 0i32;
const AS_BC_OBJTYPE: u32 = 75u32;
const AS_BC_FREE: u32 = 65u32;
const AS_BC_REFCPY: u32 = 69u32;
const AS_BC_REF_CPY_V: u32 = 186u32;
const AS_BC_ALLOC: u32 = 64u32;
const AS_BC_PGA: u32 = 98u32;
const AS_BC_PSH_G_PTR: u32 = 1u32;
const AS_BC_LDG: u32 = 96u32;
const AS_BC_PSH_G4: u32 = 7u32;
const AS_BC_LD_G_RD_R4: u32 = 8u32;
const AS_BC_CPY_GTO_V4: u32 = 87u32;
const AS_BC_CPY_VTO_G4: u32 = 84u32;
const AS_BC_SET_G4: u32 = 136u32;
const AS_BC_CALLSYS: u32 = 61u32;
const AS_BC_CALL: u32 = 9u32;
const AS_BC_CALLINTF: u32 = 139u32;
const AS_BC_FUNC_PTR: u32 = 177u32;
const AS_TM_CONST: u32 = 4u32;
const AS_TM_NONE: u32 = 0u32;
const AS_FUNC_FUNCDEF: i32 = 4i32;
const AS_BC_JIT_ENTRY: u32 = 175u32;
const AS_MSGTYPE_WARNING: u32 = 1u32;
const AS_FUNC_SYSTEM: i32 = 0i32;
const AS_OBJ_SHARED: u32 = 4194304u32;
const AS_TRAIT_SHARED: u32 = 128u32;
const AS_TRAIT_FINAL: u32 = 32u32;
const AS_TRAIT_OVERRIDE: u32 = 64u32;
mod ffi {
    use super::Ptr;
    unsafe extern "C" {
        #[link_name = "_ZN17asCScriptFunctionC1EP15asCScriptEngineP9asCModule11asEFuncType"]
        pub(super) fn init_as_c_script_function(object: Ptr, a0: Ptr, a1: Ptr, a2: i32);
        #[link_name = "_ZN19asCGarbageCollector19AddScriptObjectToGCEPvP13asCObjectType"]
        pub(super) fn as_c_garbage_collector_add_script_object_to_gc(
            object: Ptr,
            a0: Ptr,
            a1: Ptr,
        ) -> i32;
    }
}
// RegisterScriptFunction
#[unsafe(export_name = "_Z22RegisterScriptFunctionP15asCScriptEngine")]
pub(crate) unsafe extern "C" fn register_script_function(mut engine: Ptr) {
    unsafe {
        // Register the gc behaviours for the script functions
        let mut r: i32 = 0i32;
        {
            r;
        };
        *engine
            .add(AS_C_SCRIPT_ENGINE_FUNCTION_BEHAVIOURS)
            .add(AS_C_TYPE_INFO_ENGINE)
            .cast::<Ptr>() = engine;
        *engine
            .add(AS_C_SCRIPT_ENGINE_FUNCTION_BEHAVIOURS)
            .add(AS_C_TYPE_INFO_FLAGS)
            .cast::<u32>() = (((AS_OBJ_REF as i32) | (AS_OBJ_GC as i32)) as u32);
        super::as_string::assign_c(
            engine
                .add(AS_C_SCRIPT_ENGINE_FUNCTION_BEHAVIOURS)
                .add(AS_C_TYPE_INFO_NAME),
            c_text(c"$func"),
        );
        {
            let mut tmp = std::pin::pin!(Storage::<40>::new(None));
            r = super::as_scriptengine::as_c_script_engine_register_behaviour_to_object_type(
                engine,
                engine.add(AS_C_SCRIPT_ENGINE_FUNCTION_BEHAVIOURS),
                AS_BEHAVE_ADDREF,
                c_text(c"void f()"),
                tmp.create(|dst| {
                    super::callable::virtual_method(dst, 1);
                }),
                AS_CALL_THISCALL,
                null_mut::<u8>(),
                0,
                false,
            );
        }

        {
            let mut tmp_2 = std::pin::pin!(Storage::<40>::new(None));
            r = super::as_scriptengine::as_c_script_engine_register_behaviour_to_object_type(
                engine,
                engine.add(AS_C_SCRIPT_ENGINE_FUNCTION_BEHAVIOURS),
                AS_BEHAVE_RELEASE,
                c_text(c"void f()"),
                tmp_2.create(|dst| {
                    super::callable::virtual_method(dst, 2);
                }),
                AS_CALL_THISCALL,
                null_mut::<u8>(),
                0,
                false,
            );
        }

        {
            let mut tmp_3 = std::pin::pin!(Storage::<40>::new(None));
            r = super::as_scriptengine::as_c_script_engine_register_behaviour_to_object_type(
                engine,
                engine.add(AS_C_SCRIPT_ENGINE_FUNCTION_BEHAVIOURS),
                AS_BEHAVE_GETREFCOUNT,
                c_text(c"int f()"),
                tmp_3.create(|dst| {
                    super::callable::direct_method(dst, as_c_script_function_get_ref_count as Ptr);
                }),
                AS_CALL_THISCALL,
                null_mut::<u8>(),
                0,
                false,
            );
        }

        {
            let mut tmp_4 = std::pin::pin!(Storage::<40>::new(None));
            r = super::as_scriptengine::as_c_script_engine_register_behaviour_to_object_type(
                engine,
                engine.add(AS_C_SCRIPT_ENGINE_FUNCTION_BEHAVIOURS),
                AS_BEHAVE_SETGCFLAG,
                c_text(c"void f()"),
                tmp_4.create(|dst| {
                    super::callable::direct_method(dst, as_c_script_function_set_flag as Ptr);
                }),
                AS_CALL_THISCALL,
                null_mut::<u8>(),
                0,
                false,
            );
        }

        {
            let mut tmp_5 = std::pin::pin!(Storage::<40>::new(None));
            r = super::as_scriptengine::as_c_script_engine_register_behaviour_to_object_type(
                engine,
                engine.add(AS_C_SCRIPT_ENGINE_FUNCTION_BEHAVIOURS),
                AS_BEHAVE_GETGCFLAG,
                c_text(c"bool f()"),
                tmp_5.create(|dst| {
                    super::callable::direct_method(dst, as_c_script_function_get_flag as Ptr);
                }),
                AS_CALL_THISCALL,
                null_mut::<u8>(),
                0,
                false,
            );
        }

        {
            let mut tmp_6 = std::pin::pin!(Storage::<40>::new(None));
            r = super::as_scriptengine::as_c_script_engine_register_behaviour_to_object_type(
                engine,
                engine.add(AS_C_SCRIPT_ENGINE_FUNCTION_BEHAVIOURS),
                AS_BEHAVE_ENUMREFS,
                c_text(c"void f(int&in)"),
                tmp_6.create(|dst| {
                    super::callable::direct_method(
                        dst,
                        as_c_script_function_enum_references as Ptr,
                    );
                }),
                AS_CALL_THISCALL,
                null_mut::<u8>(),
                0,
                false,
            );
        }

        {
            let mut tmp_7 = std::pin::pin!(Storage::<40>::new(None));
            r = super::as_scriptengine::as_c_script_engine_register_behaviour_to_object_type(
                engine,
                engine.add(AS_C_SCRIPT_ENGINE_FUNCTION_BEHAVIOURS),
                AS_BEHAVE_RELEASEREFS,
                c_text(c"void f(int&in)"),
                tmp_7.create(|dst| {
                    super::callable::direct_method(
                        dst,
                        as_c_script_function_release_all_handles as Ptr,
                    );
                }),
                AS_CALL_THISCALL,
                null_mut::<u8>(),
                0,
                false,
            );
        }

        {
            let mut tmp_8 = std::pin::pin!(Storage::<40>::new(None));
            r = super::dispatch::c_script_engine_register_global_function(
                engine,
                c_text(c"void f(int &in, int &in)"),
                tmp_8.create(|dst| {
                    super::callable::function(dst, create_delegate as *const () as Ptr);
                }),
                AS_CALL_CDECL,
            );
        }

        // Rename the function so that it cannot be called manually by the script
        let mut idx: i32 = super::symbols::index(
            engine.add(AS_C_SCRIPT_ENGINE_REGISTERED_GLOBAL_FUNCS),
            *(array::Array::<Ptr>::at(engine.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS), (r as u32)))
                .cast::<Ptr>(),
        );
        super::symbols::erase::<280, 72>(
            engine.add(AS_C_SCRIPT_ENGINE_REGISTERED_GLOBAL_FUNCS),
            (idx as u32),
        );
        super::as_string::assign_c(
            (*(array::Array::<Ptr>::at(
                engine.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                (r as u32),
            ))
            .cast::<Ptr>())
            .add(AS_C_SCRIPT_FUNCTION_NAME),
            c_text(c"$dlgte"),
        );
        super::symbols::put::<280, 72>(
            engine.add(AS_C_SCRIPT_ENGINE_REGISTERED_GLOBAL_FUNCS),
            *(array::Array::<Ptr>::at(engine.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS), (r as u32)))
                .cast::<Ptr>(),
        );
        // Change the return type so the VM will know the function really returns a handle
        {
            let mut tmp_9 = std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
            super::as_datatype::as_c_data_type_assign(
                (*(array::Array::<Ptr>::at(
                    engine.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                    (r as u32),
                ))
                .cast::<Ptr>())
                .add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE),
                tmp_9.create(|dst| {
                    super::as_datatype::named(
                        dst,
                        engine.add(AS_C_SCRIPT_ENGINE_FUNCTION_BEHAVIOURS),
                        false,
                    );
                }),
            );
        }
        super::as_datatype::make_handle(
            (*(array::Array::<Ptr>::at(
                engine.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                (r as u32),
            ))
            .cast::<Ptr>())
            .add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE),
            true,
        );
    }
}

// CreateDelegate
#[unsafe(export_name = "_Z14CreateDelegateP17asCScriptFunctionPv")]
pub(crate) unsafe extern "C" fn create_delegate(mut func: Ptr, mut obj: Ptr) -> Ptr {
    unsafe {
        if (func.is_null() || obj.is_null()) {
            // TODO: delegate: Should set script exception
            return null_mut::<u8>();
        }
        // Create an instance of a asCScriptFunction with the type asFUNC_DELEGATE
        // The delegate shouldn't have a function id and is not added to the engine->scriptFunctions
        let mut delegate: Ptr = {
            let placement = as_memory::allocate(344u64);
            ffi::init_as_c_script_function(
                placement,
                super::dispatch::c_script_function_get_engine(func),
                null_mut::<u8>(),
                AS_FUNC_DELEGATE,
            );
            placement
        };
        if (!delegate.is_null()) {
            self::as_c_script_function_make_delegate(delegate, func, obj);
        }
        delegate
    }
}

// asCScriptFunction::MakeDelegate

// internal
#[unsafe(export_name = "_ZN17asCScriptFunction12MakeDelegateEPS_Pv")]
pub(crate) unsafe extern "C" fn as_c_script_function_make_delegate(
    this: Ptr,
    mut func: Ptr,
    mut obj: Ptr,
) {
    unsafe {
        // Increase the reference of the function and object
        super::dispatch::c_script_function_add_ref(func);
        *this
            .add(AS_C_SCRIPT_FUNCTION_FUNC_FOR_DELEGATE)
            .cast::<Ptr>() = func;
        super::dispatch::i_script_engine_add_ref_script_object(
            super::dispatch::c_script_function_get_engine(func),
            obj,
            super::dispatch::c_script_function_get_object_type(func),
        );
        *this
            .add(AS_C_SCRIPT_FUNCTION_OBJ_FOR_DELEGATE)
            .cast::<Ptr>() = obj;
        // The return type and parameters are copied from the delegated method to this object
        // TODO: optimize: Do we really need to copy? Whenever requested the delegate can simply return the delegated methods' info directly
        array::Array::<array::DataType>::assign(
            this.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
            func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
        );
        super::as_datatype::as_c_data_type_assign(
            this.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE),
            func.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE),
        );
        array::Array::<u32>::assign(
            this.add(AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS),
            func.add(AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS),
        );
        // The delegate doesn't own the parameters as it will only forward them to the real method
        // so the exception handler must not clean up the parameters for the delegate
        *this
            .add(AS_C_SCRIPT_FUNCTION_DONT_CLEAN_UP_ON_EXCEPTION)
            .cast::<bool>() = true;
    }
}

// asCScriptFunction::GetAuxiliary

// interface
#[unsafe(export_name = "_ZNK17asCScriptFunction12GetAuxiliaryEv")]
unsafe extern "C" fn as_c_script_function_get_auxiliary(this: Ptr) -> Ptr {
    unsafe {
        if (!(*this.add(AS_C_SCRIPT_FUNCTION_SYS_FUNC_INTF).cast::<Ptr>()).is_null()) {
            return *((*this.add(AS_C_SCRIPT_FUNCTION_SYS_FUNC_INTF).cast::<Ptr>())
                .add(AS_S_SYSTEM_FUNCTION_INTERFACE_AUXILIARY))
            .cast::<Ptr>();
        }
        null_mut::<u8>()
    }
}

// asCScriptFunction::GetDelegateObject

// interface
#[unsafe(export_name = "_ZNK17asCScriptFunction17GetDelegateObjectEv")]
unsafe extern "C" fn as_c_script_function_get_delegate_object(this: Ptr) -> Ptr {
    unsafe {
        *this
            .add(AS_C_SCRIPT_FUNCTION_OBJ_FOR_DELEGATE)
            .cast::<Ptr>()
    }
}

// asCScriptFunction::GetDelegateObjectType

// interface
#[unsafe(export_name = "_ZNK17asCScriptFunction21GetDelegateObjectTypeEv")]
unsafe extern "C" fn as_c_script_function_get_delegate_object_type(this: Ptr) -> Ptr {
    unsafe {
        if ((*this
            .add(AS_C_SCRIPT_FUNCTION_OBJ_FOR_DELEGATE)
            .cast::<Ptr>())
        .is_null()
            || (*this
                .add(AS_C_SCRIPT_FUNCTION_FUNC_FOR_DELEGATE)
                .cast::<Ptr>())
            .is_null())
        {
            return null_mut::<u8>();
        }
        *((*this
            .add(AS_C_SCRIPT_FUNCTION_FUNC_FOR_DELEGATE)
            .cast::<Ptr>())
        .add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE))
        .cast::<Ptr>()
    }
}

// asCScriptFunction::GetDelegateFunction

// interface
#[unsafe(export_name = "_ZNK17asCScriptFunction19GetDelegateFunctionEv")]
unsafe extern "C" fn as_c_script_function_get_delegate_function(this: Ptr) -> Ptr {
    unsafe {
        *this
            .add(AS_C_SCRIPT_FUNCTION_FUNC_FOR_DELEGATE)
            .cast::<Ptr>()
    }
}

// asCScriptFunction::RegisterListPattern

// internal
#[unsafe(export_name = "_ZN17asCScriptFunction19RegisterListPatternEPKcP13asCScriptNode")]
pub(crate) unsafe extern "C" fn as_c_script_function_register_list_pattern(
    this: Ptr,
    mut decl: Ptr,
    mut list_nodes: Ptr,
) -> i32 {
    unsafe {
        if list_nodes.is_null() {
            return AS_INVALID_ARG;
        }
        // Build the representation of the list pattern from the script nodes
        let mut node: Ptr = null_mut::<u8>();
        *this.add(AS_C_SCRIPT_FUNCTION_LIST_PATTERN).cast::<Ptr>() = {
            let placement = as_memory::allocate(24u64);
            super::dynamic::pattern(placement, AS_LPT_START);
            placement
        };
        node = *this.add(AS_C_SCRIPT_FUNCTION_LIST_PATTERN).cast::<Ptr>();
        // Recursively parse the child
        let mut r: i32 = self::as_c_script_function_parse_list_pattern(
            this,
            (&raw mut node).cast::<u8>(),
            decl,
            list_nodes,
        );
        *node.add(AS_S_LIST_PATTERN_NODE_NEXT).cast::<Ptr>() = {
            let placement = as_memory::allocate(24u64);
            super::dynamic::pattern(placement, AS_LPT_END);
            placement
        };
        r
    }
}

// asCScriptFunction::ParseListPattern

// internal
#[unsafe(export_name = "_ZN17asCScriptFunction16ParseListPatternERP18asSListPatternNodePKcP13asCScriptNode")]
pub(crate) unsafe extern "C" fn as_c_script_function_parse_list_pattern(
    this: Ptr,
    mut target: Ptr,
    mut decl: Ptr,
    mut list_nodes: Ptr,
) -> i32 {
    unsafe {
        let mut node: Ptr = *target.cast::<Ptr>();
        list_nodes = *list_nodes.add(AS_C_SCRIPT_NODE_FIRST_CHILD).cast::<Ptr>();
        while (!list_nodes.is_null()) {
            if ((*list_nodes.add(AS_C_SCRIPT_NODE_NODE_TYPE).cast::<u32>() as i32)
                == (SN_IDENTIFIER as i32))
            {
                let mut token_storage =
                    std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                let token = token_storage.create(|dst| {
                    super::as_string::from_bytes(
                        dst,
                        array_element::<1>(
                            decl,
                            *list_nodes.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>() as isize,
                        ),
                        *list_nodes.add(AS_C_SCRIPT_NODE_TOKEN_LENGTH).cast::<u64>(),
                    );
                });
                if (super::as_string::eq_c(token, c_text(c"repeat"))) {
                    *node.add(AS_S_LIST_PATTERN_NODE_NEXT).cast::<Ptr>() = {
                        let placement = as_memory::allocate(24u64);
                        super::dynamic::pattern(placement, AS_LPT_REPEAT);
                        placement
                    };
                    node = *node.add(AS_S_LIST_PATTERN_NODE_NEXT).cast::<Ptr>();
                } else {
                    if (super::as_string::eq_c(token, c_text(c"repeat_same"))) {
                        // TODO: list: Should make sure this is a sub-list
                        *node.add(AS_S_LIST_PATTERN_NODE_NEXT).cast::<Ptr>() = {
                            let placement = as_memory::allocate(24u64);
                            super::dynamic::pattern(placement, AS_LPT_REPEAT_SAME);
                            placement
                        };
                        node = *node.add(AS_S_LIST_PATTERN_NODE_NEXT).cast::<Ptr>();
                    }
                }
            } else {
                if ((*list_nodes.add(AS_C_SCRIPT_NODE_NODE_TYPE).cast::<u32>() as i32)
                    == (SN_DATA_TYPE as i32))
                {
                    let mut dt_storage =
                        std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
                    let dt = dt_storage.create(|dst| {
                        super::as_datatype::init(dst);
                    });
                    let mut builder_storage = std::pin::pin!(Storage::<496>::new(Some(
                        super::as_builder::dispose_as_c_builder
                    )));
                    let builder = builder_storage.create(|dst| {
                        super::as_builder::construct_as_c_builder(
                            dst,
                            *this.add(AS_C_SCRIPT_FUNCTION_ENGINE).cast::<Ptr>(),
                            null_mut::<u8>(),
                        );
                    });
                    let mut code_storage = std::pin::pin!(Storage::<88>::new(Some(
                        super::as_scriptcode::dispose_as_c_script_code
                    )));
                    let code = code_storage.create(|dst| {
                        super::as_scriptcode::construct_as_c_script_code(dst);
                    });
                    super::as_scriptcode::as_c_script_code_set_code_2(
                        code,
                        c_text(c""),
                        decl,
                        (0i32 as u64),
                        false,
                    );
                    {
                        let mut tmp =
                            std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
                        super::as_datatype::as_c_data_type_assign(
                            dt,
                            tmp.create(|dst| {
                                super::as_builder::as_c_builder_create_data_type_from_node(
                                    dst,
                                    builder,
                                    list_nodes,
                                    code,
                                    *((*this.add(AS_C_SCRIPT_FUNCTION_ENGINE).cast::<Ptr>())
                                        .add(AS_C_SCRIPT_ENGINE_DEFAULT_NAMESPACE))
                                    .cast::<Ptr>(),
                                    false,
                                    super::as_typeinfo::cast_to_object_type(
                                        super::as_datatype::info(
                                            this.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE),
                                        ),
                                    ),
                                    true,
                                    NULL,
                                );
                            }),
                        );
                    }
                    *node.add(AS_S_LIST_PATTERN_NODE_NEXT).cast::<Ptr>() = {
                        let placement = as_memory::allocate(48u64);
                        super::dynamic::typed_pattern(placement, dt);
                        placement
                    };
                    node = *node.add(AS_S_LIST_PATTERN_NODE_NEXT).cast::<Ptr>();
                } else {
                    if ((*list_nodes.add(AS_C_SCRIPT_NODE_NODE_TYPE).cast::<u32>() as i32)
                        == (SN_LIST_PATTERN as i32))
                    {
                        *node.add(AS_S_LIST_PATTERN_NODE_NEXT).cast::<Ptr>() = {
                            let placement = as_memory::allocate(24u64);
                            super::dynamic::pattern(placement, AS_LPT_START);
                            placement
                        };
                        node = *node.add(AS_S_LIST_PATTERN_NODE_NEXT).cast::<Ptr>();
                        // Recursively parse the child
                        let mut r: i32 = self::as_c_script_function_parse_list_pattern(
                            this,
                            (&raw mut node).cast::<u8>(),
                            decl,
                            list_nodes,
                        );
                        if (r < 0i32) {
                            return r;
                        }
                        *node.add(AS_S_LIST_PATTERN_NODE_NEXT).cast::<Ptr>() = {
                            let placement = as_memory::allocate(24u64);
                            super::dynamic::pattern(placement, AS_LPT_END);
                            placement
                        };
                        node = *node.add(AS_S_LIST_PATTERN_NODE_NEXT).cast::<Ptr>();
                    } else {
                        return 1i32.wrapping_neg();
                    }
                }
            }
            list_nodes = *list_nodes.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
        }
        *target.cast::<Ptr>() = node;
        0i32
    }
}

// asCScriptFunction::asCScriptFunction

// internal
unsafe fn initialize_as_c_script_function_as_c_script_function(
    this: Ptr,
    mut engine: Ptr,
    mut mod_value: Ptr,
    mut func_type: i32,
) {
    unsafe {
        *this.add(AS_C_SCRIPT_FUNCTION_FUNC_TYPE).cast::<i32>() = func_type;
        if (*this.add(AS_C_SCRIPT_FUNCTION_FUNC_TYPE).cast::<i32>() == AS_FUNC_DELEGATE) {
            // Delegates behave like object instances, rather than script code
            super::as_atomic::set(
                this.add(AS_C_SCRIPT_FUNCTION_EXTERNAL_REF_COUNT),
                (1i32 as u32),
            );
            super::as_atomic::set(
                this.add(AS_C_SCRIPT_FUNCTION_INTERNAL_REF_COUNT),
                (0i32 as u32),
            );
        } else {
            super::as_atomic::set(
                this.add(AS_C_SCRIPT_FUNCTION_INTERNAL_REF_COUNT),
                (1i32 as u32),
            );
            super::as_atomic::set(
                this.add(AS_C_SCRIPT_FUNCTION_EXTERNAL_REF_COUNT),
                (0i32 as u32),
            );
        }
        *this.add(AS_C_SCRIPT_FUNCTION_ENGINE).cast::<Ptr>() = engine;
        *this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>() = null_mut::<u8>();
        *this.add(AS_C_SCRIPT_FUNCTION_MODULE).cast::<Ptr>() = mod_value;
        *this.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>() = null_mut::<u8>();
        super::as_string::assign_c(this.add(AS_C_SCRIPT_FUNCTION_NAME), c_text(c""));
        *this.add(AS_C_SCRIPT_FUNCTION_SYS_FUNC_INTF).cast::<Ptr>() = null_mut::<u8>();
        *this.add(AS_C_SCRIPT_FUNCTION_SIGNATURE_ID).cast::<i32>() = 0i32;
        *this
            .add(AS_C_SCRIPT_FUNCTION_DONT_CLEAN_UP_ON_EXCEPTION)
            .cast::<bool>() = false;
        *this.add(AS_C_SCRIPT_FUNCTION_VF_TABLE_IDX).cast::<i32>() = 1i32.wrapping_neg();
        *this.add(AS_C_SCRIPT_FUNCTION_GC_FLAG).cast::<bool>() = false;
        {
            let mut tmp = std::pin::pin!(Storage::<32>::new(Some(array::Array::<u64>::destroy)));
            array::Array::<u64>::assign(
                this.add(AS_C_SCRIPT_FUNCTION_USER_DATA),
                tmp.create(|dst| {
                    array::Array::<u64>::reserve(dst, (0i32 as u32));
                }),
            );
        }
        *this.add(AS_C_SCRIPT_FUNCTION_ID).cast::<i32>() = 0i32;
        *this.add(AS_C_SCRIPT_FUNCTION_ACCESS_MASK).cast::<u32>() = 4294967295u32;
        *this.add(AS_C_SCRIPT_FUNCTION_NAME_SPACE).cast::<Ptr>() =
            *(array::Array::<Ptr>::at(engine.add(AS_C_SCRIPT_ENGINE_NAME_SPACES), (0i32 as u32)))
                .cast::<Ptr>();
        *this
            .add(AS_C_SCRIPT_FUNCTION_OBJ_FOR_DELEGATE)
            .cast::<Ptr>() = null_mut::<u8>();
        *this
            .add(AS_C_SCRIPT_FUNCTION_FUNC_FOR_DELEGATE)
            .cast::<Ptr>() = null_mut::<u8>();
        *this.add(AS_C_SCRIPT_FUNCTION_LIST_PATTERN).cast::<Ptr>() = null_mut::<u8>();
        *this.add(AS_C_SCRIPT_FUNCTION_FUNCDEF_TYPE).cast::<Ptr>() = null_mut::<u8>();
        if (*this.add(AS_C_SCRIPT_FUNCTION_FUNC_TYPE).cast::<i32>() == AS_FUNC_SCRIPT) {
            self::as_c_script_function_allocate_script_function_data(this);
        }
        // Notify the GC of delegates
        if (*this.add(AS_C_SCRIPT_FUNCTION_FUNC_TYPE).cast::<i32>() == AS_FUNC_DELEGATE) {
            ffi::as_c_garbage_collector_add_script_object_to_gc(
                engine.add(AS_C_SCRIPT_ENGINE_GC),
                this,
                engine.add(AS_C_SCRIPT_ENGINE_FUNCTION_BEHAVIOURS),
            );
        }
    }
}

// asCScriptFunction::AllocateScriptFunctionData
#[unsafe(export_name = "_ZN17asCScriptFunction26AllocateScriptFunctionDataEv")]
pub(crate) unsafe extern "C" fn as_c_script_function_allocate_script_function_data(this: Ptr) {
    unsafe {
        if (!(*this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>()).is_null()) {
            return;
        }
        *this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>() = {
            let placement = as_memory::allocate(264u64);
            super::operands::init_function_data(placement);
            placement
        };
        *((*this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
            .add(SCRIPT_FUNCTION_DATA_STACK_NEEDED))
        .cast::<i32>() = 0i32;
        *((*this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
            .add(SCRIPT_FUNCTION_DATA_VARIABLE_SPACE))
        .cast::<u32>() = (0i32 as u32);
        *((*this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
            .add(SCRIPT_FUNCTION_DATA_SCRIPT_SECTION_IDX))
        .cast::<i32>() = 1i32.wrapping_neg();
        *((*this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
            .add(SCRIPT_FUNCTION_DATA_DECLARED_AT))
        .cast::<i32>() = 0i32;
        *((*this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
            .add(SCRIPT_FUNCTION_DATA_JIT_FUNCTION))
        .cast::<Ptr>() = null_mut::<u8>();
    }
}

// asCScriptFunction::DeallocateScriptFunctionData
#[unsafe(export_name = "_ZN17asCScriptFunction28DeallocateScriptFunctionDataEv")]
pub(crate) unsafe extern "C" fn as_c_script_function_deallocate_script_function_data(this: Ptr) {
    unsafe {
        if ((*this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>()).is_null()) {
            return;
        }
        {
            let mut n: u32 = (0i32 as u32);
            while (n < array::get_length(
                (*this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                    .add(SCRIPT_FUNCTION_DATA_VARIABLES),
            )) {
                {
                    let mut tmp: Ptr = *(array::Array::<Ptr>::at(
                        (*this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                            .add(SCRIPT_FUNCTION_DATA_VARIABLES),
                        n,
                    ))
                    .cast::<Ptr>();
                    super::records::drop_typed::<0, 24>(
                        *(array::Array::<Ptr>::at(
                            (*this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                                .add(SCRIPT_FUNCTION_DATA_VARIABLES),
                            n,
                        ))
                        .cast::<Ptr>(),
                    );
                    as_memory::release(tmp);
                }
                n = n.wrapping_add(1u32);
            }
        }
        array::Array::<Ptr>::set_length(
            (*this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                .add(SCRIPT_FUNCTION_DATA_VARIABLES),
            (0i32 as u32),
        );
        {
            let mut tmp_2: Ptr = *this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>();
            super::operands::drop_function_data(
                *this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>(),
            );
            as_memory::release(tmp_2);
        }
        *this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>() = null_mut::<u8>();
    }
}

// asCScriptFunction::~asCScriptFunction

// internal
unsafe fn destroy_as_c_script_function_as_c_script_function(this: Ptr) {
    unsafe {
        // Remove the script function from the engine's scriptFunctions array here
        // Don't remove it before, because there may still be functions referring to it
        // by index until now. If it was removed in DestroyInternal, those would not
        // be able to release the refcount, thus causing memory leak.
        if ((!(*this.add(AS_C_SCRIPT_FUNCTION_ENGINE).cast::<Ptr>()).is_null()
            && (*this.add(AS_C_SCRIPT_FUNCTION_ID).cast::<i32>() != 0i32))
            && (*this.add(AS_C_SCRIPT_FUNCTION_FUNC_TYPE).cast::<i32>() != AS_FUNC_DUMMY))
        {
            super::as_scriptengine::as_c_script_engine_remove_script_function(
                *this.add(AS_C_SCRIPT_FUNCTION_ENGINE).cast::<Ptr>(),
                this,
            );
        }
        // If the engine pointer is 0, then DestroyInternal has already been called and there is nothing more to do
        if (*this.add(AS_C_SCRIPT_FUNCTION_ENGINE).cast::<Ptr>()).is_null() {
            return;
        }
        self::as_c_script_function_destroy_internal(this);
        // Finally set the engine pointer to 0 because it must not be accessed again
        *this.add(AS_C_SCRIPT_FUNCTION_ENGINE).cast::<Ptr>() = null_mut::<u8>();
    }
}

// asCScriptFunction::DestroyHalfCreated

// internal
#[unsafe(export_name = "_ZN17asCScriptFunction18DestroyHalfCreatedEv")]
pub(crate) unsafe extern "C" fn as_c_script_function_destroy_half_created(this: Ptr) {
    unsafe {
        // Set the funcType to dummy so the destructor won't complain
        *this.add(AS_C_SCRIPT_FUNCTION_FUNC_TYPE).cast::<i32>() = AS_FUNC_DUMMY;
        // If the bytecode exist remove it before destroying, otherwise it
        // will fail when the destructor releases the references as the bytecode
        // is not fully constructed.
        if (!(*this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>()).is_null()) {
            array::Array::<u32>::set_length(
                (*this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                    .add(SCRIPT_FUNCTION_DATA_BYTE_CODE),
                (0i32 as u32),
            );
        }
        {
            let mut tmp: Ptr = this;
            super::dynamic::release_function(this);
            as_memory::release(tmp);
        }
    }
}

// asCScriptFunction::DestroyInternal

// internal
#[unsafe(export_name = "_ZN17asCScriptFunction15DestroyInternalEv")]
pub(crate) unsafe extern "C" fn as_c_script_function_destroy_internal(this: Ptr) {
    unsafe {
        // Clean up user data
        {
            let mut n: u32 = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_SCRIPT_FUNCTION_USER_DATA))) {
                {
                    if (*(array::Array::<u64>::at(
                        this.add(AS_C_SCRIPT_FUNCTION_USER_DATA),
                        n.wrapping_add(1i32 as u32),
                    ))
                    .cast::<u64>()
                        != 0u64)
                    {
                        {
                            let mut c: u32 = (0i32 as u32);
                            while (c < array::get_length(
                                (*this.add(AS_C_SCRIPT_FUNCTION_ENGINE).cast::<Ptr>())
                                    .add(AS_C_SCRIPT_ENGINE_CLEAN_FUNCTION_FUNCS),
                            )) {
                                {
                                    if (*((super::array::raw_at::<16>(
                                        (*this.add(AS_C_SCRIPT_FUNCTION_ENGINE).cast::<Ptr>())
                                            .add(AS_C_SCRIPT_ENGINE_CLEAN_FUNCTION_FUNCS),
                                        c,
                                    ))
                                    .add(S_FUNCTION_CLEAN_TYPE))
                                    .cast::<u64>()
                                        == *(array::Array::<u64>::at(
                                            this.add(AS_C_SCRIPT_FUNCTION_USER_DATA),
                                            n,
                                        ))
                                        .cast::<u64>())
                                    {
                                        std::mem::transmute::<Ptr, unsafe extern "C" fn(Ptr) -> ()>(
                                            *((super::array::raw_at::<16>(
                                                (*this
                                                    .add(AS_C_SCRIPT_FUNCTION_ENGINE)
                                                    .cast::<Ptr>())
                                                .add(AS_C_SCRIPT_ENGINE_CLEAN_FUNCTION_FUNCS),
                                                c,
                                            ))
                                            .add(S_FUNCTION_CLEAN_CLEAN_FUNC))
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
        array::Array::<u64>::set_length(this.add(AS_C_SCRIPT_FUNCTION_USER_DATA), (0i32 as u32));
        // Release all references the function holds to other objects
        self::as_c_script_function_release_references(this);
        array::Array::<array::DataType>::set_length(
            this.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
            (0i32 as u32),
        );
        {
            let mut tmp = std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
            super::as_datatype::as_c_data_type_assign(
                this.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE),
                tmp.create(|dst| {
                    super::as_datatype::primitive(dst, TT_VOID, false);
                }),
            );
        }
        {
            let mut p: u32 = (0i32 as u32);
            while (p < array::get_length(this.add(AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS))) {
                {
                    if (!(*(array::Array::<Ptr>::at(
                        this.add(AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS),
                        p,
                    ))
                    .cast::<Ptr>())
                    .is_null())
                    {
                        let mut tmp_2: Ptr = *(array::Array::<Ptr>::at(
                            this.add(AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS),
                            p,
                        ))
                        .cast::<Ptr>();
                        super::as_string::destroy(
                            *(array::Array::<Ptr>::at(
                                this.add(AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS),
                                p,
                            ))
                            .cast::<Ptr>(),
                        );
                        as_memory::release(tmp_2);
                    }
                }
                p = p.wrapping_add(1u32);
            }
        }
        array::Array::<Ptr>::set_length(this.add(AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS), (0i32 as u32));
        super::binding::release(*this.add(AS_C_SCRIPT_FUNCTION_SYS_FUNC_INTF).cast::<Ptr>());
        *this.add(AS_C_SCRIPT_FUNCTION_SYS_FUNC_INTF).cast::<Ptr>() = null_mut::<u8>();
        if (!(*this.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>()).is_null()) {
            super::dispatch::c_type_info_release_internal(
                *this.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>(),
            );
            *this.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>() = null_mut::<u8>();
        }
        self::as_c_script_function_deallocate_script_function_data(this);
        // Deallocate list pattern data
        while (!(*this.add(AS_C_SCRIPT_FUNCTION_LIST_PATTERN).cast::<Ptr>()).is_null()) {
            let mut n_2: Ptr = *((*this.add(AS_C_SCRIPT_FUNCTION_LIST_PATTERN).cast::<Ptr>())
                .add(AS_S_LIST_PATTERN_NODE_NEXT))
            .cast::<Ptr>();
            {
                let mut tmp_4: Ptr = *this.add(AS_C_SCRIPT_FUNCTION_LIST_PATTERN).cast::<Ptr>();
                super::dynamic::release_pattern(
                    *this.add(AS_C_SCRIPT_FUNCTION_LIST_PATTERN).cast::<Ptr>(),
                );
                as_memory::release(tmp_4);
            }
            *this.add(AS_C_SCRIPT_FUNCTION_LIST_PATTERN).cast::<Ptr>() = n_2;
        }
    }
}

// asCScriptFunction::GetId

// interface
#[unsafe(export_name = "_ZNK17asCScriptFunction5GetIdEv")]
unsafe extern "C" fn as_c_script_function_get_id(this: Ptr) -> i32 {
    unsafe { *this.add(AS_C_SCRIPT_FUNCTION_ID).cast::<i32>() }
}

// asCScriptFunction::AddRef

// interface
#[unsafe(export_name = "_ZNK17asCScriptFunction6AddRefEv")]
unsafe extern "C" fn as_c_script_function_add_ref(this: Ptr) -> i32 {
    unsafe {
        *this.add(AS_C_SCRIPT_FUNCTION_GC_FLAG).cast::<bool>() = false;
        (super::as_atomic::increment(this.add(AS_C_SCRIPT_FUNCTION_EXTERNAL_REF_COUNT)) as i32)
    }
}

// asCScriptFunction::Release

// interface
#[unsafe(export_name = "_ZNK17asCScriptFunction7ReleaseEv")]
unsafe extern "C" fn as_c_script_function_release(this: Ptr) -> i32 {
    unsafe {
        *this.add(AS_C_SCRIPT_FUNCTION_GC_FLAG).cast::<bool>() = false;
        let mut r: i32 =
            (super::as_atomic::decrement(this.add(AS_C_SCRIPT_FUNCTION_EXTERNAL_REF_COUNT)) as i32);
        if ((r == 0i32)
            && (*this.add(AS_C_SCRIPT_FUNCTION_FUNC_TYPE).cast::<i32>() != AS_FUNC_DUMMY))
        {
            // There are no more external references, if there are also no
            // internal references then it is time to delete the function
            if (super::as_atomic::get(this.add(AS_C_SCRIPT_FUNCTION_INTERNAL_REF_COUNT))
                == (0i32 as u32))
            {
                {
                    let mut tmp: Ptr = this;
                    super::dynamic::release_function(this);
                    as_memory::release(tmp);
                }
            }
        }
        r
    }
}

// asCScriptFunction::AddRefInternal

// internal
#[unsafe(export_name = "_ZN17asCScriptFunction14AddRefInternalEv")]
pub(crate) unsafe extern "C" fn as_c_script_function_add_ref_internal(this: Ptr) -> i32 {
    unsafe {
        (super::as_atomic::increment(this.add(AS_C_SCRIPT_FUNCTION_INTERNAL_REF_COUNT)) as i32)
    }
}

// asCScriptFunction::ReleaseInternal

// internal
#[unsafe(export_name = "_ZN17asCScriptFunction15ReleaseInternalEv")]
pub(crate) unsafe extern "C" fn as_c_script_function_release_internal(this: Ptr) -> i32 {
    unsafe {
        let mut r: i32 =
            (super::as_atomic::decrement(this.add(AS_C_SCRIPT_FUNCTION_INTERNAL_REF_COUNT)) as i32);
        if ((r == 0i32)
            && (*this.add(AS_C_SCRIPT_FUNCTION_FUNC_TYPE).cast::<i32>() != AS_FUNC_DUMMY))
        {
            // There are no more internal references, if there are also no
            // external references then it is time to delete the function
            if (super::as_atomic::get(this.add(AS_C_SCRIPT_FUNCTION_EXTERNAL_REF_COUNT))
                == (0i32 as u32))
            {
                {
                    let mut tmp: Ptr = this;
                    super::dynamic::release_function(this);
                    as_memory::release(tmp);
                }
            }
        }
        r
    }
}

// asCScriptFunction::GetTypeId

// interface
#[unsafe(export_name = "_ZNK17asCScriptFunction9GetTypeIdEv")]
unsafe extern "C" fn as_c_script_function_get_type_id(this: Ptr) -> i32 {
    unsafe {
        // This const cast is ok, the object won't be modified
        let mut dt_storage = std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
        let dt = dt_storage.create(|dst| {
            super::as_datatype::named(
                dst,
                super::as_scriptengine::as_c_script_engine_find_matching_funcdef(
                    *this.add(AS_C_SCRIPT_FUNCTION_ENGINE).cast::<Ptr>(),
                    this,
                    null_mut::<u8>(),
                ),
                false,
            );
        });
        super::as_scriptengine::as_c_script_engine_get_type_id_from_data_type(
            *this.add(AS_C_SCRIPT_FUNCTION_ENGINE).cast::<Ptr>(),
            dt,
        )
    }
}

// asCScriptFunction::IsCompatibleWithTypeId

// interface
#[unsafe(export_name = "_ZNK17asCScriptFunction22IsCompatibleWithTypeIdEi")]
unsafe extern "C" fn as_c_script_function_is_compatible_with_type_id(
    this: Ptr,
    mut type_id: i32,
) -> bool {
    unsafe {
        let mut dt_storage = std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
        let dt = dt_storage.create(|dst| {
            super::as_scriptengine::as_c_script_engine_get_data_type_from_type_id(
                dst,
                *this.add(AS_C_SCRIPT_FUNCTION_ENGINE).cast::<Ptr>(),
                type_id,
            );
        });
        // Make sure the type is a function
        if (!super::as_datatype::as_c_data_type_is_funcdef(dt)) {
            return false;
        }
        let mut func: Ptr =
            *((super::as_typeinfo::cast_to_funcdef_type(super::as_datatype::info(dt)))
                .add(AS_C_FUNCDEF_TYPE_FUNCDEF))
            .cast::<Ptr>();
        if (!self::as_c_script_function_is_signature_except_name_equal(this, func)) {
            return false;
        }
        // If this is a class method, then only return true if the object type is the same
        if (*this.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>()
            != *func.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>())
        {
            return false;
        }
        true
    }
}

// asCScriptFunction::GetModuleName

// interface
#[unsafe(export_name = "_ZNK17asCScriptFunction13GetModuleNameEv")]
unsafe extern "C" fn as_c_script_function_get_module_name(this: Ptr) -> Ptr {
    unsafe {
        if (!(*this.add(AS_C_SCRIPT_FUNCTION_MODULE).cast::<Ptr>()).is_null()) {
            return super::as_string::address(
                (*this.add(AS_C_SCRIPT_FUNCTION_MODULE).cast::<Ptr>()).add(AS_C_MODULE_NAME),
            );
        }
        null_mut::<u8>()
    }
}

// asCScriptFunction::GetModule

// interface
#[unsafe(export_name = "_ZNK17asCScriptFunction9GetModuleEv")]
unsafe extern "C" fn as_c_script_function_get_module(this: Ptr) -> Ptr {
    unsafe { *this.add(AS_C_SCRIPT_FUNCTION_MODULE).cast::<Ptr>() }
}

// asCScriptFunction::GetObjectType

// interface
#[unsafe(export_name = "_ZNK17asCScriptFunction13GetObjectTypeEv")]
unsafe extern "C" fn as_c_script_function_get_object_type(this: Ptr) -> Ptr {
    unsafe { *this.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>() }
}

// asCScriptFunction::GetObjectName

// interface
#[unsafe(export_name = "_ZNK17asCScriptFunction13GetObjectNameEv")]
unsafe extern "C" fn as_c_script_function_get_object_name(this: Ptr) -> Ptr {
    unsafe {
        if (!(*this.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>()).is_null()) {
            return super::dispatch::c_type_info_get_name(
                *this.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>(),
            );
        }
        null_mut::<u8>()
    }
}

// asCScriptFunction::GetName

// interface
#[unsafe(export_name = "_ZNK17asCScriptFunction7GetNameEv")]
unsafe extern "C" fn as_c_script_function_get_name(this: Ptr) -> Ptr {
    unsafe { super::as_string::address_const(this.add(AS_C_SCRIPT_FUNCTION_NAME)) }
}

// asCScriptFunction::GetNamespace

// interface
#[unsafe(export_name = "_ZNK17asCScriptFunction12GetNamespaceEv")]
unsafe extern "C" fn as_c_script_function_get_namespace(this: Ptr) -> Ptr {
    unsafe {
        if (!(*this.add(AS_C_SCRIPT_FUNCTION_NAME_SPACE).cast::<Ptr>()).is_null()) {
            return super::as_string::address(
                (*this.add(AS_C_SCRIPT_FUNCTION_NAME_SPACE).cast::<Ptr>())
                    .add(AS_S_NAME_SPACE_NAME),
            );
        }
        null_mut::<u8>()
    }
}

// asCScriptFunction::IsReadOnly

// interface
#[unsafe(export_name = "_ZNK17asCScriptFunction10IsReadOnlyEv")]
unsafe extern "C" fn as_c_script_function_is_read_only(this: Ptr) -> bool {
    unsafe { super::candidate::test(this.add(AS_C_SCRIPT_FUNCTION_TRAITS), AS_TRAIT_CONST) }
}

// asCScriptFunction::IsPrivate

// interface
#[unsafe(export_name = "_ZNK17asCScriptFunction9IsPrivateEv")]
unsafe extern "C" fn as_c_script_function_is_private(this: Ptr) -> bool {
    unsafe { super::candidate::test(this.add(AS_C_SCRIPT_FUNCTION_TRAITS), AS_TRAIT_PRIVATE) }
}

// asCScriptFunction::IsProtected

// interface
#[unsafe(export_name = "_ZNK17asCScriptFunction11IsProtectedEv")]
unsafe extern "C" fn as_c_script_function_is_protected(this: Ptr) -> bool {
    unsafe { super::candidate::test(this.add(AS_C_SCRIPT_FUNCTION_TRAITS), AS_TRAIT_PROTECTED) }
}

// asCScriptFunction::GetSpaceNeededForArguments

// internal
#[unsafe(export_name = "_ZN17asCScriptFunction26GetSpaceNeededForArgumentsEv")]
pub(crate) unsafe extern "C" fn as_c_script_function_get_space_needed_for_arguments(
    this: Ptr,
) -> i32 {
    unsafe {
        // We need to check the size for each type
        let mut s: i32 = 0i32;
        {
            let mut n: u32 = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES))) {
                {
                    s = s.wrapping_add(
                        super::as_datatype::as_c_data_type_get_size_on_stack_d_words(
                            array::Array::<array::DataType>::at(
                                this.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                                n,
                            ),
                        ),
                    );
                }
                n = n.wrapping_add(1u32);
            }
        }
        s
    }
}

// asCScriptFunction::GetSpaceNeededForReturnValue

// internal
#[unsafe(export_name = "_ZN17asCScriptFunction28GetSpaceNeededForReturnValueEv")]
unsafe extern "C" fn as_c_script_function_get_space_needed_for_return_value(this: Ptr) -> i32 {
    unsafe {
        super::as_datatype::as_c_data_type_get_size_on_stack_d_words(
            this.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE),
        )
    }
}

// asCScriptFunction::DoesReturnOnStack

// internal
#[unsafe(export_name = "_ZNK17asCScriptFunction17DoesReturnOnStackEv")]
pub(crate) unsafe extern "C" fn as_c_script_function_does_return_on_stack(this: Ptr) -> bool {
    unsafe {
        if ((!(super::as_datatype::info(this.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE))).is_null()
            && ((*((super::as_datatype::info(this.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE)))
                .add(AS_C_TYPE_INFO_FLAGS))
            .cast::<u32>()
                & AS_OBJ_VALUE)
                != 0u32))
            && !(super::as_datatype::reference(this.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE))))
        {
            return true;
        }
        false
    }
}

// asCScriptFunction::GetDeclarationStr

// internal
#[unsafe(export_name = "_ZNK17asCScriptFunction17GetDeclarationStrEbbb")]
pub(crate) unsafe extern "C" fn as_c_script_function_get_declaration_str(
    output: Ptr,
    this: Ptr,
    mut include_object_name: bool,
    mut include_namespace: bool,
    mut include_param_names: bool,
) -> Ptr {
    unsafe {
        let mut str_value_storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
        let str_value = str_value_storage.create(|dst| {
            super::as_string::init(dst);
        });
        // Don't add the return type for constructors and destructors
        if (!((((super::as_datatype::token(this.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE)) as i32)
            == (TT_VOID as i32))
            && !(*this.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>()).is_null())
            && (((super::as_string::eq(
                this.add(AS_C_SCRIPT_FUNCTION_NAME),
                (*this.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>())
                    .add(AS_C_TYPE_INFO_NAME),
            ) || ((super::as_string::length(this.add(AS_C_SCRIPT_FUNCTION_NAME))
                > (0i32 as u64))
                && ((*(super::as_string::at_const(
                    this.add(AS_C_SCRIPT_FUNCTION_NAME),
                    (0i32 as u64),
                ))
                .cast::<i8>() as i32)
                    == (126i8 as i32))))
                || super::as_string::eq_c(this.add(AS_C_SCRIPT_FUNCTION_NAME), c_text(c"$beh0")))
                || super::as_string::eq_c(this.add(AS_C_SCRIPT_FUNCTION_NAME), c_text(c"$beh2")))))
        {
            {
                let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                super::as_string::assign_move(
                    str_value,
                    tmp.create(|dst| {
                        super::as_datatype::format_full(
                            dst,
                            this.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE),
                            *this.add(AS_C_SCRIPT_FUNCTION_NAME_SPACE).cast::<Ptr>(),
                            include_namespace,
                        );
                    }),
                );
            }
            super::as_string::append_c(str_value, c_text(c" "));
        }
        if (!(*this.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>()).is_null()
            && include_object_name)
        {
            if (include_namespace
                && super::as_string::ne_c(
                    (*((*this.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>())
                        .add(AS_C_TYPE_INFO_NAME_SPACE))
                    .cast::<Ptr>())
                    .add(AS_S_NAME_SPACE_NAME),
                    c_text(c""),
                ))
            {
                {
                    let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                    super::as_string::append_string(
                        str_value,
                        tmp_2.create(|dst| {
                            super::as_string::join_right(
                                dst,
                                (*((*this.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>())
                                    .add(AS_C_TYPE_INFO_NAME_SPACE))
                                .cast::<Ptr>())
                                .add(AS_S_NAME_SPACE_NAME),
                                c_text(c"::"),
                            );
                        }),
                    );
                }
            }
            if (super::as_string::ne_c(
                (*this.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>())
                    .add(AS_C_TYPE_INFO_NAME),
                c_text(c""),
            )) {
                {
                    let mut tmp_3 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                    super::as_string::append_string(
                        str_value,
                        tmp_3.create(|dst| {
                            super::as_string::join_right(
                                dst,
                                (*this.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>())
                                    .add(AS_C_TYPE_INFO_NAME),
                                c_text(c"::"),
                            );
                        }),
                    );
                }
            } else {
                super::as_string::append_c(str_value, c_text(c"_unnamed_type_::"));
            }
        } else {
            if ((!(*this.add(AS_C_SCRIPT_FUNCTION_FUNCDEF_TYPE).cast::<Ptr>()).is_null()
                && !(*((*this.add(AS_C_SCRIPT_FUNCTION_FUNCDEF_TYPE).cast::<Ptr>())
                    .add(AS_C_FUNCDEF_TYPE_PARENT_CLASS))
                .cast::<Ptr>())
                .is_null())
                && include_object_name)
            {
                if (include_namespace
                    && super::as_string::ne_c(
                        (*((*((*this.add(AS_C_SCRIPT_FUNCTION_FUNCDEF_TYPE).cast::<Ptr>())
                            .add(AS_C_FUNCDEF_TYPE_PARENT_CLASS))
                        .cast::<Ptr>())
                        .add(AS_C_TYPE_INFO_NAME_SPACE))
                        .cast::<Ptr>())
                        .add(AS_S_NAME_SPACE_NAME),
                        c_text(c""),
                    ))
                {
                    {
                        let mut tmp_4 =
                            std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                        super::as_string::append_string(
                            str_value,
                            tmp_4.create(|dst| {
                                super::as_string::join_right(
                                    dst,
                                    (*((*((*this
                                        .add(AS_C_SCRIPT_FUNCTION_FUNCDEF_TYPE)
                                        .cast::<Ptr>())
                                    .add(AS_C_FUNCDEF_TYPE_PARENT_CLASS))
                                    .cast::<Ptr>())
                                    .add(AS_C_TYPE_INFO_NAME_SPACE))
                                    .cast::<Ptr>())
                                    .add(AS_S_NAME_SPACE_NAME),
                                    c_text(c"::"),
                                );
                            }),
                        );
                    }
                }
                if (super::as_string::ne_c(
                    (*((*this.add(AS_C_SCRIPT_FUNCTION_FUNCDEF_TYPE).cast::<Ptr>())
                        .add(AS_C_FUNCDEF_TYPE_PARENT_CLASS))
                    .cast::<Ptr>())
                    .add(AS_C_TYPE_INFO_NAME),
                    c_text(c""),
                )) {
                    {
                        let mut tmp_5 =
                            std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                        super::as_string::append_string(
                            str_value,
                            tmp_5.create(|dst| {
                                super::as_string::join_right(
                                    dst,
                                    (*((*this
                                        .add(AS_C_SCRIPT_FUNCTION_FUNCDEF_TYPE)
                                        .cast::<Ptr>())
                                    .add(AS_C_FUNCDEF_TYPE_PARENT_CLASS))
                                    .cast::<Ptr>())
                                    .add(AS_C_TYPE_INFO_NAME),
                                    c_text(c"::"),
                                );
                            }),
                        );
                    }
                } else {
                    super::as_string::append_c(str_value, c_text(c"_unnamed_type_::"));
                }
            } else {
                if (include_namespace
                    && super::as_string::ne_c(
                        (*this.add(AS_C_SCRIPT_FUNCTION_NAME_SPACE).cast::<Ptr>())
                            .add(AS_S_NAME_SPACE_NAME),
                        c_text(c""),
                    ))
                {
                    {
                        let mut tmp_6 =
                            std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                        super::as_string::append_string(
                            str_value,
                            tmp_6.create(|dst| {
                                super::as_string::join_right(
                                    dst,
                                    (*this.add(AS_C_SCRIPT_FUNCTION_NAME_SPACE).cast::<Ptr>())
                                        .add(AS_S_NAME_SPACE_NAME),
                                    c_text(c"::"),
                                );
                            }),
                        );
                    }
                }
            }
        }
        if (super::as_string::eq_c(this.add(AS_C_SCRIPT_FUNCTION_NAME), c_text(c""))) {
            super::as_string::append_c(str_value, c_text(c"_unnamed_function_("));
        } else {
            if ({
                let mut tmp_7 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                (super::as_string::eq_c(
                    tmp_7.create(|dst| {
                        super::as_string::slice(
                            dst,
                            this.add(AS_C_SCRIPT_FUNCTION_NAME),
                            (0i32 as u64),
                            (4i32 as u64),
                        );
                    }),
                    c_text(c"$beh"),
                ) && (super::as_string::length(this.add(AS_C_SCRIPT_FUNCTION_NAME))
                    == (5i32 as u64)))
            }) {
                if ((*(super::as_string::at_const(
                    this.add(AS_C_SCRIPT_FUNCTION_NAME),
                    (4i32 as u64),
                ))
                .cast::<i8>() as i32)
                    == (48i8 as i32).wrapping_add(AS_BEHAVE_CONSTRUCT as i32))
                {
                    {
                        let mut tmp_8 =
                            std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                        super::as_string::append_string(
                            str_value,
                            tmp_8.create(|dst| {
                                super::as_string::join_right(
                                    dst,
                                    (*this.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>())
                                        .add(AS_C_TYPE_INFO_NAME),
                                    c_text(c"("),
                                );
                            }),
                        );
                    }
                } else {
                    if ((*(super::as_string::at_const(
                        this.add(AS_C_SCRIPT_FUNCTION_NAME),
                        (4i32 as u64),
                    ))
                    .cast::<i8>() as i32)
                        == (48i8 as i32).wrapping_add(AS_BEHAVE_FACTORY as i32))
                    {
                        {
                            let mut tmp_9 =
                                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                            super::as_string::append_string(
                                str_value,
                                tmp_9.create(|dst| {
                                    super::as_string::join_right(
                                        dst,
                                        (super::as_datatype::info(
                                            this.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE),
                                        ))
                                        .add(AS_C_TYPE_INFO_NAME),
                                        c_text(c"("),
                                    );
                                }),
                            );
                        }
                    } else {
                        if ((*(super::as_string::at_const(
                            this.add(AS_C_SCRIPT_FUNCTION_NAME),
                            (4i32 as u64),
                        ))
                        .cast::<i8>() as i32)
                            == (48i8 as i32).wrapping_add(AS_BEHAVE_DESTRUCT as i32))
                        {
                            {
                                let mut tmp_10 =
                                    std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                                let mut tmp_11 =
                                    std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                                super::as_string::append_string(
                                    str_value,
                                    tmp_11.create(|dst| {
                                        super::as_string::join_right(
                                            dst,
                                            tmp_10.create(|dst| {
                                                super::as_string::join_left(
                                                    dst,
                                                    c_text(c"~"),
                                                    (*this
                                                        .add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE)
                                                        .cast::<Ptr>())
                                                    .add(AS_C_TYPE_INFO_NAME),
                                                );
                                            }),
                                            c_text(c"("),
                                        );
                                    }),
                                );
                            }
                        } else {
                            {
                                let mut tmp_12 =
                                    std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                                super::as_string::append_string(
                                    str_value,
                                    tmp_12.create(|dst| {
                                        super::as_string::join_right(
                                            dst,
                                            this.add(AS_C_SCRIPT_FUNCTION_NAME),
                                            c_text(c"("),
                                        );
                                    }),
                                );
                            }
                        }
                    }
                }
            } else {
                {
                    let mut tmp_13 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                    super::as_string::append_string(
                        str_value,
                        tmp_13.create(|dst| {
                            super::as_string::join_right(
                                dst,
                                this.add(AS_C_SCRIPT_FUNCTION_NAME),
                                c_text(c"("),
                            );
                        }),
                    );
                }
            }
        }
        if (array::get_length(this.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES)) > (0i32 as u32)) {
            let mut n: u32 = 0u32;
            {
                n = (0i32 as u32);
                while (n
                    < (array::get_length(this.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES)))
                        .wrapping_sub(1i32 as u32))
                {
                    {
                        {
                            let mut tmp_14 =
                                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                            super::as_string::append_string(
                                str_value,
                                tmp_14.create(|dst| {
                                    super::as_datatype::format_full(
                                        dst,
                                        array::Array::<array::DataType>::at(
                                            this.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                                            n,
                                        ),
                                        *this.add(AS_C_SCRIPT_FUNCTION_NAME_SPACE).cast::<Ptr>(),
                                        include_namespace,
                                    );
                                }),
                            );
                        }
                        if (super::as_datatype::reference(array::Array::<array::DataType>::at(
                            this.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                            n,
                        )) && (array::get_length(this.add(AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS))
                            > n))
                        {
                            if ((*(array::Array::<u32>::at(
                                this.add(AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS),
                                n,
                            ))
                            .cast::<u32>() as i32)
                                == (AS_TM_INREF as i32))
                            {
                                super::as_string::append_c(str_value, c_text(c"in"));
                            } else {
                                if ((*(array::Array::<u32>::at(
                                    this.add(AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS),
                                    n,
                                ))
                                .cast::<u32>() as i32)
                                    == (AS_TM_OUTREF as i32))
                                {
                                    super::as_string::append_c(str_value, c_text(c"out"));
                                } else {
                                    if ((*(array::Array::<u32>::at(
                                        this.add(AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS),
                                        n,
                                    ))
                                    .cast::<u32>() as i32)
                                        == (AS_TM_INOUTREF as i32))
                                    {
                                        super::as_string::append_c(str_value, c_text(c"inout"));
                                    }
                                }
                            }
                        }
                        if ((include_param_names
                            && (n < array::get_length(
                                this.add(AS_C_SCRIPT_FUNCTION_PARAMETER_NAMES),
                            )))
                            && (super::as_string::length(array::Array::<array::Text>::at(
                                this.add(AS_C_SCRIPT_FUNCTION_PARAMETER_NAMES),
                                n,
                            )) != (0i32 as u64)))
                        {
                            super::as_string::append_c(str_value, c_text(c" "));
                            super::as_string::append_string(
                                str_value,
                                array::Array::<array::Text>::at(
                                    this.add(AS_C_SCRIPT_FUNCTION_PARAMETER_NAMES),
                                    n,
                                ),
                            );
                        }
                        if ((array::get_length(this.add(AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS)) > n)
                            && !(*(array::Array::<Ptr>::at(
                                this.add(AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS),
                                n,
                            ))
                            .cast::<Ptr>())
                            .is_null())
                        {
                            let mut tmp_15_storage =
                                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                            let tmp_15 = tmp_15_storage.create(|dst| {
                                super::as_string::init(dst);
                            });
                            super::as_string::format_name(
                                tmp_15,
                                c_text(c" = %s"),
                                super::as_string::address(
                                    *(array::Array::<Ptr>::at(
                                        this.add(AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS),
                                        n,
                                    ))
                                    .cast::<Ptr>(),
                                ),
                            );
                            super::as_string::append_string(str_value, tmp_15);
                        }
                        super::as_string::append_c(str_value, c_text(c", "));
                    }
                    n = n.wrapping_add(1u32);
                }
            }
            // Add the last parameter
            {
                let mut tmp_16 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                super::as_string::append_string(
                    str_value,
                    tmp_16.create(|dst| {
                        super::as_datatype::format_full(
                            dst,
                            array::Array::<array::DataType>::at(
                                this.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                                n,
                            ),
                            *this.add(AS_C_SCRIPT_FUNCTION_NAME_SPACE).cast::<Ptr>(),
                            include_namespace,
                        );
                    }),
                );
            }
            if (super::as_datatype::reference(array::Array::<array::DataType>::at(
                this.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                n,
            )) && (array::get_length(this.add(AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS)) > n))
            {
                if ((*(array::Array::<u32>::at(this.add(AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS), n))
                    .cast::<u32>() as i32)
                    == (AS_TM_INREF as i32))
                {
                    super::as_string::append_c(str_value, c_text(c"in"));
                } else {
                    if ((*(array::Array::<u32>::at(this.add(AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS), n))
                        .cast::<u32>() as i32)
                        == (AS_TM_OUTREF as i32))
                    {
                        super::as_string::append_c(str_value, c_text(c"out"));
                    } else {
                        if ((*(array::Array::<u32>::at(
                            this.add(AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS),
                            n,
                        ))
                        .cast::<u32>() as i32)
                            == (AS_TM_INOUTREF as i32))
                        {
                            super::as_string::append_c(str_value, c_text(c"inout"));
                        }
                    }
                }
            }
            if ((include_param_names
                && (n < array::get_length(this.add(AS_C_SCRIPT_FUNCTION_PARAMETER_NAMES))))
                && (super::as_string::length(array::Array::<array::Text>::at(
                    this.add(AS_C_SCRIPT_FUNCTION_PARAMETER_NAMES),
                    n,
                )) != (0i32 as u64)))
            {
                super::as_string::append_c(str_value, c_text(c" "));
                super::as_string::append_string(
                    str_value,
                    array::Array::<array::Text>::at(
                        this.add(AS_C_SCRIPT_FUNCTION_PARAMETER_NAMES),
                        n,
                    ),
                );
            }
            if ((array::get_length(this.add(AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS)) > n)
                && !(*(array::Array::<Ptr>::at(this.add(AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS), n))
                    .cast::<Ptr>())
                .is_null())
            {
                let mut tmp_17_storage =
                    std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                let tmp_17 = tmp_17_storage.create(|dst| {
                    super::as_string::init(dst);
                });
                super::as_string::format_name(
                    tmp_17,
                    c_text(c" = %s"),
                    super::as_string::address(
                        *(array::Array::<Ptr>::at(this.add(AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS), n))
                            .cast::<Ptr>(),
                    ),
                );
                super::as_string::append_string(str_value, tmp_17);
            }
        }
        super::as_string::append_c(str_value, c_text(c")"));
        if super::dispatch::c_script_function_is_read_only(this) {
            super::as_string::append_c(str_value, c_text(c" const"));
        }
        // Add the declaration of the list pattern
        if (!(*this.add(AS_C_SCRIPT_FUNCTION_LIST_PATTERN).cast::<Ptr>()).is_null()) {
            let mut n_2: Ptr = *this.add(AS_C_SCRIPT_FUNCTION_LIST_PATTERN).cast::<Ptr>();
            let mut first: bool = true;
            while (!n_2.is_null()) {
                if ((*n_2.add(AS_S_LIST_PATTERN_NODE_TYPE).cast::<u32>() as i32)
                    == (AS_LPT_START as i32))
                {
                    super::as_string::append_c(str_value, c_text(c" {"));
                    first = true;
                } else {
                    if ((*n_2.add(AS_S_LIST_PATTERN_NODE_TYPE).cast::<u32>() as i32)
                        == (AS_LPT_END as i32))
                    {
                        super::as_string::append_c(str_value, c_text(c" }"));
                        first = false;
                    } else {
                        if ((*n_2.add(AS_S_LIST_PATTERN_NODE_TYPE).cast::<u32>() as i32)
                            == (AS_LPT_REPEAT as i32))
                        {
                            super::as_string::append_c(str_value, c_text(c" repeat"));
                        } else {
                            if ((*n_2.add(AS_S_LIST_PATTERN_NODE_TYPE).cast::<u32>() as i32)
                                == (AS_LPT_REPEAT_SAME as i32))
                            {
                                super::as_string::append_c(str_value, c_text(c" repeat_same"));
                            } else {
                                if ((*n_2.add(AS_S_LIST_PATTERN_NODE_TYPE).cast::<u32>() as i32)
                                    == (AS_LPT_TYPE as i32))
                                {
                                    if first {
                                        super::as_string::append_c(str_value, c_text(c" "));
                                        first = false;
                                    } else {
                                        super::as_string::append_c(str_value, c_text(c", "));
                                    }
                                    {
                                        let mut tmp_18 = std::pin::pin!(Storage::<24>::new(Some(
                                            as_string::destroy
                                        )));
                                        super::as_string::append_string(
                                            str_value,
                                            tmp_18.create(|dst| {
                                                super::as_datatype::format_full(
                                                    dst,
                                                    n_2.add(
                                                        AS_S_LIST_PATTERN_DATA_TYPE_NODE_DATA_TYPE,
                                                    ),
                                                    *this
                                                        .add(AS_C_SCRIPT_FUNCTION_NAME_SPACE)
                                                        .cast::<Ptr>(),
                                                    include_namespace,
                                                );
                                            }),
                                        );
                                    }
                                }
                            }
                        }
                    }
                }
                n_2 = *n_2.add(AS_S_LIST_PATTERN_NODE_NEXT).cast::<Ptr>();
            }
        }
        super::as_string::take(output, str_value);
        output
    }
}

// asCScriptFunction::FindNextLineWithCode

// interface
#[unsafe(export_name = "_ZNK17asCScriptFunction20FindNextLineWithCodeEi")]
unsafe extern "C" fn as_c_script_function_find_next_line_with_code(this: Ptr, line: i32) -> i32 {
    unsafe {
        let data = this
            .add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA)
            .cast::<Ptr>()
            .read();
        if data.is_null() {
            return -1;
        }
        let numbers = data.add(SCRIPT_FUNCTION_DATA_LINE_NUMBERS);
        let n = array::get_length(numbers) as usize;
        if n < 2 {
            return -1;
        }
        let ty = this
            .add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE)
            .cast::<Ptr>()
            .read();
        let ctor = !ty.is_null()
            && super::as_string::eq(
                ty.add(AS_C_TYPE_INFO_NAME),
                this.add(AS_C_SCRIPT_FUNCTION_NAME),
            );
        let declared = data
            .add(SCRIPT_FUNCTION_DATA_DECLARED_AT)
            .cast::<i32>()
            .read();
        let lines = std::slice::from_raw_parts(array::address_of(numbers).cast::<i32>(), n);
        super::records::next_line(lines, declared, line, ctor)
    }
}

pub(super) unsafe fn set_trait<const BIT: u32>(this: Ptr, enabled: bool) {
    unsafe { super::candidate::set(this.add(AS_C_SCRIPT_FUNCTION_TRAITS), BIT, enabled) }
}

// asCScriptFunction::GetLineNumber

// internal
#[unsafe(export_name = "_ZN17asCScriptFunction13GetLineNumberEiPi")]
pub(crate) unsafe extern "C" fn as_c_script_function_get_line_number(
    this: Ptr,
    mut program_position: i32,
    mut section_idx: Ptr,
) -> i32 {
    unsafe {
        if (!section_idx.is_null()) {
            *section_idx.cast::<i32>() =
                *((*this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                    .add(SCRIPT_FUNCTION_DATA_SCRIPT_SECTION_IDX))
                .cast::<i32>();
        }
        if (array::get_length(
            (*this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                .add(SCRIPT_FUNCTION_DATA_LINE_NUMBERS),
        ) == (0i32 as u32))
        {
            return 0i32;
        }
        if (!section_idx.is_null()) {
            // Find the correct section index if the function is compiled from multiple sections
            // This array will be empty most of the time so we don't need a sofisticated algorithm to search it
            {
                let mut n: u32 = (0i32 as u32);
                while (n < array::get_length(
                    (*this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                        .add(SCRIPT_FUNCTION_DATA_SECTION_IDXS),
                )) {
                    {
                        if (*(array::Array::<i32>::at(
                            (*this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                                .add(SCRIPT_FUNCTION_DATA_SECTION_IDXS),
                            n,
                        ))
                        .cast::<i32>()
                            <= program_position)
                        {
                            *section_idx.cast::<i32>() = *(array::Array::<i32>::at(
                                (*this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                                    .add(SCRIPT_FUNCTION_DATA_SECTION_IDXS),
                                n.wrapping_add(1i32 as u32),
                            ))
                            .cast::<i32>();
                        }
                    }
                    n = n.wrapping_add(2i32 as u32);
                }
            }
        }
        // Do a binary search in the buffer
        let mut max: i32 = ((array::get_length(
            (*this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                .add(SCRIPT_FUNCTION_DATA_LINE_NUMBERS),
        ) as i32)
            .wrapping_div(2i32))
        .wrapping_sub(1i32);
        let mut min: i32 = 0i32;
        let mut i: i32 = max.wrapping_div(2i32);
        loop {
            if (*(array::Array::<i32>::at(
                (*this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                    .add(SCRIPT_FUNCTION_DATA_LINE_NUMBERS),
                (i.wrapping_mul(2i32) as u32),
            ))
            .cast::<i32>()
                < program_position)
            {
                // Have we found the largest number < programPosition?
                if (max == i) {
                    return *(array::Array::<i32>::at(
                        (*this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                            .add(SCRIPT_FUNCTION_DATA_LINE_NUMBERS),
                        (i.wrapping_mul(2i32).wrapping_add(1i32) as u32),
                    ))
                    .cast::<i32>();
                }
                if (*(array::Array::<i32>::at(
                    (*this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                        .add(SCRIPT_FUNCTION_DATA_LINE_NUMBERS),
                    (i.wrapping_mul(2i32).wrapping_add(2i32) as u32),
                ))
                .cast::<i32>()
                    > program_position)
                {
                    return *(array::Array::<i32>::at(
                        (*this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                            .add(SCRIPT_FUNCTION_DATA_LINE_NUMBERS),
                        (i.wrapping_mul(2i32).wrapping_add(1i32) as u32),
                    ))
                    .cast::<i32>();
                }
                min = i.wrapping_add(1i32);
                i = max.wrapping_add(min).wrapping_div(2i32);
            } else {
                if (*(array::Array::<i32>::at(
                    (*this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                        .add(SCRIPT_FUNCTION_DATA_LINE_NUMBERS),
                    (i.wrapping_mul(2i32) as u32),
                ))
                .cast::<i32>()
                    > program_position)
                {
                    // Have we found the smallest number > programPosition?
                    if (min == i) {
                        return *(array::Array::<i32>::at(
                            (*this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                                .add(SCRIPT_FUNCTION_DATA_LINE_NUMBERS),
                            (i.wrapping_mul(2i32).wrapping_add(1i32) as u32),
                        ))
                        .cast::<i32>();
                    }
                    max = i.wrapping_sub(1i32);
                    i = max.wrapping_add(min).wrapping_div(2i32);
                } else {
                    // We found the exact position
                    return *(array::Array::<i32>::at(
                        (*this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                            .add(SCRIPT_FUNCTION_DATA_LINE_NUMBERS),
                        (i.wrapping_mul(2i32).wrapping_add(1i32) as u32),
                    ))
                    .cast::<i32>();
                }
            }
        }
    }
}

// asCScriptFunction::GetFuncType

// interface
#[unsafe(export_name = "_ZNK17asCScriptFunction11GetFuncTypeEv")]
unsafe extern "C" fn as_c_script_function_get_func_type(this: Ptr) -> i32 {
    unsafe { *this.add(AS_C_SCRIPT_FUNCTION_FUNC_TYPE).cast::<i32>() }
}

// asCScriptFunction::GetVarCount

// interface
#[unsafe(export_name = "_ZNK17asCScriptFunction11GetVarCountEv")]
unsafe extern "C" fn as_c_script_function_get_var_count(this: Ptr) -> u32 {
    unsafe {
        if (!(*this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>()).is_null()) {
            return array::get_length(
                (*this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                    .add(SCRIPT_FUNCTION_DATA_VARIABLES),
            );
        }
        (0i32 as u32)
    }
}

// asCScriptFunction::GetVar

// interface
#[unsafe(export_name = "_ZNK17asCScriptFunction6GetVarEjPPKcPi")]
unsafe extern "C" fn as_c_script_function_get_var(
    this: Ptr,
    mut index: u32,
    mut out_name: Ptr,
    mut out_type_id: Ptr,
) -> i32 {
    unsafe {
        if (*this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>()).is_null() {
            return AS_NOT_SUPPORTED;
        }
        if (index
            >= array::get_length(
                (*this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                    .add(SCRIPT_FUNCTION_DATA_VARIABLES),
            ))
        {
            return AS_INVALID_ARG;
        }
        if (!out_name.is_null()) {
            *out_name.cast::<Ptr>() = super::as_string::address(
                (*(array::Array::<Ptr>::at(
                    (*this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                        .add(SCRIPT_FUNCTION_DATA_VARIABLES),
                    index,
                ))
                .cast::<Ptr>())
                .add(AS_S_SCRIPT_VARIABLE_NAME),
            );
        }
        if (!out_type_id.is_null()) {
            *out_type_id.cast::<i32>() =
                super::as_scriptengine::as_c_script_engine_get_type_id_from_data_type(
                    *this.add(AS_C_SCRIPT_FUNCTION_ENGINE).cast::<Ptr>(),
                    (*(array::Array::<Ptr>::at(
                        (*this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                            .add(SCRIPT_FUNCTION_DATA_VARIABLES),
                        index,
                    ))
                    .cast::<Ptr>())
                    .add(AS_S_SCRIPT_VARIABLE_TYPE),
                );
        }
        AS_SUCCESS
    }
}

// asCScriptFunction::GetVarDecl

// interface
#[unsafe(export_name = "_ZNK17asCScriptFunction10GetVarDeclEjb")]
unsafe extern "C" fn as_c_script_function_get_var_decl(
    this: Ptr,
    mut index: u32,
    mut include_namespace: bool,
) -> Ptr {
    unsafe {
        if ((*this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>()).is_null()
            || (index
                >= array::get_length(
                    (*this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                        .add(SCRIPT_FUNCTION_DATA_VARIABLES),
                )))
        {
            return null_mut::<u8>();
        }
        let mut temp_string: Ptr = super::as_thread::get_local().add(AS_C_THREAD_LOCAL_DATA_STRING);
        {
            let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
            super::as_string::assign_move(
                temp_string,
                tmp.create(|dst| {
                    super::as_datatype::format_full(
                        dst,
                        (*(array::Array::<Ptr>::at(
                            (*this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                                .add(SCRIPT_FUNCTION_DATA_VARIABLES),
                            index,
                        ))
                        .cast::<Ptr>())
                        .add(AS_S_SCRIPT_VARIABLE_TYPE),
                        *this.add(AS_C_SCRIPT_FUNCTION_NAME_SPACE).cast::<Ptr>(),
                        include_namespace,
                    );
                }),
            );
        }
        {
            let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
            super::as_string::append_string(
                temp_string,
                tmp_2.create(|dst| {
                    super::as_string::join_left(
                        dst,
                        c_text(c" "),
                        (*(array::Array::<Ptr>::at(
                            (*this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                                .add(SCRIPT_FUNCTION_DATA_VARIABLES),
                            index,
                        ))
                        .cast::<Ptr>())
                        .add(AS_S_SCRIPT_VARIABLE_NAME),
                    );
                }),
            );
        }
        super::as_string::address(temp_string)
    }
}

// asCScriptFunction::AddVariable

// internal
#[unsafe(export_name = "_ZN17asCScriptFunction11AddVariableER9asCStringR11asCDataTypei")]
pub(crate) unsafe extern "C" fn as_c_script_function_add_variable(
    this: Ptr,
    mut in_name: Ptr,
    mut in_type: Ptr,
    mut in_stack_offset: i32,
) {
    unsafe {
        let mut var: Ptr = {
            let placement = as_memory::allocate(56u64);
            super::records::typed::<56, 0, 24>(placement);
            placement
        };
        if var.is_null() {
            // Out of memory
            return;
        }
        super::as_string::assign_copy(var.add(AS_S_SCRIPT_VARIABLE_NAME), in_name);
        super::as_datatype::as_c_data_type_assign(var.add(AS_S_SCRIPT_VARIABLE_TYPE), in_type);
        *var.add(AS_S_SCRIPT_VARIABLE_STACK_OFFSET).cast::<i32>() = in_stack_offset;
        *var.add(AS_S_SCRIPT_VARIABLE_DECLARED_AT_PROGRAM_POS)
            .cast::<u32>() = (0i32 as u32);
        array::Array::<Ptr>::push_last(
            (*this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                .add(SCRIPT_FUNCTION_DATA_VARIABLES),
            (&raw mut var).cast::<u8>(),
        );
    }
}

// asCScriptFunction::GetTypeInfoOfLocalVar

// internal
#[unsafe(export_name = "_ZN17asCScriptFunction21GetTypeInfoOfLocalVarEs")]
pub(crate) unsafe extern "C" fn as_c_script_function_get_type_info_of_local_var(
    this: Ptr,
    mut var_offset: i16,
) -> Ptr {
    unsafe {
        {
            let mut n: u32 = (0i32 as u32);
            while (n < array::get_length(
                (*this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                    .add(SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_POS),
            )) {
                {
                    if (*(array::Array::<i32>::at(
                        (*this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                            .add(SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_POS),
                        n,
                    ))
                    .cast::<i32>()
                        == (var_offset as i32))
                    {
                        return *(array::Array::<Ptr>::at(
                            (*this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                                .add(SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_TYPES),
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

// asCScriptFunction::ComputeSignatureId

// internal
#[unsafe(export_name = "_ZN17asCScriptFunction18ComputeSignatureIdEv")]
pub(crate) unsafe extern "C" fn as_c_script_function_compute_signature_id(this: Ptr) {
    unsafe {
        // This function will compute the signatureId based on the
        // function name, return type, and parameter types. The object
        // type for methods is not used, so that class methods and
        // interface methods match each other.
        {
            let mut n: u32 = (0i32 as u32);
            while (n < array::get_length(
                (*this.add(AS_C_SCRIPT_FUNCTION_ENGINE).cast::<Ptr>())
                    .add(AS_C_SCRIPT_ENGINE_SIGNATURE_IDS),
            )) {
                'body_1: {
                    if (!(self::as_c_script_function_is_signature_equal(
                        this,
                        *(array::Array::<Ptr>::at(
                            (*this.add(AS_C_SCRIPT_FUNCTION_ENGINE).cast::<Ptr>())
                                .add(AS_C_SCRIPT_ENGINE_SIGNATURE_IDS),
                            n,
                        ))
                        .cast::<Ptr>(),
                    ))) {
                        break 'body_1;
                    }
                    // We don't need to increment the reference counter here, because
                    // asCScriptEngine::FreeScriptFunctionId will maintain the signature
                    // id as the function is freed.
                    *this.add(AS_C_SCRIPT_FUNCTION_SIGNATURE_ID).cast::<i32>() =
                        *((*(array::Array::<Ptr>::at(
                            (*this.add(AS_C_SCRIPT_FUNCTION_ENGINE).cast::<Ptr>())
                                .add(AS_C_SCRIPT_ENGINE_SIGNATURE_IDS),
                            n,
                        ))
                        .cast::<Ptr>())
                        .add(AS_C_SCRIPT_FUNCTION_SIGNATURE_ID))
                        .cast::<i32>();
                    return;
                }
                n = n.wrapping_add(1u32);
            }
        }
        *this.add(AS_C_SCRIPT_FUNCTION_SIGNATURE_ID).cast::<i32>() =
            *this.add(AS_C_SCRIPT_FUNCTION_ID).cast::<i32>();
        {
            let mut tmp = std::pin::pin!(Storage::<8>::new(None));
            array::Array::<Ptr>::push_last(
                (*this.add(AS_C_SCRIPT_FUNCTION_ENGINE).cast::<Ptr>())
                    .add(AS_C_SCRIPT_ENGINE_SIGNATURE_IDS),
                tmp.put(this),
            );
        }
    }
}

// asCScriptFunction::IsSignatureEqual

// internal
#[unsafe(export_name = "_ZNK17asCScriptFunction16IsSignatureEqualEPKS_")]
pub(crate) unsafe extern "C" fn as_c_script_function_is_signature_equal(
    this: Ptr,
    mut func: Ptr,
) -> bool {
    unsafe {
        if (super::as_string::ne(
            this.add(AS_C_SCRIPT_FUNCTION_NAME),
            func.add(AS_C_SCRIPT_FUNCTION_NAME),
        ) || !self::as_c_script_function_is_signature_except_name_equal(this, func))
        {
            return false;
        }
        true
    }
}

// asCScriptFunction::IsSignatureExceptNameEqual

// internal
#[unsafe(export_name = "_ZNK17asCScriptFunction26IsSignatureExceptNameEqualEPKS_")]
pub(crate) unsafe extern "C" fn as_c_script_function_is_signature_except_name_equal(
    this: Ptr,
    mut func: Ptr,
) -> bool {
    unsafe {
        self::as_c_script_function_is_signature_except_name_equal_2(
            this,
            func.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE),
            func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
            func.add(AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS),
            *func.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>(),
            super::dispatch::c_script_function_is_read_only(func),
        )
    }
}

// asCScriptFunction::IsSignatureExceptNameEqual

// internal
#[unsafe(export_name = "_ZNK17asCScriptFunction26IsSignatureExceptNameEqualERK11asCDataTypeRK8asCArrayIS0_ERKS3_I16asETypeModifiersEPK13asCObjectTypeb")]
pub(crate) unsafe extern "C" fn as_c_script_function_is_signature_except_name_equal_2(
    this: Ptr,
    mut ret_type: Ptr,
    mut param_types: Ptr,
    mut param_in_out: Ptr,
    mut obj_type: Ptr,
    mut read_only: bool,
) -> bool {
    unsafe {
        if (super::as_datatype::as_c_data_type_different(
            this.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE),
            ret_type,
        )) {
            return false;
        }
        self::as_c_script_function_is_signature_except_name_and_return_type_equal_2(
            this,
            param_types,
            param_in_out,
            obj_type,
            read_only,
        )
    }
}

// asCScriptFunction::IsSignatureExceptNameAndObjectTypeEqual

// internal
#[unsafe(export_name = "_ZNK17asCScriptFunction39IsSignatureExceptNameAndObjectTypeEqualEPKS_")]
pub(crate) unsafe extern "C" fn as_c_script_function_is_signature_except_name_and_object_type_equal(
    this: Ptr,
    mut func: Ptr,
) -> bool {
    unsafe {
        self::as_c_script_function_is_signature_except_name_equal_2(
            this,
            func.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE),
            func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
            func.add(AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS),
            *this.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>(),
            super::dispatch::c_script_function_is_read_only(this),
        )
    }
}

// asCScriptFunction::IsSignatureExceptNameAndReturnTypeEqual

// internal
#[unsafe(export_name = "_ZNK17asCScriptFunction39IsSignatureExceptNameAndReturnTypeEqualEPKS_")]
pub(crate) unsafe extern "C" fn as_c_script_function_is_signature_except_name_and_return_type_equal(
    this: Ptr,
    mut func: Ptr,
) -> bool {
    unsafe {
        self::as_c_script_function_is_signature_except_name_and_return_type_equal_2(
            this,
            func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
            func.add(AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS),
            *func.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>(),
            super::dispatch::c_script_function_is_read_only(func),
        )
    }
}

// asCScriptFunction::IsSignatureExceptNameAndReturnTypeEqual

// internal
#[unsafe(export_name = "_ZNK17asCScriptFunction39IsSignatureExceptNameAndReturnTypeEqualERK8asCArrayI11asCDataTypeERKS0_I16asETypeModifiersEPK13asCObjectTypeb")]
pub(crate) unsafe extern "C" fn as_c_script_function_is_signature_except_name_and_return_type_equal_2(
    this: Ptr,
    mut param_types: Ptr,
    mut param_in_out: Ptr,
    mut obj_type: Ptr,
    mut read_only: bool,
) -> bool {
    unsafe {
        if ((super::dispatch::c_script_function_is_read_only(this) as i32) != (read_only as i32)) {
            return false;
        }
        if ((!(*this.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>()).is_null() as i32)
            != (!obj_type.is_null() as i32))
        {
            return false;
        }
        if (array::Array::<u32>::different(
            this.add(AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS),
            param_in_out,
        )) {
            return false;
        }
        if (array::Array::<array::DataType>::different(
            this.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
            param_types,
        )) {
            return false;
        }
        true
    }
}

// asCScriptFunction::AddReferences

// internal
#[unsafe(export_name = "_ZN17asCScriptFunction13AddReferencesEv")]
pub(crate) unsafe extern "C" fn as_c_script_function_add_references(this: Ptr) {
    unsafe {
        // This array will be used to make sure we only add the reference to the same resource once
        // This is especially important for global variables, as it expects the initialization function
        // to hold only one reference to the variable. However, if the variable is initialized through
        // the default constructor followed by the assignment operator we will have two references to
        // the variable in the function.
        let mut ptrs_storage =
            std::pin::pin!(Storage::<32>::new(Some(array::Array::<Ptr>::destroy)));
        let ptrs = ptrs_storage.create(|dst| {
            array::init(dst);
        });
        // Only count references if there is any bytecode
        if (!(*this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>()).is_null()
            && (array::get_length(
                (*this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                    .add(SCRIPT_FUNCTION_DATA_BYTE_CODE),
            ) != 0u32))
        {
            if (!(super::as_datatype::info(this.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE))).is_null()) {
                super::dispatch::c_type_info_add_ref_internal(super::as_datatype::info(
                    this.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE),
                ));
                let mut group: Ptr =
                    super::as_scriptengine::as_c_script_engine_find_config_group_for_type_info(
                        *this.add(AS_C_SCRIPT_FUNCTION_ENGINE).cast::<Ptr>(),
                        super::as_datatype::info(this.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE)),
                    );
                if !group.is_null() {
                    super::as_configgroup::as_c_config_group_add_ref(group);
                }
            }
            {
                let mut p: u32 = (0i32 as u32);
                while (p < array::get_length(this.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES))) {
                    {
                        if (!(super::as_datatype::info(array::Array::<array::DataType>::at(
                            this.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                            p,
                        )))
                        .is_null())
                        {
                            super::dispatch::c_type_info_add_ref_internal(
                                super::as_datatype::info(array::Array::<array::DataType>::at(
                                    this.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                                    p,
                                )),
                            );
                            let mut group_2: Ptr =
                                super::as_scriptengine::as_c_script_engine_find_config_group_for_type_info(
                                    *this.add(AS_C_SCRIPT_FUNCTION_ENGINE).cast::<Ptr>(),
                                    super::as_datatype::info(array::Array::<
                                        array::DataType,
                                    >::at(
                                        this.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                                        p,
                                    )),
                                );
                            if !group_2.is_null() {
                                super::as_configgroup::as_c_config_group_add_ref(group_2);
                            }
                        }
                    }
                    p = p.wrapping_add(1u32);
                }
            }
            {
                let mut v: u32 = (0i32 as u32);
                while (v < array::get_length(
                    (*this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                        .add(SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_TYPES),
                )) {
                    {
                        if (!(*(array::Array::<Ptr>::at(
                            (*this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                                .add(SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_TYPES),
                            v,
                        ))
                        .cast::<Ptr>())
                        .is_null())
                        {
                            super::dispatch::c_type_info_add_ref_internal(
                                *(array::Array::<Ptr>::at(
                                    (*this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                                        .add(SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_TYPES),
                                    v,
                                ))
                                .cast::<Ptr>(),
                            );
                            let mut group_3: Ptr =
                                super::as_scriptengine::as_c_script_engine_find_config_group_for_type_info(
                                    *this.add(AS_C_SCRIPT_FUNCTION_ENGINE).cast::<Ptr>(),
                                    *(array::Array::<Ptr>::at(
                                        (*this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                                            .add(SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_TYPES),
                                        v,
                                    ))
                                    .cast::<Ptr>(),
                                );
                            if !group_3.is_null() {
                                super::as_configgroup::as_c_config_group_add_ref(group_3);
                            }
                        }
                    }
                    v = v.wrapping_add(1u32);
                }
            }
            // Go through the byte code and add references to all resources used by the function
            let mut bc: Ptr = (*this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                .add(SCRIPT_FUNCTION_DATA_BYTE_CODE);
            {
                let mut n: u32 = (0i32 as u32);
                while (n < array::get_length(bc)) {
                    {
                        'choice_4: {
                            match (*array::Array::<u32>::at(bc, n).cast::<u8>() as i32) {
                                key if key == (AS_BC_OBJTYPE as i32)
                                    || key == (AS_BC_FREE as i32)
                                    || key == (AS_BC_REFCPY as i32)
                                    || key == (AS_BC_REF_CPY_V as i32) =>
                                {
                                    let mut obj_type: Ptr = (*(array::Array::<u32>::at(bc, n)
                                        .wrapping_offset((1i32 as isize) * 4))
                                    .cast::<u64>()
                                        as Ptr);

                                    if (!obj_type.is_null()) {
                                        super::dispatch::c_type_info_add_ref_internal(obj_type);
                                    }
                                }
                                key if key == (AS_BC_ALLOC as i32) => {
                                    let mut obj_type_2: Ptr = (*(array::Array::<u32>::at(bc, n)
                                        .wrapping_offset((1i32 as isize) * 4))
                                    .cast::<u64>()
                                        as Ptr);

                                    if (!obj_type_2.is_null()) {
                                        super::dispatch::c_type_info_add_ref_internal(obj_type_2);
                                    }
                                    let mut func_id: i32 = *((array::Array::<u32>::at(bc, n)
                                        .wrapping_offset((2i32 as isize) * 4))
                                    .wrapping_offset((1i32 as isize) * 4))
                                    .cast::<i32>();
                                    if (func_id != 0i32) {
                                        self::as_c_script_function_add_ref_internal(
                                            *(array::Array::<Ptr>::at(
                                                (*this
                                                    .add(AS_C_SCRIPT_FUNCTION_ENGINE)
                                                    .cast::<Ptr>())
                                                .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                                                (func_id as u32),
                                            ))
                                            .cast::<Ptr>(),
                                        );
                                    }
                                }
                                key if key == (AS_BC_PGA as i32)
                                    || key == (AS_BC_PSH_G_PTR as i32)
                                    || key == (AS_BC_LDG as i32)
                                    || key == (AS_BC_PSH_G4 as i32)
                                    || key == (AS_BC_LD_G_RD_R4 as i32)
                                    || key == (AS_BC_CPY_GTO_V4 as i32)
                                    || key == (AS_BC_CPY_VTO_G4 as i32)
                                    || key == (AS_BC_SET_G4 as i32) =>
                                {
                                    {
                                        let mut gvar_ptr: Ptr = (*(array::Array::<u32>::at(bc, n)
                                            .wrapping_offset((1i32 as isize) * 4))
                                        .cast::<u64>()
                                            as Ptr);
                                        if gvar_ptr.is_null() {
                                            break 'choice_4;
                                        }
                                        let mut prop: Ptr = self::as_c_script_function_get_property_by_global_var_ptr(this, gvar_ptr);
                                        if prop.is_null() {
                                            // The pointer is a string constant. In order to make sure the correct resource
                                            // management is maintained we request a new string constant here, so the compiler
                                            // or bytecode loader can release its copy afterwards.
                                            let mut str_value_storage = std::pin::pin!(
                                                Storage::<24>::new(Some(as_string::destroy))
                                            );
                                            let str_value = str_value_storage.create(|dst| {
                                                super::as_string::init(dst);
                                            });
                                            let mut length: u32 = 0u32;
                                            let mut r: i32 =
                                                super::dispatch::i_string_factory_get_raw_string_data(
                                                    *((*this
                                                        .add(AS_C_SCRIPT_FUNCTION_ENGINE)
                                                        .cast::<Ptr>())
                                                    .add(AS_C_SCRIPT_ENGINE_STRING_FACTORY))
                                                    .cast::<Ptr>(),
                                                    gvar_ptr,
                                                    null_mut::<u8>(),
                                                    (&raw mut length).cast::<u8>(),
                                                );
                                            if (r >= 0i32) {
                                                super::as_string::set_length(
                                                    str_value,
                                                    (length as u64),
                                                );
                                                super::dispatch::i_string_factory_get_raw_string_data(
                                                    *((*this
                                                        .add(AS_C_SCRIPT_FUNCTION_ENGINE)
                                                        .cast::<Ptr>())
                                                    .add(AS_C_SCRIPT_ENGINE_STRING_FACTORY))
                                                    .cast::<Ptr>(),
                                                    gvar_ptr,
                                                    super::as_string::address(str_value),
                                                    (&raw mut length).cast::<u8>(),
                                                );
                                                // Get a new pointer (depending on the string factory implementation it may actually be the same)
                                                gvar_ptr =
                                                    super::dispatch::i_string_factory_get_string_constant(
                                                        *((*this
                                                            .add(AS_C_SCRIPT_FUNCTION_ENGINE)
                                                            .cast::<Ptr>())
                                                        .add(AS_C_SCRIPT_ENGINE_STRING_FACTORY))
                                                        .cast::<Ptr>(),
                                                        super::as_string::address(str_value),
                                                        length,
                                                    );
                                                *(array::Array::<u32>::at(bc, n)
                                                    .wrapping_offset((1i32 as isize) * 4))
                                                .cast::<u64>() = (gvar_ptr as u64);
                                            }

                                            break 'choice_4;
                                        }
                                        // Only addref the properties once
                                        if (!(array::Array::<Ptr>::exists(
                                            ptrs,
                                            (&raw mut gvar_ptr).cast::<u8>(),
                                        ))) {
                                            super::as_globalproperty::as_c_global_property_add_ref(
                                                prop,
                                            );
                                            array::Array::<Ptr>::push_last(
                                                ptrs,
                                                (&raw mut gvar_ptr).cast::<u8>(),
                                            );
                                        }
                                        let mut group_4: Ptr = super::as_scriptengine::as_c_script_engine_find_config_group_for_global_var(
                                            *this.add(AS_C_SCRIPT_FUNCTION_ENGINE).cast::<Ptr>(),
                                            (*prop.add(AS_C_GLOBAL_PROPERTY_ID).cast::<u32>() as i32),
                                        );
                                        if !group_4.is_null() {
                                            super::as_configgroup::as_c_config_group_add_ref(
                                                group_4,
                                            );
                                        }
                                    }
                                }
                                key if key == (AS_BC_CALLSYS as i32) => {
                                    let mut func_id_2: i32 = *(array::Array::<u32>::at(bc, n)
                                        .wrapping_offset((1i32 as isize) * 4))
                                    .cast::<i32>();
                                    let mut group_5: Ptr =
                                        super::as_scriptengine::as_c_script_engine_find_config_group_for_function(
                                            *this.add(AS_C_SCRIPT_FUNCTION_ENGINE).cast::<Ptr>(),
                                            func_id_2,
                                        );
                                    if !group_5.is_null() {
                                        super::as_configgroup::as_c_config_group_add_ref(group_5);
                                    }

                                    if (func_id_2 > 0i32) {
                                        self::as_c_script_function_add_ref_internal(
                                            *(array::Array::<Ptr>::at(
                                                (*this
                                                    .add(AS_C_SCRIPT_FUNCTION_ENGINE)
                                                    .cast::<Ptr>())
                                                .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                                                (func_id_2 as u32),
                                            ))
                                            .cast::<Ptr>(),
                                        );
                                    }
                                }
                                key if key == (AS_BC_CALL as i32)
                                    || key == (AS_BC_CALLINTF as i32) =>
                                {
                                    let mut func_id_3: i32 = *(array::Array::<u32>::at(bc, n)
                                        .wrapping_offset((1i32 as isize) * 4))
                                    .cast::<i32>();

                                    if (func_id_3 > 0i32) {
                                        self::as_c_script_function_add_ref_internal(
                                            *(array::Array::<Ptr>::at(
                                                (*this
                                                    .add(AS_C_SCRIPT_FUNCTION_ENGINE)
                                                    .cast::<Ptr>())
                                                .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                                                (func_id_3 as u32),
                                            ))
                                            .cast::<Ptr>(),
                                        );
                                    }
                                }
                                key if key == (AS_BC_FUNC_PTR as i32) => {
                                    let mut func: Ptr = (*(array::Array::<u32>::at(bc, n)
                                        .wrapping_offset((1i32 as isize) * 4))
                                    .cast::<u64>()
                                        as Ptr);

                                    if (!func.is_null()) {
                                        self::as_c_script_function_add_ref_internal(func);
                                    }
                                }
                                _ => {}
                            }
                        }
                    }
                    n = n.wrapping_add(
                        (forms::layout(*array::Array::<u32>::at(bc, n).cast::<u8>() as usize).words
                            as u32),
                    );
                }
            }
        }
    }
}

// asCScriptFunction::ReleaseReferences

// internal
#[unsafe(export_name = "_ZN17asCScriptFunction17ReleaseReferencesEv")]
pub(crate) unsafe extern "C" fn as_c_script_function_release_references(this: Ptr) {
    unsafe {
        let mut ptrs_storage =
            std::pin::pin!(Storage::<32>::new(Some(array::Array::<Ptr>::destroy)));
        let ptrs = ptrs_storage.create(|dst| {
            array::init(dst);
        });
        // Only count references if there is any bytecode
        if (!(*this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>()).is_null()
            && (array::get_length(
                (*this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                    .add(SCRIPT_FUNCTION_DATA_BYTE_CODE),
            ) != 0u32))
        {
            if (!(super::as_datatype::info(this.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE))).is_null()) {
                super::dispatch::c_type_info_release_internal(super::as_datatype::info(
                    this.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE),
                ));
                let mut group: Ptr =
                    super::as_scriptengine::as_c_script_engine_find_config_group_for_type_info(
                        *this.add(AS_C_SCRIPT_FUNCTION_ENGINE).cast::<Ptr>(),
                        super::as_datatype::info(this.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE)),
                    );
                if !group.is_null() {
                    super::as_configgroup::as_c_config_group_release(group);
                }
            }
            {
                let mut p: u32 = (0i32 as u32);
                while (p < array::get_length(this.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES))) {
                    {
                        if (!(super::as_datatype::info(array::Array::<array::DataType>::at(
                            this.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                            p,
                        )))
                        .is_null())
                        {
                            super::dispatch::c_type_info_release_internal(
                                super::as_datatype::info(array::Array::<array::DataType>::at(
                                    this.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                                    p,
                                )),
                            );
                            let mut group_2: Ptr =
                                super::as_scriptengine::as_c_script_engine_find_config_group_for_type_info(
                                    *this.add(AS_C_SCRIPT_FUNCTION_ENGINE).cast::<Ptr>(),
                                    super::as_datatype::info(array::Array::<
                                        array::DataType,
                                    >::at(
                                        this.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                                        p,
                                    )),
                                );
                            if !group_2.is_null() {
                                super::as_configgroup::as_c_config_group_release(group_2);
                            }
                        }
                    }
                    p = p.wrapping_add(1u32);
                }
            }
            {
                let mut v: u32 = (0i32 as u32);
                while (v < array::get_length(
                    (*this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                        .add(SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_TYPES),
                )) {
                    {
                        if (!(*(array::Array::<Ptr>::at(
                            (*this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                                .add(SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_TYPES),
                            v,
                        ))
                        .cast::<Ptr>())
                        .is_null())
                        {
                            super::dispatch::c_type_info_release_internal(
                                *(array::Array::<Ptr>::at(
                                    (*this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                                        .add(SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_TYPES),
                                    v,
                                ))
                                .cast::<Ptr>(),
                            );
                            let mut group_3: Ptr =
                                super::as_scriptengine::as_c_script_engine_find_config_group_for_type_info(
                                    *this.add(AS_C_SCRIPT_FUNCTION_ENGINE).cast::<Ptr>(),
                                    *(array::Array::<Ptr>::at(
                                        (*this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                                            .add(SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_TYPES),
                                        v,
                                    ))
                                    .cast::<Ptr>(),
                                );
                            if !group_3.is_null() {
                                super::as_configgroup::as_c_config_group_release(group_3);
                            }
                        }
                    }
                    v = v.wrapping_add(1u32);
                }
            }
            // Go through the byte code and release references to all resources used by the function
            let mut bc: Ptr = (*this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                .add(SCRIPT_FUNCTION_DATA_BYTE_CODE);
            {
                let mut n: u32 = (0i32 as u32);
                while (n < array::get_length(bc)) {
                    {
                        'choice_4: {
                            match (*array::Array::<u32>::at(bc, n).cast::<u8>() as i32) {
                                key if key == (AS_BC_OBJTYPE as i32)
                                    || key == (AS_BC_FREE as i32)
                                    || key == (AS_BC_REFCPY as i32)
                                    || key == (AS_BC_REF_CPY_V as i32) =>
                                {
                                    let mut obj_type: Ptr = (*(array::Array::<u32>::at(bc, n)
                                        .wrapping_offset((1i32 as isize) * 4))
                                    .cast::<u64>()
                                        as Ptr);
                                    if (!obj_type.is_null()) {
                                        super::dispatch::c_type_info_release_internal(obj_type);
                                    }
                                }
                                key if key == (AS_BC_ALLOC as i32) => {
                                    let mut obj_type_2: Ptr = (*(array::Array::<u32>::at(bc, n)
                                        .wrapping_offset((1i32 as isize) * 4))
                                    .cast::<u64>()
                                        as Ptr);
                                    if (!obj_type_2.is_null()) {
                                        super::dispatch::c_type_info_release_internal(obj_type_2);
                                    }
                                    let mut func_id: i32 = *((array::Array::<u32>::at(bc, n)
                                        .wrapping_offset((2i32 as isize) * 4))
                                    .wrapping_offset((1i32 as isize) * 4))
                                    .cast::<i32>();
                                    if (func_id > 0i32) {
                                        let mut fptr: Ptr = *(array::Array::<Ptr>::at(
                                            (*this.add(AS_C_SCRIPT_FUNCTION_ENGINE).cast::<Ptr>())
                                                .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                                            (func_id as u32),
                                        ))
                                        .cast::<Ptr>();
                                        if (!fptr.is_null()) {
                                            self::as_c_script_function_release_internal(fptr);
                                        }
                                    }
                                }
                                key if key == (AS_BC_PGA as i32)
                                    || key == (AS_BC_PSH_G_PTR as i32)
                                    || key == (AS_BC_LDG as i32)
                                    || key == (AS_BC_PSH_G4 as i32)
                                    || key == (AS_BC_LD_G_RD_R4 as i32)
                                    || key == (AS_BC_CPY_GTO_V4 as i32)
                                    || key == (AS_BC_CPY_VTO_G4 as i32)
                                    || key == (AS_BC_SET_G4 as i32) =>
                                {
                                    {
                                        let mut gvar_ptr: Ptr = (*(array::Array::<u32>::at(bc, n)
                                            .wrapping_offset((1i32 as isize) * 4))
                                        .cast::<u64>()
                                            as Ptr);
                                        if gvar_ptr.is_null() {
                                            break 'choice_4;
                                        }
                                        let mut prop: Ptr = self::as_c_script_function_get_property_by_global_var_ptr(this, gvar_ptr);
                                        if prop.is_null() {
                                            // The pointer is a string constant, so it needs to be released by the string factory
                                            let mut r: i32 =
                                                super::dispatch::i_string_factory_release_string_constant(
                                                    *((*this
                                                        .add(AS_C_SCRIPT_FUNCTION_ENGINE)
                                                        .cast::<Ptr>())
                                                    .add(AS_C_SCRIPT_ENGINE_STRING_FACTORY))
                                                    .cast::<Ptr>(),
                                                    gvar_ptr,
                                                );
                                            {
                                                r;
                                            };

                                            break 'choice_4;
                                        }
                                        // Only release the properties once
                                        if (!(array::Array::<Ptr>::exists(
                                            ptrs,
                                            (&raw mut gvar_ptr).cast::<u8>(),
                                        ))) {
                                            super::as_globalproperty::as_c_global_property_release(
                                                prop,
                                            );
                                            array::Array::<Ptr>::push_last(
                                                ptrs,
                                                (&raw mut gvar_ptr).cast::<u8>(),
                                            );
                                        }
                                        let mut group_4: Ptr = super::as_scriptengine::as_c_script_engine_find_config_group_for_global_var(
                                            *this.add(AS_C_SCRIPT_FUNCTION_ENGINE).cast::<Ptr>(),
                                            (*prop.add(AS_C_GLOBAL_PROPERTY_ID).cast::<u32>() as i32),
                                        );
                                        if !group_4.is_null() {
                                            super::as_configgroup::as_c_config_group_release(
                                                group_4,
                                            );
                                        }
                                    }
                                }
                                key if key == (AS_BC_CALLSYS as i32) => {
                                    let mut func_id_2: i32 = *(array::Array::<u32>::at(bc, n)
                                        .wrapping_offset((1i32 as isize) * 4))
                                    .cast::<i32>();
                                    let mut group_5: Ptr =
                                        super::as_scriptengine::as_c_script_engine_find_config_group_for_function(
                                            *this.add(AS_C_SCRIPT_FUNCTION_ENGINE).cast::<Ptr>(),
                                            func_id_2,
                                        );
                                    if !group_5.is_null() {
                                        super::as_configgroup::as_c_config_group_release(group_5);
                                    }
                                    if (func_id_2 != 0i32) {
                                        let mut fptr_2: Ptr = *(array::Array::<Ptr>::at(
                                            (*this.add(AS_C_SCRIPT_FUNCTION_ENGINE).cast::<Ptr>())
                                                .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                                            (func_id_2 as u32),
                                        ))
                                        .cast::<Ptr>();
                                        if (!fptr_2.is_null()) {
                                            self::as_c_script_function_release_internal(fptr_2);
                                        }
                                    }
                                }
                                key if key == (AS_BC_CALL as i32)
                                    || key == (AS_BC_CALLINTF as i32) =>
                                {
                                    let mut func_id_3: i32 = *(array::Array::<u32>::at(bc, n)
                                        .wrapping_offset((1i32 as isize) * 4))
                                    .cast::<i32>();
                                    if (func_id_3 != 0i32) {
                                        let mut fptr_3: Ptr = *(array::Array::<Ptr>::at(
                                            (*this.add(AS_C_SCRIPT_FUNCTION_ENGINE).cast::<Ptr>())
                                                .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                                            (func_id_3 as u32),
                                        ))
                                        .cast::<Ptr>();
                                        if (!fptr_3.is_null()) {
                                            self::as_c_script_function_release_internal(fptr_3);
                                        }
                                    }
                                }
                                key if key == (AS_BC_FUNC_PTR as i32) => {
                                    let mut func: Ptr = (*(array::Array::<u32>::at(bc, n)
                                        .wrapping_offset((1i32 as isize) * 4))
                                    .cast::<u64>()
                                        as Ptr);
                                    if (!func.is_null()) {
                                        self::as_c_script_function_release_internal(func);
                                    }
                                }
                                _ => {}
                            }
                        }
                    }
                    n = n.wrapping_add(
                        (forms::layout(*array::Array::<u32>::at(bc, n).cast::<u8>() as usize).words
                            as u32),
                    );
                }
            }
            // Release the jit compiled function
            if (!(*((*this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                .add(SCRIPT_FUNCTION_DATA_JIT_FUNCTION))
            .cast::<Ptr>())
            .is_null())
            {
                super::dispatch::ijit_compiler_release_jit_function(
                    *((*this.add(AS_C_SCRIPT_FUNCTION_ENGINE).cast::<Ptr>())
                        .add(AS_C_SCRIPT_ENGINE_JIT_COMPILER))
                    .cast::<Ptr>(),
                    *((*this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                        .add(SCRIPT_FUNCTION_DATA_JIT_FUNCTION))
                    .cast::<Ptr>(),
                );
            }
            *((*this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                .add(SCRIPT_FUNCTION_DATA_JIT_FUNCTION))
            .cast::<Ptr>() = null_mut::<u8>();
        }
        // Delegate
        if (!(*this
            .add(AS_C_SCRIPT_FUNCTION_OBJ_FOR_DELEGATE)
            .cast::<Ptr>())
        .is_null())
        {
            super::dispatch::c_script_engine_release_script_object(
                *this.add(AS_C_SCRIPT_FUNCTION_ENGINE).cast::<Ptr>(),
                *this
                    .add(AS_C_SCRIPT_FUNCTION_OBJ_FOR_DELEGATE)
                    .cast::<Ptr>(),
                super::dispatch::c_script_function_get_object_type(
                    *this
                        .add(AS_C_SCRIPT_FUNCTION_FUNC_FOR_DELEGATE)
                        .cast::<Ptr>(),
                ),
            );
        }
        *this
            .add(AS_C_SCRIPT_FUNCTION_OBJ_FOR_DELEGATE)
            .cast::<Ptr>() = null_mut::<u8>();
        if (!(*this
            .add(AS_C_SCRIPT_FUNCTION_FUNC_FOR_DELEGATE)
            .cast::<Ptr>())
        .is_null())
        {
            super::dispatch::c_script_function_release(
                *this
                    .add(AS_C_SCRIPT_FUNCTION_FUNC_FOR_DELEGATE)
                    .cast::<Ptr>(),
            );
        }
        *this
            .add(AS_C_SCRIPT_FUNCTION_FUNC_FOR_DELEGATE)
            .cast::<Ptr>() = null_mut::<u8>();
    }
}

// asCScriptFunction::GetReturnTypeId

// interface
#[unsafe(export_name = "_ZNK17asCScriptFunction15GetReturnTypeIdEPj")]
unsafe extern "C" fn as_c_script_function_get_return_type_id(this: Ptr, mut flags: Ptr) -> i32 {
    unsafe {
        if (!flags.is_null()) {
            if (super::as_datatype::reference(this.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE))) {
                *flags.cast::<u32>() = AS_TM_INOUTREF;
                {
                    let place = flags;
                    *place.cast::<u32>() = (*place.cast::<u32>()
                        | ((if super::as_datatype::as_c_data_type_is_read_only(
                            this.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE),
                        ) {
                            (AS_TM_CONST as i32)
                        } else {
                            0i32
                        }) as u32));
                };
            } else {
                *flags.cast::<u32>() = AS_TM_NONE;
            }
        }
        super::as_scriptengine::as_c_script_engine_get_type_id_from_data_type(
            *this.add(AS_C_SCRIPT_FUNCTION_ENGINE).cast::<Ptr>(),
            this.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE),
        )
    }
}

// asCScriptFunction::GetParamCount

// interface
#[unsafe(export_name = "_ZNK17asCScriptFunction13GetParamCountEv")]
unsafe extern "C" fn as_c_script_function_get_param_count(this: Ptr) -> u32 {
    unsafe { array::get_length(this.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES)) }
}

// asCScriptFunction::GetParam

// interface
#[unsafe(export_name = "_ZNK17asCScriptFunction8GetParamEjPiPjPPKcS4_")]
unsafe extern "C" fn as_c_script_function_get_param(
    this: Ptr,
    mut index: u32,
    mut out_type_id: Ptr,
    mut out_flags: Ptr,
    mut out_name: Ptr,
    mut out_default_arg: Ptr,
) -> i32 {
    unsafe {
        if (index >= array::get_length(this.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES))) {
            return AS_INVALID_ARG;
        }
        if (!out_type_id.is_null()) {
            *out_type_id.cast::<i32>() =
                super::as_scriptengine::as_c_script_engine_get_type_id_from_data_type(
                    *this.add(AS_C_SCRIPT_FUNCTION_ENGINE).cast::<Ptr>(),
                    array::Array::<array::DataType>::at(
                        this.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                        index,
                    ),
                );
        }
        if (!out_flags.is_null()) {
            *out_flags.cast::<u32>() =
                *(array::Array::<u32>::at(this.add(AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS), index))
                    .cast::<u32>();
            {
                let place = out_flags;
                *place.cast::<u32>() = (*place.cast::<u32>()
                    | ((if super::as_datatype::as_c_data_type_is_read_only(array::Array::<
                        array::DataType,
                    >::at(
                        this.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                        index,
                    )) {
                        (AS_TM_CONST as i32)
                    } else {
                        0i32
                    }) as u32));
            };
        }
        if (!out_name.is_null()) {
            // The parameter names are not stored if loading from bytecode without debug information
            if (index < array::get_length(this.add(AS_C_SCRIPT_FUNCTION_PARAMETER_NAMES))) {
                *out_name.cast::<Ptr>() =
                    super::as_string::address_const(array::Array::<array::Text>::at(
                        this.add(AS_C_SCRIPT_FUNCTION_PARAMETER_NAMES),
                        index,
                    ));
            } else {
                *out_name.cast::<Ptr>() = null_mut::<u8>();
            }
        }
        if (!out_default_arg.is_null()) {
            if ((index < array::get_length(this.add(AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS)))
                && !(*(array::Array::<Ptr>::at(
                    this.add(AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS),
                    index,
                ))
                .cast::<Ptr>())
                .is_null())
            {
                *out_default_arg.cast::<Ptr>() = super::as_string::address(
                    *(array::Array::<Ptr>::at(this.add(AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS), index))
                        .cast::<Ptr>(),
                );
            } else {
                *out_default_arg.cast::<Ptr>() = null_mut::<u8>();
            }
        }
        AS_SUCCESS
    }
}

// asCScriptFunction::GetEngine

// interface
#[unsafe(export_name = "_ZNK17asCScriptFunction9GetEngineEv")]
unsafe extern "C" fn as_c_script_function_get_engine(this: Ptr) -> Ptr {
    unsafe { *this.add(AS_C_SCRIPT_FUNCTION_ENGINE).cast::<Ptr>() }
}

// asCScriptFunction::GetDeclaration

// interface
#[unsafe(export_name = "_ZNK17asCScriptFunction14GetDeclarationEbbb")]
unsafe extern "C" fn as_c_script_function_get_declaration(
    this: Ptr,
    mut include_object_name: bool,
    mut include_namespace: bool,
    mut include_param_names: bool,
) -> Ptr {
    unsafe {
        let mut temp_string: Ptr = super::as_thread::get_local().add(AS_C_THREAD_LOCAL_DATA_STRING);
        {
            let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
            super::as_string::assign_move(
                temp_string,
                tmp.create(|dst| {
                    self::as_c_script_function_get_declaration_str(
                        dst,
                        this,
                        include_object_name,
                        include_namespace,
                        include_param_names,
                    );
                }),
            );
        }
        super::as_string::address(temp_string)
    }
}

// asCScriptFunction::GetScriptSectionName

// interface
#[unsafe(export_name = "_ZNK17asCScriptFunction20GetScriptSectionNameEv")]
unsafe extern "C" fn as_c_script_function_get_script_section_name(this: Ptr) -> Ptr {
    unsafe {
        if (!(*this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>()).is_null()
            && (*((*this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                .add(SCRIPT_FUNCTION_DATA_SCRIPT_SECTION_IDX))
            .cast::<i32>()
                >= 0i32))
        {
            return super::as_string::address(
                *(array::Array::<Ptr>::at(
                    (*this.add(AS_C_SCRIPT_FUNCTION_ENGINE).cast::<Ptr>())
                        .add(AS_C_SCRIPT_ENGINE_SCRIPT_SECTION_NAMES),
                    (*((*this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                        .add(SCRIPT_FUNCTION_DATA_SCRIPT_SECTION_IDX))
                    .cast::<i32>() as u32),
                ))
                .cast::<Ptr>(),
            );
        }
        null_mut::<u8>()
    }
}

// asCScriptFunction::GetConfigGroup

// interface
#[unsafe(export_name = "_ZNK17asCScriptFunction14GetConfigGroupEv")]
unsafe extern "C" fn as_c_script_function_get_config_group(this: Ptr) -> Ptr {
    unsafe {
        let mut group: Ptr = null_mut::<u8>();
        if (*this.add(AS_C_SCRIPT_FUNCTION_FUNC_TYPE).cast::<i32>() != AS_FUNC_FUNCDEF) {
            group = super::as_scriptengine::as_c_script_engine_find_config_group_for_function(
                *this.add(AS_C_SCRIPT_FUNCTION_ENGINE).cast::<Ptr>(),
                *this.add(AS_C_SCRIPT_FUNCTION_ID).cast::<i32>(),
            );
        } else {
            group = super::as_scriptengine::as_c_script_engine_find_config_group_for_func_def(
                *this.add(AS_C_SCRIPT_FUNCTION_ENGINE).cast::<Ptr>(),
                *this.add(AS_C_SCRIPT_FUNCTION_FUNCDEF_TYPE).cast::<Ptr>(),
            );
        }
        if group.is_null() {
            return null_mut::<u8>();
        }
        super::as_string::address(group.add(AS_C_CONFIG_GROUP_GROUP_NAME))
    }
}

// asCScriptFunction::GetAccessMask

// interface
#[unsafe(export_name = "_ZNK17asCScriptFunction13GetAccessMaskEv")]
unsafe extern "C" fn as_c_script_function_get_access_mask(this: Ptr) -> u32 {
    unsafe { *this.add(AS_C_SCRIPT_FUNCTION_ACCESS_MASK).cast::<u32>() }
}

// asCScriptFunction::JITCompile

// internal
#[unsafe(export_name = "_ZN17asCScriptFunction10JITCompileEv")]
pub(crate) unsafe extern "C" fn as_c_script_function_jit_compile(this: Ptr) {
    unsafe {
        if (*this.add(AS_C_SCRIPT_FUNCTION_FUNC_TYPE).cast::<i32>() != AS_FUNC_SCRIPT) {
            return;
        }

        let mut jit: Ptr = super::dispatch::c_script_engine_get_jit_compiler(
            *this.add(AS_C_SCRIPT_FUNCTION_ENGINE).cast::<Ptr>(),
        );
        if jit.is_null() {
            return;
        }
        // Make sure the function has been compiled with JitEntry instructions
        // For functions that has JitEntry this will be a quick test
        let mut length: u32 = 0u32;
        let mut byte_code: Ptr =
            super::dispatch::c_script_function_get_byte_code(this, (&raw mut length).cast::<u8>());
        let mut end: Ptr = byte_code.wrapping_offset((length as isize) * 4);
        let mut found_jit_entry: bool = false;
        'cycle_1: while (byte_code < end) {
            // Determine the instruction
            let mut op: u32 = (*byte_code.cast::<u8>() as u32);
            if ((op as i32) == (AS_BC_JIT_ENTRY as i32)) {
                found_jit_entry = true;
                break 'cycle_1;
            }
            // Move to next instruction
            byte_code = byte_code.wrapping_offset((forms::layout(op as usize).words as isize) * 4);
        }
        if (!found_jit_entry) {
            let mut msg_storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
            let msg = msg_storage.create(|dst| {
                super::as_string::init(dst);
            });
            super::as_string::format_name(
                msg,
                c_text(c"Function '%s' appears to have been compiled without JIT entry points"),
                super::dispatch::c_script_function_get_declaration(this),
            );
            super::dispatch::c_script_engine_write_message(
                *this.add(AS_C_SCRIPT_FUNCTION_ENGINE).cast::<Ptr>(),
                c_text(c""),
                0i32,
                0i32,
                AS_MSGTYPE_WARNING,
                super::as_string::address(msg),
            );
        }
        // Release the previous function, if any
        if (!(*((*this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
            .add(SCRIPT_FUNCTION_DATA_JIT_FUNCTION))
        .cast::<Ptr>())
        .is_null())
        {
            super::dispatch::ijit_compiler_release_jit_function(
                *((*this.add(AS_C_SCRIPT_FUNCTION_ENGINE).cast::<Ptr>())
                    .add(AS_C_SCRIPT_ENGINE_JIT_COMPILER))
                .cast::<Ptr>(),
                *((*this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                    .add(SCRIPT_FUNCTION_DATA_JIT_FUNCTION))
                .cast::<Ptr>(),
            );
            *((*this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                .add(SCRIPT_FUNCTION_DATA_JIT_FUNCTION))
            .cast::<Ptr>() = null_mut::<u8>();
        }
        // Compile for native system
        let mut r: i32 = super::dispatch::ijit_compiler_compile_function(
            jit,
            this,
            (*this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                .add(SCRIPT_FUNCTION_DATA_JIT_FUNCTION),
        );
        if (r < 0i32) {}
    }
}

// asCScriptFunction::GetByteCode

// interface
#[unsafe(export_name = "_ZN17asCScriptFunction11GetByteCodeEPj")]
unsafe extern "C" fn as_c_script_function_get_byte_code(this: Ptr, mut length: Ptr) -> Ptr {
    unsafe {
        if (*this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>()).is_null() {
            return null_mut::<u8>();
        }
        if (!length.is_null()) {
            *length.cast::<u32>() = array::get_length(
                (*this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                    .add(SCRIPT_FUNCTION_DATA_BYTE_CODE),
            );
        }
        if (array::get_length(
            (*this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                .add(SCRIPT_FUNCTION_DATA_BYTE_CODE),
        ) != 0u32)
        {
            return array::address_of(
                (*this.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                    .add(SCRIPT_FUNCTION_DATA_BYTE_CODE),
            );
        }
        null_mut::<u8>()
    }
}

// asCScriptFunction::SetUserData

// interface
#[unsafe(export_name = "_ZN17asCScriptFunction11SetUserDataEPvm")]
unsafe extern "C" fn as_c_script_function_set_user_data(
    this: Ptr,
    mut data: Ptr,
    mut type_value: u64,
) -> Ptr {
    unsafe {
        super::as_thread::exclusive(
            (*this.add(AS_C_SCRIPT_FUNCTION_ENGINE).cast::<Ptr>())
                .add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK),
        );
        // It is not intended to store a lot of different types of userdata,
        // so a more complex structure like a associative map would just have
        // more overhead than a simple array.
        {
            let mut n: u32 = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_SCRIPT_FUNCTION_USER_DATA))) {
                {
                    if (*(array::Array::<u64>::at(this.add(AS_C_SCRIPT_FUNCTION_USER_DATA), n))
                        .cast::<u64>()
                        == type_value)
                    {
                        let mut old_data: Ptr = (*(array::Array::<u64>::at(
                            this.add(AS_C_SCRIPT_FUNCTION_USER_DATA),
                            n.wrapping_add(1i32 as u32),
                        ))
                        .cast::<u64>() as Ptr);
                        *(array::Array::<u64>::at(
                            this.add(AS_C_SCRIPT_FUNCTION_USER_DATA),
                            n.wrapping_add(1i32 as u32),
                        ))
                        .cast::<u64>() = (data as u64);
                        super::as_thread::release_write(
                            (*this.add(AS_C_SCRIPT_FUNCTION_ENGINE).cast::<Ptr>())
                                .add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK),
                        );
                        return old_data;
                    }
                }
                n = n.wrapping_add(2i32 as u32);
            }
        }
        array::Array::<u64>::push_last(
            this.add(AS_C_SCRIPT_FUNCTION_USER_DATA),
            (&raw mut type_value).cast::<u8>(),
        );
        {
            let mut tmp = std::pin::pin!(Storage::<8>::new(None));
            array::Array::<u64>::push_last(
                this.add(AS_C_SCRIPT_FUNCTION_USER_DATA),
                tmp.put(data as u64),
            );
        }
        super::as_thread::release_write(
            (*this.add(AS_C_SCRIPT_FUNCTION_ENGINE).cast::<Ptr>())
                .add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK),
        );
        null_mut::<u8>()
    }
}

// asCScriptFunction::GetUserData

// interface
#[unsafe(export_name = "_ZNK17asCScriptFunction11GetUserDataEm")]
unsafe extern "C" fn as_c_script_function_get_user_data(this: Ptr, mut type_value: u64) -> Ptr {
    unsafe {
        super::as_thread::shared(
            (*this.add(AS_C_SCRIPT_FUNCTION_ENGINE).cast::<Ptr>())
                .add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK),
        );
        {
            let mut n: u32 = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_SCRIPT_FUNCTION_USER_DATA))) {
                {
                    if (*(array::Array::<u64>::at(this.add(AS_C_SCRIPT_FUNCTION_USER_DATA), n))
                        .cast::<u64>()
                        == type_value)
                    {
                        super::as_thread::release_read(
                            (*this.add(AS_C_SCRIPT_FUNCTION_ENGINE).cast::<Ptr>())
                                .add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK),
                        );
                        return (*(array::Array::<u64>::at(
                            this.add(AS_C_SCRIPT_FUNCTION_USER_DATA),
                            n.wrapping_add(1i32 as u32),
                        ))
                        .cast::<u64>() as Ptr);
                    }
                }
                n = n.wrapping_add(2i32 as u32);
            }
        }
        super::as_thread::release_read(
            (*this.add(AS_C_SCRIPT_FUNCTION_ENGINE).cast::<Ptr>())
                .add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK),
        );
        null_mut::<u8>()
    }
}

// asCScriptFunction::GetPropertyByGlobalVarPtr

// internal
// TODO: cleanup: This method should probably be a member of the engine
#[unsafe(export_name = "_ZN17asCScriptFunction25GetPropertyByGlobalVarPtrEPv")]
pub(crate) unsafe extern "C" fn as_c_script_function_get_property_by_global_var_ptr(
    this: Ptr,
    mut gvar_ptr: Ptr,
) -> Ptr {
    unsafe {
        let mut node: Ptr = null_mut::<u8>();
        if (super::map::Map::<Ptr, Ptr>::find(
            (*this.add(AS_C_SCRIPT_FUNCTION_ENGINE).cast::<Ptr>())
                .add(AS_C_SCRIPT_ENGINE_VAR_ADDRESS_MAP),
            (&raw mut node).cast::<u8>(),
            (&raw mut gvar_ptr).cast::<u8>(),
        )) {
            return *node.add(AS_S_MAP_NODE_VALUE).cast::<Ptr>();
        }
        null_mut::<u8>()
    }
}

// asCScriptFunction::GetRefCount

// internal
#[unsafe(export_name = "_ZN17asCScriptFunction11GetRefCountEv")]
unsafe extern "C" fn as_c_script_function_get_ref_count(this: Ptr) -> i32 {
    unsafe { (super::as_atomic::get(this.add(AS_C_SCRIPT_FUNCTION_EXTERNAL_REF_COUNT)) as i32) }
}

// asCScriptFunction::SetFlag

// internal
#[unsafe(export_name = "_ZN17asCScriptFunction7SetFlagEv")]
unsafe extern "C" fn as_c_script_function_set_flag(this: Ptr) {
    unsafe {
        *this.add(AS_C_SCRIPT_FUNCTION_GC_FLAG).cast::<bool>() = true;
    }
}

// asCScriptFunction::GetFlag

// internal
#[unsafe(export_name = "_ZN17asCScriptFunction7GetFlagEv")]
unsafe extern "C" fn as_c_script_function_get_flag(this: Ptr) -> bool {
    unsafe { *this.add(AS_C_SCRIPT_FUNCTION_GC_FLAG).cast::<bool>() }
}

// asCScriptFunction::EnumReferences

// internal
#[unsafe(export_name = "_ZN17asCScriptFunction14EnumReferencesEP15asIScriptEngine")]
unsafe extern "C" fn as_c_script_function_enum_references(this: Ptr, mut n: Ptr) {
    unsafe {
        // Delegate
        if (!(*this
            .add(AS_C_SCRIPT_FUNCTION_OBJ_FOR_DELEGATE)
            .cast::<Ptr>())
        .is_null())
        {
            super::dispatch::c_script_engine_gc_enum_callback(
                *this.add(AS_C_SCRIPT_FUNCTION_ENGINE).cast::<Ptr>(),
                *this
                    .add(AS_C_SCRIPT_FUNCTION_OBJ_FOR_DELEGATE)
                    .cast::<Ptr>(),
            );
        }
    }
}

// asCScriptFunction::ReleaseAllHandles

// internal
#[unsafe(export_name = "_ZN17asCScriptFunction17ReleaseAllHandlesEP15asIScriptEngine")]
unsafe extern "C" fn as_c_script_function_release_all_handles(this: Ptr, mut n: Ptr) {
    unsafe {
        // Delegate
        if (!(*this
            .add(AS_C_SCRIPT_FUNCTION_OBJ_FOR_DELEGATE)
            .cast::<Ptr>())
        .is_null())
        {
            super::dispatch::c_script_engine_release_script_object(
                *this.add(AS_C_SCRIPT_FUNCTION_ENGINE).cast::<Ptr>(),
                *this
                    .add(AS_C_SCRIPT_FUNCTION_OBJ_FOR_DELEGATE)
                    .cast::<Ptr>(),
                super::dispatch::c_script_function_get_object_type(
                    *this
                        .add(AS_C_SCRIPT_FUNCTION_FUNC_FOR_DELEGATE)
                        .cast::<Ptr>(),
                ),
            );
        }
        *this
            .add(AS_C_SCRIPT_FUNCTION_OBJ_FOR_DELEGATE)
            .cast::<Ptr>() = null_mut::<u8>();
    }
}

// asCScriptFunction::IsShared

// internal
#[unsafe(export_name = "_ZNK17asCScriptFunction8IsSharedEv")]
unsafe extern "C" fn as_c_script_function_is_shared(this: Ptr) -> bool {
    unsafe {
        // All system functions are shared
        if (*this.add(AS_C_SCRIPT_FUNCTION_FUNC_TYPE).cast::<i32>() == AS_FUNC_SYSTEM) {
            return true;
        }

        if (!(*this.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>()).is_null()
            && ((*((*this.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>())
                .add(AS_C_TYPE_INFO_FLAGS))
            .cast::<u32>()
                & AS_OBJ_SHARED)
                != 0u32))
        {
            return true;
        }
        // funcdefs that are registered by the application are shared
        if ((*this.add(AS_C_SCRIPT_FUNCTION_FUNC_TYPE).cast::<i32>() == AS_FUNC_FUNCDEF)
            && (*this.add(AS_C_SCRIPT_FUNCTION_MODULE).cast::<Ptr>()).is_null())
        {
            return true;
        }
        // Functions that have been specifically marked as shared are shared
        super::candidate::test(this.add(AS_C_SCRIPT_FUNCTION_TRAITS), AS_TRAIT_SHARED)
    }
}

// asCScriptFunction::IsFinal

// internal
#[unsafe(export_name = "_ZNK17asCScriptFunction7IsFinalEv")]
unsafe extern "C" fn as_c_script_function_is_final(this: Ptr) -> bool {
    unsafe { super::candidate::test(this.add(AS_C_SCRIPT_FUNCTION_TRAITS), AS_TRAIT_FINAL) }
}

// asCScriptFunction::IsOverride

// internal
#[unsafe(export_name = "_ZNK17asCScriptFunction10IsOverrideEv")]
unsafe extern "C" fn as_c_script_function_is_override(this: Ptr) -> bool {
    unsafe { super::candidate::test(this.add(AS_C_SCRIPT_FUNCTION_TRAITS), AS_TRAIT_OVERRIDE) }
}
