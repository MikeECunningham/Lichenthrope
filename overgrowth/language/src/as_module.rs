//! Altered Rust implementation of AngelScript 2.32 as_module.cpp.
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
#[path = "module/lifetime.rs"]
pub(super) mod lifetime;
const AS_C_MODULE_NAME: usize = 8;
const AS_C_MODULE_ENGINE: usize = 32;
const AS_C_MODULE_USER_DATA: usize = 48;
const AS_C_MODULE_BUILDER: usize = 40;
const AS_C_MODULE_IS_GLOBAL_VAR_INITIALIZED: usize = 496;
const AS_C_MODULE_ACCESS_MASK: usize = 80;
const AS_C_SCRIPT_ENGINE_NAME_SPACES: usize = 5256;
const AS_C_MODULE_DEFAULT_NAMESPACE: usize = 88;
const AS_C_SCRIPT_ENGINE_CLEAN_MODULE_FUNCS: usize = 5376;
const S_MODULE_CLEAN_TYPE: usize = 0;
const S_MODULE_CLEAN_CLEAN_FUNC: usize = 8;
const AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK: usize = 5536;
const AS_C_SCRIPT_ENGINE_DISCARDED_MODULES: usize = 2144;
const AS_C_SCRIPT_ENGINE_LAST_MODULE: usize = 2128;
const AS_C_SCRIPT_ENGINE_SCRIPT_MODULES: usize = 2096;
const AS_C_SCRIPT_ENGINE_SHUTTING_DOWN: usize = 5652;
const AS_C_SCRIPT_ENGINE_EP: usize = 5592;
const AUTO_GARBAGE_COLLECT: usize = 33;
const AS_S_NAME_SPACE_NAME: usize = 0;
const AS_C_SCRIPT_ENGINE_TOK: usize = 2184;
const COPY_SCRIPT_SECTIONS: usize = 2;
const AS_C_MODULE_SCRIPT_FUNCTIONS: usize = 96;
const AS_C_SCRIPT_ENGINE_CONFIG_FAILED: usize = 1608;
const INIT_GLOBAL_VARS_AFTER_BUILD: usize = 12;
const AS_C_MODULE_GLOBAL_FUNCTIONS: usize = 128;
const AS_C_MODULE_SCRIPT_GLOBALS: usize = 344;
const AS_C_GLOBAL_PROPERTY_TYPE: usize = 24;
const AS_C_GLOBAL_PROPERTY_NAME: usize = 0;
const AS_C_SCRIPT_FUNCTION_SCRIPT_DATA: usize = 320;
const SCRIPT_FUNCTION_DATA_SCRIPT_SECTION_IDX: usize = 224;
const AS_C_SCRIPT_ENGINE_SCRIPT_SECTION_NAMES: usize = 4336;
const AS_C_TYPE_INFO_FLAGS: usize = 48;
const AS_C_OBJECT_TYPE_BEH: usize = 320;
const AS_S_TYPE_BEHAVIOUR_RELEASE: usize = 32;
const AS_S_TYPE_BEHAVIOUR_DESTRUCT: usize = 20;
const AS_C_SCRIPT_FUNCTION_EXTERNAL_REF_COUNT: usize = 8;
const AS_C_MODULE_CLASS_TYPES: usize = 504;
const AS_C_TYPE_INFO_EXTERNAL_REF_COUNT: usize = 112;
const AS_C_MODULE_FUNC_DEFS: usize = 600;
const AS_C_FUNCDEF_TYPE_FUNCDEF: usize = 120;
const AS_C_MODULE_TEMPLATE_INSTANCES: usize = 312;
const AS_C_MODULE_BIND_INFORMATIONS: usize = 280;
const S_BIND_INFO_IMPORTED_FUNCTION_SIGNATURE: usize = 0;
const AS_C_TYPE_INFO_MODULE: usize = 72;
const AS_C_SCRIPT_ENGINE_SHARED_SCRIPT_TYPES: usize = 4240;
const AS_C_MODULE_ENUM_TYPES: usize = 536;
const AS_C_MODULE_TYPE_DEFS: usize = 568;
const AS_C_SCRIPT_FUNCTION_MODULE: usize = 32;
const AS_C_BUILDER_SILENT: usize = 8;
const AS_C_SCRIPT_FUNCTION_NAME: usize = 72;
const AS_C_SCRIPT_FUNCTION_RETURN_TYPE: usize = 96;
const AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES: usize = 120;
const AS_C_SCRIPT_FUNCTION_NAME_SPACE: usize = 280;
const AS_C_SCRIPT_FUNCTION_OBJECT_TYPE: usize = 256;
const AS_C_GLOBAL_PROPERTY_REF_COUNT: usize = 108;
const AS_C_THREAD_LOCAL_DATA_STRING: usize = 32;
const AS_C_GLOBAL_PROPERTY_NAME_SPACE: usize = 56;
const AS_C_TYPE_INFO_NAME: usize = 8;
const AS_C_TYPE_INFO_NAME_SPACE: usize = 32;
const AS_C_SCRIPT_ENGINE_FREE_IMPORTED_FUNCTION_IDXS: usize = 2056;
const AS_C_SCRIPT_ENGINE_IMPORTED_FUNCTIONS: usize = 2024;
const AS_C_SCRIPT_FUNCTION_ID: usize = 268;
const AS_C_SCRIPT_FUNCTION_FUNC_TYPE: usize = 272;
const SCRIPT_FUNCTION_DATA_DECLARED_AT: usize = 228;
const AS_C_SCRIPT_FUNCTION_PARAMETER_NAMES: usize = 152;
const AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS: usize = 184;
const AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS: usize = 216;
const AS_C_SCRIPT_FUNCTION_TRAITS: usize = 248;
const SCRIPT_FUNCTION_DATA_BYTE_CODE: usize = 0;
const S_BIND_INFO_BOUND_FUNCTION_ID: usize = 32;
const S_BIND_INFO_IMPORT_FROM_MODULE: usize = 8;
const AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS: usize = 1928;
const AS_C_SCRIPT_ENGINE_VAR_ADDRESS_MAP: usize = 1864;
const AS_C_SCRIPT_ENGINE_FUNC_DEFS: usize = 4304;
const AS_C_OBJECT_TYPE_CHILD_FUNC_DEFS: usize = 288;
const AS_C_FUNCDEF_TYPE_PARENT_CLASS: usize = 128;
const AS_INVALID_ARG: i32 = -5i32;
const TT_IDENTIFIER: u32 = 5u32;
const TT_SCOPE: u32 = 36u32;
const AS_INVALID_DECLARATION: i32 = -10i32;
const AS_OUT_OF_MEMORY: i32 = -27i32;
const AS_MSGTYPE_ERROR: u32 = 0u32;
const AS_MODULE_IS_IN_USE: i32 = -28i32;
const AS_INVALID_CONFIGURATION: i32 = -17i32;
const AS_SUCCESS: i32 = 0i32;
const AS_ERROR: i32 = -1i32;
const AS_EXECUTION_FINISHED: u32 = 0u32;
const AS_EXECUTION_EXCEPTION: u32 = 3u32;
const AS_MSGTYPE_INFORMATION: u32 = 2u32;
const AS_INIT_GLOBAL_VARS_FAILED: i32 = -26i32;
const AS_OBJ_REF: u32 = 1u32;
const AS_MSGTYPE_WARNING: u32 = 1u32;
const AS_FUNC_DUMMY: i32 = -1i32;
const AS_MULTIPLE_FUNCTIONS: i32 = -14i32;
const AS_NO_FUNCTION: i32 = -6i32;
const AS_NO_GLOBAL_VAR: i32 = -16i32;
const AS_INVALID_TYPE: i32 = -12i32;
const AS_FUNC_INTERFACE: i32 = 2i32;
const AS_FUNC_SCRIPT: i32 = 1i32;
const AS_TRAIT_SHARED: u32 = 128u32;
const AS_BC_FUNC_PTR: u32 = 177u32;
const AS_FUNC_IMPORTED: i32 = 5i32;
const AS_INVALID_INTERFACE: i32 = -18i32;
const AS_CANT_BIND_ALL_FUNCTIONS: i32 = -19i32;
const AS_COMP_ADD_TO_MODULE: u32 = 1u32;
const AS_FUNC_FUNCDEF: i32 = 4i32;
mod ffi {
    use super::Ptr;
    unsafe extern "C" {
        #[link_name = "_ZNK15asCScriptEngine16CallObjectMethodEPvi"]
        pub(super) fn as_c_script_engine_call_object_method(object: Ptr, a0: Ptr, a1: i32);
        #[link_name = "_ZN17asCScriptFunctionC1EP15asCScriptEngineP9asCModule11asEFuncType"]
        pub(super) fn init_as_c_script_function(object: Ptr, a0: Ptr, a1: Ptr, a2: i32);
        #[link_name = "_ZN14asCFuncdefTypeC1EP15asCScriptEngineP17asCScriptFunction"]
        pub(super) fn init_as_c_funcdef_type(object: Ptr, a0: Ptr, a1: Ptr);
    }
}
// asCModule::asCModule

// internal
unsafe fn initialize_as_c_module_as_c_module(this: Ptr, mut name: Ptr, mut engine: Ptr) {
    unsafe {
        super::as_string::assign_c(this.add(AS_C_MODULE_NAME), name);
        *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>() = engine;
        {
            let mut tmp = std::pin::pin!(Storage::<32>::new(Some(array::Array::<u64>::destroy)));
            array::Array::<u64>::assign(
                this.add(AS_C_MODULE_USER_DATA),
                tmp.create(|dst| {
                    array::Array::<u64>::reserve(dst, (0i32 as u32));
                }),
            );
        }
        *this.add(AS_C_MODULE_BUILDER).cast::<Ptr>() = null_mut::<u8>();
        *this
            .add(AS_C_MODULE_IS_GLOBAL_VAR_INITIALIZED)
            .cast::<bool>() = false;
        *this.add(AS_C_MODULE_ACCESS_MASK).cast::<u32>() = (1i32 as u32);
        *this.add(AS_C_MODULE_DEFAULT_NAMESPACE).cast::<Ptr>() =
            *(array::Array::<Ptr>::at(engine.add(AS_C_SCRIPT_ENGINE_NAME_SPACES), (0i32 as u32)))
                .cast::<Ptr>();
    }
}

// asCModule::~asCModule

// internal
unsafe fn destroy_as_c_module_as_c_module(this: Ptr) {
    unsafe {
        self::as_c_module_internal_reset(this);
        // The builder is not removed by InternalReset because it holds the script
        // sections that will be built, so we need to explictly remove it now if it exists
        if (!(*this.add(AS_C_MODULE_BUILDER).cast::<Ptr>()).is_null()) {
            {
                let mut tmp: Ptr = *this.add(AS_C_MODULE_BUILDER).cast::<Ptr>();
                super::as_builder::dispose_as_c_builder(
                    *this.add(AS_C_MODULE_BUILDER).cast::<Ptr>(),
                );
                as_memory::release(tmp);
            }
            *this.add(AS_C_MODULE_BUILDER).cast::<Ptr>() = null_mut::<u8>();
        }
        if (!(*this.add(AS_C_MODULE_ENGINE).cast::<Ptr>()).is_null()) {
            // Clean the user data
            {
                let mut n: u32 = (0i32 as u32);
                while (n < array::get_length(this.add(AS_C_MODULE_USER_DATA))) {
                    {
                        if (*(array::Array::<u64>::at(
                            this.add(AS_C_MODULE_USER_DATA),
                            n.wrapping_add(1i32 as u32),
                        ))
                        .cast::<u64>()
                            != 0u64)
                        {
                            {
                                let mut c: u32 = (0i32 as u32);
                                while (c < array::get_length(
                                    (*this.add(AS_C_MODULE_ENGINE).cast::<Ptr>())
                                        .add(AS_C_SCRIPT_ENGINE_CLEAN_MODULE_FUNCS),
                                )) {
                                    {
                                        if (*((super::array::raw_at::<16>(
                                            (*this.add(AS_C_MODULE_ENGINE).cast::<Ptr>())
                                                .add(AS_C_SCRIPT_ENGINE_CLEAN_MODULE_FUNCS),
                                            c,
                                        ))
                                        .add(S_MODULE_CLEAN_TYPE))
                                        .cast::<u64>()
                                            == *(array::Array::<u64>::at(
                                                this.add(AS_C_MODULE_USER_DATA),
                                                n,
                                            ))
                                            .cast::<u64>())
                                        {
                                            std::mem::transmute::<
                                                Ptr,
                                                unsafe extern "C" fn(Ptr) -> (),
                                            >(
                                                *((super::array::raw_at::<16>(
                                                    (*this.add(AS_C_MODULE_ENGINE).cast::<Ptr>())
                                                        .add(AS_C_SCRIPT_ENGINE_CLEAN_MODULE_FUNCS),
                                                    c,
                                                ))
                                                .add(S_MODULE_CLEAN_CLEAN_FUNC))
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
            super::as_thread::exclusive(
                (*this.add(AS_C_MODULE_ENGINE).cast::<Ptr>())
                    .add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK),
            );

            {
                let mut tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                array::Array::<Ptr>::remove_value(
                    (*this.add(AS_C_MODULE_ENGINE).cast::<Ptr>())
                        .add(AS_C_SCRIPT_ENGINE_DISCARDED_MODULES),
                    tmp_2.put(this),
                );
            }
            super::as_thread::release_write(
                (*this.add(AS_C_MODULE_ENGINE).cast::<Ptr>())
                    .add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK),
            );
        }
    }
}

// asCModule::Discard

// interface
#[unsafe(export_name = "_ZN9asCModule7DiscardEv")]
unsafe extern "C" fn as_c_module_discard(this: Ptr) {
    unsafe {
        // Reset the global variables already so that no object in the global variables keep the module alive forever.
        // If any live object tries to access the global variables during clean up they will fail with a script exception,
        // so the application must keep that in mind before discarding a module.
        self::as_c_module_call_exit(this);
        // Keep a local copy of the engine pointer, because once the module is moved do the discarded
        // pile, it is possible that another thread might discard it while we are still in here. So no
        // further access to members may be done after that
        let mut l_engine: Ptr = *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>();
        super::as_thread::exclusive(
            (*this.add(AS_C_MODULE_ENGINE).cast::<Ptr>()).add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK),
        );
        if (*l_engine.add(AS_C_SCRIPT_ENGINE_LAST_MODULE).cast::<Ptr>() == this) {
            *l_engine.add(AS_C_SCRIPT_ENGINE_LAST_MODULE).cast::<Ptr>() = null_mut::<u8>();
        }
        {
            let mut tmp = std::pin::pin!(Storage::<8>::new(None));
            array::Array::<Ptr>::remove_value(
                l_engine.add(AS_C_SCRIPT_ENGINE_SCRIPT_MODULES),
                tmp.put(this),
            );
        }
        {
            let mut tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            array::Array::<Ptr>::push_last(
                l_engine.add(AS_C_SCRIPT_ENGINE_DISCARDED_MODULES),
                tmp_2.put(this),
            );
        }
        super::as_thread::release_write(l_engine.add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK));
        // Allow the engine to go over the list of discarded modules to see what can be cleaned up at this moment.
        // Don't do this if the engine is already shutting down, as it will be done explicitly by the engine itself with error reporting
        if (!(*l_engine
            .add(AS_C_SCRIPT_ENGINE_SHUTTING_DOWN)
            .cast::<bool>()))
        {
            if (*l_engine
                .add(AS_C_SCRIPT_ENGINE_EP)
                .add(AUTO_GARBAGE_COLLECT)
                .cast::<bool>())
            {
                super::dispatch::c_script_engine_garbage_collect(l_engine);
            } else {
                // GarbageCollect calls DeleteDiscardedModules, so no need
                // to call it again if we already called GarbageCollect
                super::as_scriptengine::as_c_script_engine_delete_discarded_modules(l_engine);
            }
        }
    }
}

// asCModule::SetUserData

// interface
#[unsafe(export_name = "_ZN9asCModule11SetUserDataEPvm")]
unsafe extern "C" fn as_c_module_set_user_data(
    this: Ptr,
    mut data: Ptr,
    mut type_value: u64,
) -> Ptr {
    unsafe {
        super::as_thread::exclusive(
            (*this.add(AS_C_MODULE_ENGINE).cast::<Ptr>()).add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK),
        );
        // It is not intended to store a lot of different types of userdata,
        // so a more complex structure like a associative map would just have
        // more overhead than a simple array.
        {
            let mut n: u32 = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_MODULE_USER_DATA))) {
                {
                    if (*(array::Array::<u64>::at(this.add(AS_C_MODULE_USER_DATA), n))
                        .cast::<u64>()
                        == type_value)
                    {
                        let mut old_data: Ptr = (*(array::Array::<u64>::at(
                            this.add(AS_C_MODULE_USER_DATA),
                            n.wrapping_add(1i32 as u32),
                        ))
                        .cast::<u64>() as Ptr);
                        *(array::Array::<u64>::at(
                            this.add(AS_C_MODULE_USER_DATA),
                            n.wrapping_add(1i32 as u32),
                        ))
                        .cast::<u64>() = (data as u64);
                        super::as_thread::release_write(
                            (*this.add(AS_C_MODULE_ENGINE).cast::<Ptr>())
                                .add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK),
                        );
                        return old_data;
                    }
                }
                n = n.wrapping_add(2i32 as u32);
            }
        }
        array::Array::<u64>::push_last(
            this.add(AS_C_MODULE_USER_DATA),
            (&raw mut type_value).cast::<u8>(),
        );
        {
            let mut tmp = std::pin::pin!(Storage::<8>::new(None));
            array::Array::<u64>::push_last(this.add(AS_C_MODULE_USER_DATA), tmp.put(data as u64));
        }
        super::as_thread::release_write(
            (*this.add(AS_C_MODULE_ENGINE).cast::<Ptr>()).add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK),
        );
        null_mut::<u8>()
    }
}

// asCModule::GetUserData

// interface
#[unsafe(export_name = "_ZNK9asCModule11GetUserDataEm")]
unsafe extern "C" fn as_c_module_get_user_data(this: Ptr, mut type_value: u64) -> Ptr {
    unsafe {
        super::as_thread::shared(
            (*this.add(AS_C_MODULE_ENGINE).cast::<Ptr>()).add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK),
        );
        {
            let mut n: u32 = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_MODULE_USER_DATA))) {
                {
                    if (*(array::Array::<u64>::at(this.add(AS_C_MODULE_USER_DATA), n))
                        .cast::<u64>()
                        == type_value)
                    {
                        let mut ud: Ptr = (*(array::Array::<u64>::at(
                            this.add(AS_C_MODULE_USER_DATA),
                            n.wrapping_add(1i32 as u32),
                        ))
                        .cast::<u64>() as Ptr);
                        super::as_thread::release_read(
                            (*this.add(AS_C_MODULE_ENGINE).cast::<Ptr>())
                                .add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK),
                        );
                        return ud;
                    }
                }
                n = n.wrapping_add(2i32 as u32);
            }
        }
        super::as_thread::release_read(
            (*this.add(AS_C_MODULE_ENGINE).cast::<Ptr>()).add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK),
        );
        null_mut::<u8>()
    }
}

// asCModule::GetEngine

// interface
#[unsafe(export_name = "_ZNK9asCModule9GetEngineEv")]
unsafe extern "C" fn as_c_module_get_engine(this: Ptr) -> Ptr {
    unsafe { *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>() }
}

// asCModule::SetName

// interface
#[unsafe(export_name = "_ZN9asCModule7SetNameEPKc")]
unsafe extern "C" fn as_c_module_set_name(this: Ptr, mut in_name: Ptr) {
    unsafe {
        super::as_string::assign_c(this.add(AS_C_MODULE_NAME), in_name);
    }
}

// asCModule::GetName

// interface
#[unsafe(export_name = "_ZNK9asCModule7GetNameEv")]
unsafe extern "C" fn as_c_module_get_name(this: Ptr) -> Ptr {
    unsafe { super::as_string::address_const(this.add(AS_C_MODULE_NAME)) }
}

// asCModule::GetDefaultNamespace

// interface
#[unsafe(export_name = "_ZNK9asCModule19GetDefaultNamespaceEv")]
unsafe extern "C" fn as_c_module_get_default_namespace(this: Ptr) -> Ptr {
    unsafe {
        super::as_string::address(
            (*this.add(AS_C_MODULE_DEFAULT_NAMESPACE).cast::<Ptr>()).add(AS_S_NAME_SPACE_NAME),
        )
    }
}

// asCModule::SetDefaultNamespace

// interface
#[unsafe(export_name = "_ZN9asCModule19SetDefaultNamespaceEPKc")]
unsafe extern "C" fn as_c_module_set_default_namespace(this: Ptr, mut name_space: Ptr) -> i32 {
    unsafe {
        // TODO: cleanup: This function is similar to asCScriptEngine::SetDefaultNamespace. Can we reuse the code?
        if name_space.is_null() {
            return AS_INVALID_ARG;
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
                        (*this.add(AS_C_MODULE_ENGINE).cast::<Ptr>()).add(AS_C_SCRIPT_ENGINE_TOK),
                        super::as_string::address(ns).wrapping_offset(pos as isize),
                        super::as_string::length(ns).wrapping_sub(pos),
                        (&raw mut len).cast::<u8>(),
                    );
                    if ((expect_identifier && ((t as i32) != (TT_IDENTIFIER as i32)))
                        || (!expect_identifier && ((t as i32) != (TT_SCOPE as i32))))
                    {
                        return AS_INVALID_DECLARATION;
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
        *this.add(AS_C_MODULE_DEFAULT_NAMESPACE).cast::<Ptr>() =
            super::as_scriptengine::as_c_script_engine_add_name_space(
                *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
                super::as_string::address(ns),
            );
        0i32
    }
}

// asCModule::AddScriptSection

// interface
#[unsafe(export_name = "_ZN9asCModule16AddScriptSectionEPKcS1_mi")]
unsafe extern "C" fn as_c_module_add_script_section(
    this: Ptr,
    mut in_name: Ptr,
    mut in_code: Ptr,
    mut in_code_length: u64,
    mut in_line_offset: i32,
) -> i32 {
    unsafe {
        if ((*this.add(AS_C_MODULE_BUILDER).cast::<Ptr>()).is_null()) {
            *this.add(AS_C_MODULE_BUILDER).cast::<Ptr>() = {
                let placement = as_memory::allocate(496u64);
                super::as_builder::construct_as_c_builder(
                    placement,
                    *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
                    this,
                );
                placement
            };
            if (*this.add(AS_C_MODULE_BUILDER).cast::<Ptr>()).is_null() {
                return AS_OUT_OF_MEMORY;
            }
        }
        super::as_builder::as_c_builder_add_code(
            *this.add(AS_C_MODULE_BUILDER).cast::<Ptr>(),
            in_name,
            in_code,
            (in_code_length as i32),
            in_line_offset,
            super::as_scriptengine::as_c_script_engine_get_script_section_name_index(
                *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
                (if !in_name.is_null() {
                    in_name
                } else {
                    c_text(c"")
                }),
            ),
            *(((*this.add(AS_C_MODULE_ENGINE).cast::<Ptr>()).add(AS_C_SCRIPT_ENGINE_EP))
                .add(COPY_SCRIPT_SECTIONS))
            .cast::<bool>(),
        )
    }
}

// asCModule::JITCompile

// internal
#[unsafe(export_name = "_ZN9asCModule10JITCompileEv")]
pub(crate) unsafe extern "C" fn as_c_module_jit_compile(this: Ptr) {
    unsafe {
        let mut jit: Ptr = super::dispatch::c_script_engine_get_jit_compiler(
            *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
        );
        if jit.is_null() {
            return;
        }
        {
            let mut i: u32 = (0i32 as u32);
            while (i < array::get_length(this.add(AS_C_MODULE_SCRIPT_FUNCTIONS))) {
                {
                    super::as_scriptfunction::as_c_script_function_jit_compile(
                        *(array::Array::<Ptr>::at(this.add(AS_C_MODULE_SCRIPT_FUNCTIONS), i))
                            .cast::<Ptr>(),
                    );
                }
                i = i.wrapping_add(1u32);
            }
        }
    }
}

// asCModule::Build

// interface
#[unsafe(export_name = "_ZN9asCModule5BuildEv")]
unsafe extern "C" fn as_c_module_build(this: Ptr) -> i32 {
    unsafe {
        // Don't allow the module to be rebuilt if there are still
        // external references that will need the previous code
        // TODO: interface: The asIScriptModule must have a method for querying if the module is used
        if self::as_c_module_has_external_references(this, false) {
            super::dispatch::c_script_engine_write_message(
                *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
                c_text(c""),
                0i32,
                0i32,
                AS_MSGTYPE_ERROR,
                c_text(c"The module is still in use and cannot be rebuilt. Discard it and request another module"),
            );
            return AS_MODULE_IS_IN_USE;
        }
        // Only one thread may build at one time
        // TODO: It should be possible to have multiple threads perform compilations
        let mut r: i32 = super::as_scriptengine::as_c_script_engine_request_build(
            *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
        );
        if (r < 0i32) {
            return r;
        }
        super::as_scriptengine::as_c_script_engine_prepare_engine(
            *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
        );
        if (*((*this.add(AS_C_MODULE_ENGINE).cast::<Ptr>()).add(AS_C_SCRIPT_ENGINE_CONFIG_FAILED))
            .cast::<bool>())
        {
            super::dispatch::c_script_engine_write_message(
                *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
                c_text(c""),
                0i32,
                0i32,
                AS_MSGTYPE_ERROR,
                c_text(c"Invalid configuration. Verify the registered application interface."),
            );
            super::as_scriptengine::as_c_script_engine_build_completed(
                *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
            );
            return AS_INVALID_CONFIGURATION;
        }
        self::as_c_module_internal_reset(this);
        if ((*this.add(AS_C_MODULE_BUILDER).cast::<Ptr>()).is_null()) {
            super::as_scriptengine::as_c_script_engine_build_completed(
                *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
            );
            return AS_SUCCESS;
        }
        // Compile the script
        r = super::as_builder::as_c_builder_build(*this.add(AS_C_MODULE_BUILDER).cast::<Ptr>());
        {
            let mut tmp: Ptr = *this.add(AS_C_MODULE_BUILDER).cast::<Ptr>();
            super::as_builder::dispose_as_c_builder(*this.add(AS_C_MODULE_BUILDER).cast::<Ptr>());
            as_memory::release(tmp);
        }
        *this.add(AS_C_MODULE_BUILDER).cast::<Ptr>() = null_mut::<u8>();
        if (r < 0i32) {
            // Reset module again
            self::as_c_module_internal_reset(this);
            super::as_scriptengine::as_c_script_engine_build_completed(
                *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
            );
            return r;
        }
        self::as_c_module_jit_compile(this);
        super::as_scriptengine::as_c_script_engine_prepare_engine(
            *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
        );
        super::as_scriptengine::as_c_script_engine_build_completed(
            *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
        );
        // Initialize global variables
        if ((r >= 0i32)
            && *(((*this.add(AS_C_MODULE_ENGINE).cast::<Ptr>()).add(AS_C_SCRIPT_ENGINE_EP))
                .add(INIT_GLOBAL_VARS_AFTER_BUILD))
            .cast::<bool>())
        {
            r = super::dispatch::c_module_reset_global_vars(this, null_mut::<u8>());
        }
        r
    }
}

// asCModule::ResetGlobalVars

// interface
#[unsafe(export_name = "_ZN9asCModule15ResetGlobalVarsEP16asIScriptContext")]
unsafe extern "C" fn as_c_module_reset_global_vars(this: Ptr, mut ctx: Ptr) -> i32 {
    unsafe {
        if (*this
            .add(AS_C_MODULE_IS_GLOBAL_VAR_INITIALIZED)
            .cast::<bool>())
        {
            self::as_c_module_call_exit(this);
        }
        self::as_c_module_call_init(this, ctx)
    }
}

// asCModule::GetFunctionByIndex

// interface
#[unsafe(export_name = "_ZNK9asCModule18GetFunctionByIndexEj")]
unsafe extern "C" fn as_c_module_get_function_by_index(this: Ptr, mut index: u32) -> Ptr {
    unsafe { super::symbols::get(this.add(AS_C_MODULE_GLOBAL_FUNCTIONS), index) }
}

// asCModule::CallInit

// internal
#[unsafe(export_name = "_ZN9asCModule8CallInitEP16asIScriptContext")]
pub(crate) unsafe extern "C" fn as_c_module_call_init(this: Ptr, mut my_ctx: Ptr) -> i32 {
    unsafe {
        if (*this
            .add(AS_C_MODULE_IS_GLOBAL_VAR_INITIALIZED)
            .cast::<bool>())
        {
            return AS_ERROR;
        }
        // Each global variable needs to be cleared individually
        let mut it_storage = std::pin::pin!(Storage::<16>::new(None));
        let it = it_storage.create(|dst| {
            super::symbols::list(dst, this.add(AS_C_MODULE_SCRIPT_GLOBALS));
        });
        while super::symbols::valid(it) {
            let mut desc: Ptr = super::symbols::current(it);
            super::records::fill(
                super::as_globalproperty::as_c_global_property_get_address_of_value(desc),
                0i32,
                4u64.wrapping_mul(
                    (super::as_datatype::as_c_data_type_get_size_on_stack_d_words(
                        desc.add(AS_C_GLOBAL_PROPERTY_TYPE),
                    ) as u64),
                ),
            );
            super::symbols::next(it, 0i32);
        }
        // Call the init function for each of the global variables
        let mut ctx: Ptr = my_ctx;
        let mut r: i32 = (AS_EXECUTION_FINISHED as i32);
        {
            let mut tmp = std::pin::pin!(Storage::<16>::new(None));
            super::symbols::assign(
                it,
                tmp.create(|dst| {
                    super::symbols::list(dst, this.add(AS_C_MODULE_SCRIPT_GLOBALS));
                }),
            );
        }
        'cycle_2: while (super::symbols::valid(it) && (r == (AS_EXECUTION_FINISHED as i32))) {
            let mut desc_2: Ptr = super::symbols::current(it);
            super::symbols::next(it, 0i32);
            if (!super::as_globalproperty::as_c_global_property_get_init_func(desc_2).is_null()) {
                if ctx.is_null() {
                    ctx = super::dispatch::c_script_engine_request_context(
                        *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
                    );
                    if ctx.is_null() {
                        break 'cycle_2;
                    }
                }
                r = super::dispatch::i_script_context_prepare(
                    ctx,
                    super::as_globalproperty::as_c_global_property_get_init_func(desc_2),
                );
                if (r >= 0i32) {
                    r = super::dispatch::i_script_context_execute(ctx);
                    if (r != (AS_EXECUTION_FINISHED as i32)) {
                        let mut msg_storage =
                            std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                        let msg = msg_storage.create(|dst| {
                            super::as_string::init(dst);
                        });
                        super::as_string::format_name(
                            msg,
                            c_text(c"Failed to initialize global variable '%s'"),
                            super::as_string::address(desc_2.add(AS_C_GLOBAL_PROPERTY_NAME)),
                        );
                        let mut func: Ptr =
                            super::as_globalproperty::as_c_global_property_get_init_func(desc_2);
                        super::dispatch::c_script_engine_write_message(
                            *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
                            (if (*((*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                                .add(SCRIPT_FUNCTION_DATA_SCRIPT_SECTION_IDX))
                            .cast::<i32>()
                                >= 0i32)
                            {
                                super::as_string::address(
                                    *(array::Array::<Ptr>::at(
                                        (*this.add(AS_C_MODULE_ENGINE).cast::<Ptr>())
                                            .add(AS_C_SCRIPT_ENGINE_SCRIPT_SECTION_NAMES),
                                        (*((*func
                                            .add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA)
                                            .cast::<Ptr>())
                                        .add(SCRIPT_FUNCTION_DATA_SCRIPT_SECTION_IDX))
                                        .cast::<i32>()
                                            as u32),
                                    ))
                                    .cast::<Ptr>(),
                                )
                            } else {
                                c_text(c"")
                            }),
                            (super::as_scriptfunction::as_c_script_function_get_line_number(
                                func,
                                0i32,
                                null_mut::<u8>(),
                            ) & 1048575i32),
                            (super::as_scriptfunction::as_c_script_function_get_line_number(
                                func,
                                0i32,
                                null_mut::<u8>(),
                            ))
                            .wrapping_shr(20i32 as u32),
                            AS_MSGTYPE_ERROR,
                            super::as_string::address(msg),
                        );
                        if (r == (AS_EXECUTION_EXCEPTION as i32)) {
                            let mut function: Ptr =
                                super::dispatch::i_script_context_get_exception_function(ctx);
                            super::as_string::format_names(
                                msg,
                                c_text(c"Exception '%s' in '%s'"),
                                super::dispatch::i_script_context_get_exception_string(ctx),
                                super::dispatch::i_script_function_get_declaration(function),
                            );
                            super::dispatch::c_script_engine_write_message(
                                *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
                                super::dispatch::i_script_function_get_script_section_name(
                                    function,
                                ),
                                super::dispatch::i_script_context_get_exception_line_number(ctx),
                                0i32,
                                AS_MSGTYPE_INFORMATION,
                                super::as_string::address(msg),
                            );
                        }
                    }
                }
            }
        }
        if (!ctx.is_null() && my_ctx.is_null()) {
            super::dispatch::c_script_engine_return_context(
                *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
                ctx,
            );
            ctx = null_mut::<u8>();
        }
        // Even if the initialization failed we need to set the
        // flag that the variables have been initialized, otherwise
        // the module won't free those variables that really were
        // initialized.
        *this
            .add(AS_C_MODULE_IS_GLOBAL_VAR_INITIALIZED)
            .cast::<bool>() = true;
        if (r != (AS_EXECUTION_FINISHED as i32)) {
            return AS_INIT_GLOBAL_VARS_FAILED;
        }
        AS_SUCCESS
    }
}

// asCModule::UninitializeGlobalProp

// internal
#[unsafe(export_name = "_ZN9asCModule22UninitializeGlobalPropEP17asCGlobalProperty")]
pub(crate) unsafe extern "C" fn as_c_module_uninitialize_global_prop(this: Ptr, mut prop: Ptr) {
    unsafe {
        if prop.is_null() {
            return;
        }
        if (super::as_datatype::as_c_data_type_is_object(prop.add(AS_C_GLOBAL_PROPERTY_TYPE))) {
            let mut obj: Ptr =
                super::as_globalproperty::as_c_global_property_get_address_of_value(prop);
            if (!(*obj.cast::<Ptr>()).is_null()) {
                let mut ot: Ptr = super::as_typeinfo::cast_to_object_type(
                    super::as_datatype::info(prop.add(AS_C_GLOBAL_PROPERTY_TYPE)),
                );
                if ((*ot.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_REF) != 0u32) {
                    if (*ot
                        .add(AS_C_OBJECT_TYPE_BEH)
                        .add(AS_S_TYPE_BEHAVIOUR_RELEASE)
                        .cast::<i32>()
                        != 0i32)
                    {
                        ffi::as_c_script_engine_call_object_method(
                            *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
                            *obj.cast::<Ptr>(),
                            *ot.add(AS_C_OBJECT_TYPE_BEH)
                                .add(AS_S_TYPE_BEHAVIOUR_RELEASE)
                                .cast::<i32>(),
                        );
                    }
                } else {
                    if (*ot
                        .add(AS_C_OBJECT_TYPE_BEH)
                        .add(AS_S_TYPE_BEHAVIOUR_DESTRUCT)
                        .cast::<i32>()
                        != 0i32)
                    {
                        ffi::as_c_script_engine_call_object_method(
                            *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
                            *obj.cast::<Ptr>(),
                            *ot.add(AS_C_OBJECT_TYPE_BEH)
                                .add(AS_S_TYPE_BEHAVIOUR_DESTRUCT)
                                .cast::<i32>(),
                        );
                    }
                    super::as_scriptengine::as_c_script_engine_call_free(
                        *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
                        *obj.cast::<Ptr>(),
                    );
                }
                // Set the address to 0 as someone might try to access the variable afterwards
                *obj.cast::<Ptr>() = null_mut::<u8>();
            }
        } else {
            if (super::as_datatype::as_c_data_type_is_funcdef(prop.add(AS_C_GLOBAL_PROPERTY_TYPE)))
            {
                let mut func: Ptr =
                    super::as_globalproperty::as_c_global_property_get_address_of_value(prop);
                if (!(*func.cast::<Ptr>()).is_null()) {
                    super::dispatch::c_script_function_release(*func.cast::<Ptr>());
                    *func.cast::<Ptr>() = null_mut::<u8>();
                }
            }
        }
    }
}

// asCModule::CallExit

// internal
#[unsafe(export_name = "_ZN9asCModule8CallExitEv")]
pub(crate) unsafe extern "C" fn as_c_module_call_exit(this: Ptr) {
    unsafe {
        if (!(*this
            .add(AS_C_MODULE_IS_GLOBAL_VAR_INITIALIZED)
            .cast::<bool>()))
        {
            return;
        }
        let mut it_storage = std::pin::pin!(Storage::<16>::new(None));
        let it = it_storage.create(|dst| {
            super::symbols::list(dst, this.add(AS_C_MODULE_SCRIPT_GLOBALS));
        });
        while super::symbols::valid(it) {
            self::as_c_module_uninitialize_global_prop(this, super::symbols::current(it));
            super::symbols::next(it, 0i32);
        }
        *this
            .add(AS_C_MODULE_IS_GLOBAL_VAR_INITIALIZED)
            .cast::<bool>() = false;
    }
}

// asCModule::HasExternalReferences

// internal
#[unsafe(export_name = "_ZN9asCModule21HasExternalReferencesEb")]
pub(crate) unsafe extern "C" fn as_c_module_has_external_references(
    this: Ptr,
    mut shutting_down: bool,
) -> bool {
    unsafe {
        let mut it_storage = std::pin::pin!(Storage::<16>::new(None));
        let it = it_storage.create(|dst| {
            super::symbols::list(dst, this.add(AS_C_MODULE_SCRIPT_GLOBALS));
        });
        while super::symbols::valid(it) {
            let mut desc: Ptr = super::symbols::current(it);
            if (!super::as_globalproperty::as_c_global_property_get_init_func(desc).is_null()
                && (super::as_atomic::get(
                    super::as_globalproperty::as_c_global_property_get_init_func(desc)
                        .add(AS_C_SCRIPT_FUNCTION_EXTERNAL_REF_COUNT),
                ) != 0u32))
            {
                if (!shutting_down) {
                    return true;
                } else {
                    let mut msg_storage =
                        std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                    let msg = msg_storage.create(|dst| {
                        super::as_string::init(dst);
                    });
                    super::as_string::format_name(
                        msg,
                        c_text(c"There is an external reference to an object in module '%s', preventing it from being deleted"),
                        super::as_string::address(this.add(AS_C_MODULE_NAME)),
                    );
                    super::dispatch::c_script_engine_write_message(
                        *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
                        c_text(c""),
                        0i32,
                        0i32,
                        AS_MSGTYPE_WARNING,
                        super::as_string::address(msg),
                    );
                    // TODO: Use a better error message
                    let mut tmp_name_storage =
                        std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                    let tmp_name = tmp_name_storage.create(|dst| {
                        super::as_string::join_left(
                            dst,
                            c_text(c"init "),
                            desc.add(AS_C_GLOBAL_PROPERTY_NAME),
                        );
                    });
                    super::as_string::format_name_number(
                        msg,
                        c_text(
                            c"The function in previous message is named '%s'. The func type is %d",
                        ),
                        super::as_string::address(tmp_name),
                        super::dispatch::c_script_function_get_func_type(
                            super::as_globalproperty::as_c_global_property_get_init_func(desc),
                        ),
                    );
                    super::dispatch::c_script_engine_write_message(
                        *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
                        c_text(c""),
                        0i32,
                        0i32,
                        AS_MSGTYPE_INFORMATION,
                        super::as_string::address(msg),
                    );
                }
            }
            super::symbols::next(it, 0i32);
        }
        {
            let mut n: u32 = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_MODULE_SCRIPT_FUNCTIONS))) {
                {
                    if (!(*(array::Array::<Ptr>::at(this.add(AS_C_MODULE_SCRIPT_FUNCTIONS), n))
                        .cast::<Ptr>())
                    .is_null()
                        && (super::as_atomic::get(
                            (*(array::Array::<Ptr>::at(this.add(AS_C_MODULE_SCRIPT_FUNCTIONS), n))
                                .cast::<Ptr>())
                            .add(AS_C_SCRIPT_FUNCTION_EXTERNAL_REF_COUNT),
                        ) != 0u32))
                    {
                        if (!shutting_down) {
                            return true;
                        } else {
                            let mut msg_2_storage =
                                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                            let msg_2 = msg_2_storage.create(|dst| {
                                super::as_string::init(dst);
                            });
                            super::as_string::format_name(
                                msg_2,
                                c_text(c"There is an external reference to an object in module '%s', preventing it from being deleted"),
                                super::as_string::address(this.add(AS_C_MODULE_NAME)),
                            );
                            super::dispatch::c_script_engine_write_message(
                                *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
                                c_text(c""),
                                0i32,
                                0i32,
                                AS_MSGTYPE_WARNING,
                                super::as_string::address(msg_2),
                            );
                            super::as_string::format_name_number(
                                msg_2,
                                c_text(c"The function in previous message is named '%s'. The func type is %d"),
                                super::dispatch::c_script_function_get_name(*(array::Array::<Ptr>::at(this.add(AS_C_MODULE_SCRIPT_FUNCTIONS), n)).cast::<Ptr>()),
                                super::dispatch::c_script_function_get_func_type(*(array::Array::<Ptr>::at(this.add(AS_C_MODULE_SCRIPT_FUNCTIONS), n)).cast::<Ptr>()),
                            );
                            super::dispatch::c_script_engine_write_message(
                                *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
                                c_text(c""),
                                0i32,
                                0i32,
                                AS_MSGTYPE_INFORMATION,
                                super::as_string::address(msg_2),
                            );
                        }
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        {
            let mut n_2: u32 = (0i32 as u32);
            while (n_2 < array::get_length(this.add(AS_C_MODULE_CLASS_TYPES))) {
                {
                    if (!(*(array::Array::<Ptr>::at(this.add(AS_C_MODULE_CLASS_TYPES), n_2))
                        .cast::<Ptr>())
                    .is_null()
                        && (super::as_atomic::get(
                            (*(array::Array::<Ptr>::at(this.add(AS_C_MODULE_CLASS_TYPES), n_2))
                                .cast::<Ptr>())
                            .add(AS_C_TYPE_INFO_EXTERNAL_REF_COUNT),
                        ) != 0u32))
                    {
                        if (!shutting_down) {
                            return true;
                        } else {
                            let mut msg_3_storage =
                                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                            let msg_3 = msg_3_storage.create(|dst| {
                                super::as_string::init(dst);
                            });
                            super::as_string::format_name(
                                msg_3,
                                c_text(c"There is an external reference to an object in module '%s', preventing it from being deleted"),
                                super::as_string::address(this.add(AS_C_MODULE_NAME)),
                            );
                            super::dispatch::c_script_engine_write_message(
                                *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
                                c_text(c""),
                                0i32,
                                0i32,
                                AS_MSGTYPE_WARNING,
                                super::as_string::address(msg_3),
                            );
                            super::as_string::format_name(
                                msg_3,
                                c_text(c"The builtin type in previous message is named '%s'"),
                                super::dispatch::c_type_info_get_name(
                                    *(array::Array::<Ptr>::at(
                                        this.add(AS_C_MODULE_CLASS_TYPES),
                                        n_2,
                                    ))
                                    .cast::<Ptr>(),
                                ),
                            );
                            super::dispatch::c_script_engine_write_message(
                                *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
                                c_text(c""),
                                0i32,
                                0i32,
                                AS_MSGTYPE_INFORMATION,
                                super::as_string::address(msg_3),
                            );
                        }
                    }
                }
                n_2 = n_2.wrapping_add(1u32);
            }
        }
        {
            let mut n_3: u32 = (0i32 as u32);
            while (n_3 < array::get_length(this.add(AS_C_MODULE_FUNC_DEFS))) {
                {
                    if (!(*(array::Array::<Ptr>::at(this.add(AS_C_MODULE_FUNC_DEFS), n_3))
                        .cast::<Ptr>())
                    .is_null()
                        && (super::as_atomic::get(
                            (*(array::Array::<Ptr>::at(this.add(AS_C_MODULE_FUNC_DEFS), n_3))
                                .cast::<Ptr>())
                            .add(AS_C_TYPE_INFO_EXTERNAL_REF_COUNT),
                        ) != 0u32))
                    {
                        if (!shutting_down) {
                            return true;
                        } else {
                            let mut msg_4_storage =
                                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                            let msg_4 = msg_4_storage.create(|dst| {
                                super::as_string::init(dst);
                            });
                            super::as_string::format_name(
                                msg_4,
                                c_text(c"There is an external reference to an object in module '%s', preventing it from being deleted"),
                                super::as_string::address(this.add(AS_C_MODULE_NAME)),
                            );
                            super::dispatch::c_script_engine_write_message(
                                *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
                                c_text(c""),
                                0i32,
                                0i32,
                                AS_MSGTYPE_WARNING,
                                super::as_string::address(msg_4),
                            );
                            super::as_string::format_name_number(
                                msg_4,
                                c_text(c"The function in previous message is named '%s'. The func type is %d"),
                                super::dispatch::c_type_info_get_name(*(array::Array::<Ptr>::at(this.add(AS_C_MODULE_FUNC_DEFS), n_3)).cast::<Ptr>()),
                                super::dispatch::c_script_function_get_func_type(
                                    *((*(array::Array::<Ptr>::at(this.add(AS_C_MODULE_FUNC_DEFS), n_3)).cast::<Ptr>()).add(AS_C_FUNCDEF_TYPE_FUNCDEF)).cast::<Ptr>(),
                                ),
                            );
                            super::dispatch::c_script_engine_write_message(
                                *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
                                c_text(c""),
                                0i32,
                                0i32,
                                AS_MSGTYPE_INFORMATION,
                                super::as_string::address(msg_4),
                            );
                        }
                    }
                }
                n_3 = n_3.wrapping_add(1u32);
            }
        }
        {
            let mut n_4: u32 = (0i32 as u32);
            while (n_4 < array::get_length(this.add(AS_C_MODULE_TEMPLATE_INSTANCES))) {
                {
                    if (!(*(array::Array::<Ptr>::at(
                        this.add(AS_C_MODULE_TEMPLATE_INSTANCES),
                        n_4,
                    ))
                    .cast::<Ptr>())
                    .is_null()
                        && (super::as_atomic::get(
                            (*(array::Array::<Ptr>::at(
                                this.add(AS_C_MODULE_TEMPLATE_INSTANCES),
                                n_4,
                            ))
                            .cast::<Ptr>())
                            .add(AS_C_TYPE_INFO_EXTERNAL_REF_COUNT),
                        ) != 0u32))
                    {
                        if (!shutting_down) {
                            return true;
                        } else {
                            let mut msg_5_storage =
                                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                            let msg_5 = msg_5_storage.create(|dst| {
                                super::as_string::init(dst);
                            });
                            super::as_string::format_name(
                                msg_5,
                                c_text(c"There is an external reference to an object in module '%s', preventing it from being deleted"),
                                super::as_string::address(this.add(AS_C_MODULE_NAME)),
                            );
                            super::dispatch::c_script_engine_write_message(
                                *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
                                c_text(c""),
                                0i32,
                                0i32,
                                AS_MSGTYPE_WARNING,
                                super::as_string::address(msg_5),
                            );
                            super::as_string::format_name(
                                msg_5,
                                c_text(c"The builtin type in previous message is named '%s'"),
                                super::dispatch::c_type_info_get_name(
                                    *(array::Array::<Ptr>::at(
                                        this.add(AS_C_MODULE_TEMPLATE_INSTANCES),
                                        n_4,
                                    ))
                                    .cast::<Ptr>(),
                                ),
                            );
                            super::dispatch::c_script_engine_write_message(
                                *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
                                c_text(c""),
                                0i32,
                                0i32,
                                AS_MSGTYPE_INFORMATION,
                                super::as_string::address(msg_5),
                            );
                        }
                    }
                }
                n_4 = n_4.wrapping_add(1u32);
            }
        }
        false
    }
}

// asCModule::InternalReset

// internal
#[unsafe(export_name = "_ZN9asCModule13InternalResetEv")]
pub(crate) unsafe extern "C" fn as_c_module_internal_reset(this: Ptr) {
    unsafe {
        self::as_c_module_call_exit(this);
        let mut n: u32 = 0u32;
        // Remove all global functions
        super::symbols::clear(this.add(AS_C_MODULE_GLOBAL_FUNCTIONS));
        // Destroy the internals of the global properties here, but do not yet remove them from the
        // engine, because functions need the engine's varAddressMap to get to the property. If the
        // property is removed already, it may leak as the refCount doesn't reach 0.
        let mut glob_it_storage = std::pin::pin!(Storage::<16>::new(None));
        let glob_it = glob_it_storage.create(|dst| {
            super::symbols::list(dst, this.add(AS_C_MODULE_SCRIPT_GLOBALS));
        });
        while super::symbols::valid(glob_it) {
            super::as_globalproperty::as_c_global_property_destroy_internal(
                super::symbols::current(glob_it),
            );
            super::symbols::next(glob_it, 0i32);
        }
        super::dispatch::c_module_unbind_all_imported_functions(this);
        // Free bind information
        {
            n = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_MODULE_BIND_INFORMATIONS))) {
                {
                    if (!(*(array::Array::<Ptr>::at(this.add(AS_C_MODULE_BIND_INFORMATIONS), n))
                        .cast::<Ptr>())
                    .is_null())
                    {
                        super::as_scriptfunction::as_c_script_function_release_internal(
                            *((*(array::Array::<Ptr>::at(
                                this.add(AS_C_MODULE_BIND_INFORMATIONS),
                                n,
                            ))
                            .cast::<Ptr>())
                            .add(S_BIND_INFO_IMPORTED_FUNCTION_SIGNATURE))
                            .cast::<Ptr>(),
                        );
                        {
                            let mut tmp: Ptr = *(array::Array::<Ptr>::at(
                                this.add(AS_C_MODULE_BIND_INFORMATIONS),
                                n,
                            ))
                            .cast::<Ptr>();
                            super::records::drop_name::<8>(
                                *(array::Array::<Ptr>::at(
                                    this.add(AS_C_MODULE_BIND_INFORMATIONS),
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
        array::Array::<Ptr>::set_length(this.add(AS_C_MODULE_BIND_INFORMATIONS), (0i32 as u32));
        // Free declared types, including classes, typedefs, and enums
        {
            n = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_MODULE_TEMPLATE_INSTANCES))) {
                'body_3: {
                    let mut type_value: Ptr =
                        *(array::Array::<Ptr>::at(this.add(AS_C_MODULE_TEMPLATE_INSTANCES), n))
                            .cast::<Ptr>();
                    if (super::as_scriptengine::as_c_script_engine_find_new_owner_for_shared_type(
                        *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
                        type_value,
                        this,
                    ) != this)
                    {
                        // The type is owned by another module, just release our reference
                        super::dispatch::c_type_info_release_internal(type_value);
                        break 'body_3;
                    }
                    // Orphan the template instance
                    *type_value.add(AS_C_TYPE_INFO_MODULE).cast::<Ptr>() = null_mut::<u8>();
                    // No other module is holding the template type
                    super::as_scriptengine::as_c_script_engine_remove_template_instance_type(
                        *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
                        type_value,
                    );
                    super::dispatch::c_type_info_release_internal(type_value);
                }
                n = n.wrapping_add(1u32);
            }
        }
        array::Array::<Ptr>::set_length(this.add(AS_C_MODULE_TEMPLATE_INSTANCES), (0i32 as u32));
        {
            n = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_MODULE_CLASS_TYPES))) {
                'body_4: {
                    let mut type_value_2: Ptr =
                        *(array::Array::<Ptr>::at(this.add(AS_C_MODULE_CLASS_TYPES), n))
                            .cast::<Ptr>();
                    if super::as_typeinfo::as_c_type_info_is_shared(type_value_2) {
                        // The type is shared, so transfer ownership to another module that also uses it
                        if (super::as_scriptengine::as_c_script_engine_find_new_owner_for_shared_type(
                            *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
                            type_value_2,
                            this,
                        ) != this)
                        {
                            // The type is owned by another module, just release our reference
                            super::dispatch::c_type_info_release_internal(type_value_2);
                            break 'body_4;
                        }
                    }
                    // The type should be destroyed now
                    super::dispatch::c_object_type_destroy_internal(type_value_2);
                    // Remove the type from the engine
                    if super::as_typeinfo::as_c_type_info_is_shared(type_value_2) {
                        array::Array::<Ptr>::remove_value(
                            (*this.add(AS_C_MODULE_ENGINE).cast::<Ptr>())
                                .add(AS_C_SCRIPT_ENGINE_SHARED_SCRIPT_TYPES),
                            (&raw mut type_value_2).cast::<u8>(),
                        );
                        super::dispatch::c_type_info_release_internal(type_value_2);
                    }
                    // Release it from the module
                    *type_value_2.add(AS_C_TYPE_INFO_MODULE).cast::<Ptr>() = null_mut::<u8>();
                    super::dispatch::c_type_info_release_internal(type_value_2);
                }
                n = n.wrapping_add(1u32);
            }
        }
        array::Array::<Ptr>::set_length(this.add(AS_C_MODULE_CLASS_TYPES), (0i32 as u32));
        {
            n = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_MODULE_ENUM_TYPES))) {
                'body_5: {
                    let mut type_value_3: Ptr =
                        *(array::Array::<Ptr>::at(this.add(AS_C_MODULE_ENUM_TYPES), n))
                            .cast::<Ptr>();
                    if super::as_typeinfo::as_c_type_info_is_shared(type_value_3) {
                        // The type is shared, so transfer ownership to another module that also uses it
                        if (super::as_scriptengine::as_c_script_engine_find_new_owner_for_shared_type(
                            *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
                            type_value_3,
                            this,
                        ) != this)
                        {
                            // The type is owned by another module, just release our reference
                            super::dispatch::c_type_info_release_internal(type_value_3);
                            break 'body_5;
                        }
                    }
                    // Remove the type from the engine
                    if super::as_typeinfo::as_c_type_info_is_shared(type_value_3) {
                        array::Array::<Ptr>::remove_value(
                            (*this.add(AS_C_MODULE_ENGINE).cast::<Ptr>())
                                .add(AS_C_SCRIPT_ENGINE_SHARED_SCRIPT_TYPES),
                            (&raw mut type_value_3).cast::<u8>(),
                        );
                        super::dispatch::c_type_info_release_internal(type_value_3);
                    }
                    // Release it from the module
                    *type_value_3.add(AS_C_TYPE_INFO_MODULE).cast::<Ptr>() = null_mut::<u8>();
                    super::dispatch::c_type_info_release_internal(type_value_3);
                }
                n = n.wrapping_add(1u32);
            }
        }
        array::Array::<Ptr>::set_length(this.add(AS_C_MODULE_ENUM_TYPES), (0i32 as u32));
        {
            n = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_MODULE_TYPE_DEFS))) {
                {
                    let mut type_value_4: Ptr =
                        *(array::Array::<Ptr>::at(this.add(AS_C_MODULE_TYPE_DEFS), n))
                            .cast::<Ptr>();
                    // The type should be destroyed now
                    super::dispatch::c_typedef_type_destroy_internal(type_value_4);
                    // Release it from the module
                    *type_value_4.add(AS_C_TYPE_INFO_MODULE).cast::<Ptr>() = null_mut::<u8>();
                    super::dispatch::c_type_info_release_internal(type_value_4);
                }
                n = n.wrapping_add(1u32);
            }
        }
        array::Array::<Ptr>::set_length(this.add(AS_C_MODULE_TYPE_DEFS), (0i32 as u32));
        // Free funcdefs
        {
            n = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_MODULE_FUNC_DEFS))) {
                'body_7: {
                    let mut func: Ptr =
                        *(array::Array::<Ptr>::at(this.add(AS_C_MODULE_FUNC_DEFS), n))
                            .cast::<Ptr>();

                    if (!(*func.add(AS_C_FUNCDEF_TYPE_FUNCDEF).cast::<Ptr>()).is_null()
                        && super::dispatch::c_script_function_is_shared(
                            *func.add(AS_C_FUNCDEF_TYPE_FUNCDEF).cast::<Ptr>(),
                        ))
                    {
                        // The funcdef is shared, so transfer ownership to another module that also uses it
                        if (super::as_scriptengine::as_c_script_engine_find_new_owner_for_shared_type(
                            *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
                            func,
                            this,
                        ) != this)
                        {
                            // The funcdef is owned by another module, just release our reference
                            super::dispatch::c_type_info_release_internal(func);
                            break 'body_7;
                        }
                    }
                    super::dispatch::c_funcdef_type_destroy_internal(func);
                    super::as_scriptengine::as_c_script_engine_remove_funcdef(
                        *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
                        func,
                    );
                    *func.add(AS_C_TYPE_INFO_MODULE).cast::<Ptr>() = null_mut::<u8>();
                    super::dispatch::c_type_info_release_internal(func);
                }
                n = n.wrapping_add(1u32);
            }
        }
        array::Array::<Ptr>::set_length(this.add(AS_C_MODULE_FUNC_DEFS), (0i32 as u32));
        // Then release the functions
        {
            n = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_MODULE_SCRIPT_FUNCTIONS))) {
                'body_8: {
                    let mut func_2: Ptr =
                        *(array::Array::<Ptr>::at(this.add(AS_C_MODULE_SCRIPT_FUNCTIONS), n))
                            .cast::<Ptr>();
                    if super::dispatch::c_script_function_is_shared(func_2) {
                        // The func is shared, so transfer ownership to another module that also uses it
                        if (super::as_scriptengine::as_c_script_engine_find_new_owner_for_shared_func(
                            *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
                            func_2,
                            this,
                        ) != this)
                        {
                            // The func is owned by another module, just release our reference
                            super::as_scriptfunction::as_c_script_function_release_internal(func_2);
                            break 'body_8;
                        }
                    }
                    super::as_scriptfunction::as_c_script_function_destroy_internal(func_2);
                    *func_2.add(AS_C_SCRIPT_FUNCTION_MODULE).cast::<Ptr>() = null_mut::<u8>();
                    super::as_scriptfunction::as_c_script_function_release_internal(func_2);
                }
                n = n.wrapping_add(1u32);
            }
        }
        array::Array::<Ptr>::set_length(this.add(AS_C_MODULE_SCRIPT_FUNCTIONS), (0i32 as u32));
        // Now remove and release the global properties as there are no more references to them
        {
            let mut tmp_2 = std::pin::pin!(Storage::<16>::new(None));
            super::symbols::assign(
                glob_it,
                tmp_2.create(|dst| {
                    super::symbols::list(dst, this.add(AS_C_MODULE_SCRIPT_GLOBALS));
                }),
            );
        }
        while super::symbols::valid(glob_it) {
            super::as_scriptengine::as_c_script_engine_remove_global_property(
                *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
                super::symbols::current(glob_it),
            );

            super::as_globalproperty::as_c_global_property_release(super::symbols::current(
                glob_it,
            ));
            super::symbols::next(glob_it, 0i32);
        }
        super::symbols::clear(this.add(AS_C_MODULE_SCRIPT_GLOBALS));
    }
}

// asCModule::GetFunctionByName

// interface
#[unsafe(export_name = "_ZNK9asCModule17GetFunctionByNameEPKc")]
unsafe extern "C" fn as_c_module_get_function_by_name(this: Ptr, mut in_name: Ptr) -> Ptr {
    unsafe {
        let mut ns: Ptr = *this.add(AS_C_MODULE_DEFAULT_NAMESPACE).cast::<Ptr>();
        while (!ns.is_null()) {
            let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
            let mut idxs: Ptr = super::symbols::indexes(
                this.add(AS_C_MODULE_GLOBAL_FUNCTIONS),
                ns,
                tmp.create(|dst| {
                    super::as_string::from_c(dst, in_name);
                }),
            );
            if (array::get_length(idxs) != (1i32 as u32)) {
                return null_mut::<u8>();
            }
            let mut func: Ptr = super::symbols::get(
                this.add(AS_C_MODULE_GLOBAL_FUNCTIONS),
                *(array::Array::<u32>::at(idxs, (0i32 as u32))).cast::<u32>(),
            );
            if (!func.is_null()) {
                return func;
            }
            // Recursively search parent namespaces
            ns = super::as_scriptengine::as_c_script_engine_get_parent_name_space(
                *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
                ns,
            );
        }
        null_mut::<u8>()
    }
}

// asCModule::GetImportedFunctionCount

// interface
#[unsafe(export_name = "_ZNK9asCModule24GetImportedFunctionCountEv")]
unsafe extern "C" fn as_c_module_get_imported_function_count(this: Ptr) -> u32 {
    unsafe { array::get_length(this.add(AS_C_MODULE_BIND_INFORMATIONS)) }
}

// asCModule::GetImportedFunctionIndexByDecl

// interface
#[unsafe(export_name = "_ZNK9asCModule30GetImportedFunctionIndexByDeclEPKc")]
unsafe extern "C" fn as_c_module_get_imported_function_index_by_decl(
    this: Ptr,
    mut decl: Ptr,
) -> i32 {
    unsafe {
        let mut bld_storage = std::pin::pin!(Storage::<496>::new(Some(
            super::as_builder::dispose_as_c_builder
        )));
        let bld = bld_storage.create(|dst| {
            super::as_builder::construct_as_c_builder(
                dst,
                *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
                this,
            );
        });
        // Don't write parser errors to the message callback
        *bld.add(AS_C_BUILDER_SILENT).cast::<bool>() = true;
        let mut func_storage =
            std::pin::pin!(Storage::<344>::new(Some(super::dynamic::release_function)));
        let func = func_storage.create(|dst| {
            ffi::init_as_c_script_function(
                dst,
                *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
                this,
                AS_FUNC_DUMMY,
            );
        });
        super::as_builder::as_c_builder_parse_function_declaration(
            bld,
            null_mut::<u8>(),
            decl,
            func,
            false,
            null_mut::<u8>(),
            null_mut::<u8>(),
            *this.add(AS_C_MODULE_DEFAULT_NAMESPACE).cast::<Ptr>(),
            NULL,
            NULL,
        );
        // TODO: optimize: Improve linear search
        // Search script functions for matching interface
        let mut id: i32 = 1i32.wrapping_neg();
        {
            let mut n: u32 = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_MODULE_BIND_INFORMATIONS))) {
                {
                    if ((super::as_string::eq(
                        func.add(AS_C_SCRIPT_FUNCTION_NAME),
                        (*((*(array::Array::<Ptr>::at(
                            this.add(AS_C_MODULE_BIND_INFORMATIONS),
                            n,
                        ))
                        .cast::<Ptr>())
                        .add(S_BIND_INFO_IMPORTED_FUNCTION_SIGNATURE))
                        .cast::<Ptr>())
                        .add(AS_C_SCRIPT_FUNCTION_NAME),
                    ) && super::as_datatype::as_c_data_type_equal(
                        func.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE),
                        (*((*(array::Array::<Ptr>::at(
                            this.add(AS_C_MODULE_BIND_INFORMATIONS),
                            n,
                        ))
                        .cast::<Ptr>())
                        .add(S_BIND_INFO_IMPORTED_FUNCTION_SIGNATURE))
                        .cast::<Ptr>())
                        .add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE),
                    )) && (array::get_length(func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES))
                        == array::get_length(
                            (*((*(array::Array::<Ptr>::at(
                                this.add(AS_C_MODULE_BIND_INFORMATIONS),
                                n,
                            ))
                            .cast::<Ptr>())
                            .add(S_BIND_INFO_IMPORTED_FUNCTION_SIGNATURE))
                            .cast::<Ptr>())
                            .add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                        )))
                    {
                        let mut match_value: bool = true;
                        {
                            let mut p: u32 = (0i32 as u32);
                            'cycle_2: while (p < array::get_length(
                                func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                            )) {
                                {
                                    if (super::as_datatype::as_c_data_type_different(
                                        array::Array::<array::DataType>::at(
                                            func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                                            p,
                                        ),
                                        array::Array::<array::DataType>::at(
                                            (*((*(array::Array::<Ptr>::at(
                                                this.add(AS_C_MODULE_BIND_INFORMATIONS),
                                                n,
                                            ))
                                            .cast::<Ptr>())
                                            .add(S_BIND_INFO_IMPORTED_FUNCTION_SIGNATURE))
                                            .cast::<Ptr>())
                                            .add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                                            p,
                                        ),
                                    )) {
                                        match_value = false;
                                        break 'cycle_2;
                                    }
                                }
                                p = p.wrapping_add(1u32);
                            }
                        }
                        if match_value {
                            if (id == 1i32.wrapping_neg()) {
                                id = (n as i32);
                            } else {
                                return AS_MULTIPLE_FUNCTIONS;
                            }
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

// asCModule::GetFunctionCount

// interface
#[unsafe(export_name = "_ZNK9asCModule16GetFunctionCountEv")]
unsafe extern "C" fn as_c_module_get_function_count(this: Ptr) -> u32 {
    unsafe { super::symbols::size(this.add(AS_C_MODULE_GLOBAL_FUNCTIONS)) }
}

// asCModule::GetFunctionByDecl

// interface
#[unsafe(export_name = "_ZNK9asCModule17GetFunctionByDeclEPKc")]
unsafe extern "C" fn as_c_module_get_function_by_decl(this: Ptr, mut decl: Ptr) -> Ptr {
    unsafe {
        let mut bld_storage = std::pin::pin!(Storage::<496>::new(Some(
            super::as_builder::dispose_as_c_builder
        )));
        let bld = bld_storage.create(|dst| {
            super::as_builder::construct_as_c_builder(
                dst,
                *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
                this,
            );
        });
        // Don't write parser errors to the message callback
        *bld.add(AS_C_BUILDER_SILENT).cast::<bool>() = true;
        let mut func_storage =
            std::pin::pin!(Storage::<344>::new(Some(super::dynamic::release_function)));
        let func = func_storage.create(|dst| {
            ffi::init_as_c_script_function(
                dst,
                *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
                this,
                AS_FUNC_DUMMY,
            );
        });
        let mut r: i32 = super::as_builder::as_c_builder_parse_function_declaration(
            bld,
            null_mut::<u8>(),
            decl,
            func,
            false,
            null_mut::<u8>(),
            null_mut::<u8>(),
            *this.add(AS_C_MODULE_DEFAULT_NAMESPACE).cast::<Ptr>(),
            NULL,
            NULL,
        );
        if (r < 0i32) {
            // Invalid declaration
            // TODO: Write error to message stream
            return null_mut::<u8>();
        }
        // Use the defaultNamespace implicitly unless an explicit namespace has been provided
        let mut ns: Ptr = (if (*func.add(AS_C_SCRIPT_FUNCTION_NAME_SPACE).cast::<Ptr>()
            == *(array::Array::<Ptr>::at(
                (*this.add(AS_C_MODULE_ENGINE).cast::<Ptr>()).add(AS_C_SCRIPT_ENGINE_NAME_SPACES),
                (0i32 as u32),
            ))
            .cast::<Ptr>())
        {
            *this.add(AS_C_MODULE_DEFAULT_NAMESPACE).cast::<Ptr>()
        } else {
            *func.add(AS_C_SCRIPT_FUNCTION_NAME_SPACE).cast::<Ptr>()
        });
        // Search script functions for matching interface
        while (!ns.is_null()) {
            let mut f: Ptr = null_mut::<u8>();
            let mut idxs: Ptr = super::symbols::indexes(
                this.add(AS_C_MODULE_GLOBAL_FUNCTIONS),
                ns,
                func.add(AS_C_SCRIPT_FUNCTION_NAME),
            );
            {
                let mut n: u32 = (0i32 as u32);
                while (n < array::get_length(idxs)) {
                    {
                        let mut func_ptr: Ptr = super::symbols::get(
                            this.add(AS_C_MODULE_GLOBAL_FUNCTIONS),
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
            } else {
                // Search for matching functions in the parent namespace
                ns = super::as_scriptengine::as_c_script_engine_get_parent_name_space(
                    *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
                    ns,
                );
            }
        }
        null_mut::<u8>()
    }
}

// asCModule::GetGlobalVarCount

// interface
#[unsafe(export_name = "_ZNK9asCModule17GetGlobalVarCountEv")]
unsafe extern "C" fn as_c_module_get_global_var_count(this: Ptr) -> u32 {
    unsafe { super::symbols::size(this.add(AS_C_MODULE_SCRIPT_GLOBALS)) }
}

// asCModule::GetGlobalVarIndexByName

// interface
#[unsafe(export_name = "_ZNK9asCModule23GetGlobalVarIndexByNameEPKc")]
unsafe extern "C" fn as_c_module_get_global_var_index_by_name(this: Ptr, mut in_name: Ptr) -> i32 {
    unsafe {
        let mut ns: Ptr = *this.add(AS_C_MODULE_DEFAULT_NAMESPACE).cast::<Ptr>();
        // Find the global var id
        while (!ns.is_null()) {
            let mut id: i32 = {
                let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                super::symbols::first_index(
                    this.add(AS_C_MODULE_SCRIPT_GLOBALS),
                    ns,
                    tmp.create(|dst| {
                        super::as_string::from_c(dst, in_name);
                    }),
                )
            };
            if (id >= 0i32) {
                return id;
            }
            // Recursively search parent namespaces
            ns = super::as_scriptengine::as_c_script_engine_get_parent_name_space(
                *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
                ns,
            );
        }
        AS_NO_GLOBAL_VAR
    }
}

// asCModule::RemoveGlobalVar

// interface
#[unsafe(export_name = "_ZN9asCModule15RemoveGlobalVarEj")]
unsafe extern "C" fn as_c_module_remove_global_var(this: Ptr, mut index: u32) -> i32 {
    unsafe {
        let mut prop: Ptr = super::symbols::get(this.add(AS_C_MODULE_SCRIPT_GLOBALS), index);
        if prop.is_null() {
            return AS_INVALID_ARG;
        }
        // If the global variables have already been initialized
        // then uninitialize the variable before it is removed
        if (*this
            .add(AS_C_MODULE_IS_GLOBAL_VAR_INITIALIZED)
            .cast::<bool>())
        {
            self::as_c_module_uninitialize_global_prop(this, prop);
        }
        // Destroy the internal of the global variable (removes the initialization function)
        super::as_globalproperty::as_c_global_property_destroy_internal(prop);
        // Check if the module is the only one referring to the property, if so remove it from the engine too
        // If the property is not removed now, it will be removed later when the module is discarded
        if (super::as_atomic::get(prop.add(AS_C_GLOBAL_PROPERTY_REF_COUNT)) == (2i32 as u32)) {
            super::as_scriptengine::as_c_script_engine_remove_global_property(
                *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
                prop,
            );
        }
        // Remove the global variable from the module
        super::symbols::erase::<56, 0>(this.add(AS_C_MODULE_SCRIPT_GLOBALS), index);
        super::as_globalproperty::as_c_global_property_release(prop);
        0i32
    }
}

// asCModule::GetGlobalVarIndexByDecl

// interface
#[unsafe(export_name = "_ZNK9asCModule23GetGlobalVarIndexByDeclEPKc")]
unsafe extern "C" fn as_c_module_get_global_var_index_by_decl(this: Ptr, mut decl: Ptr) -> i32 {
    unsafe {
        let mut bld_storage = std::pin::pin!(Storage::<496>::new(Some(
            super::as_builder::dispose_as_c_builder
        )));
        let bld = bld_storage.create(|dst| {
            super::as_builder::construct_as_c_builder(
                dst,
                *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
                this,
            );
        });
        // Don't write parser errors to the message callback
        *bld.add(AS_C_BUILDER_SILENT).cast::<bool>() = true;
        let mut decl_name_storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
        let decl_name = decl_name_storage.create(|dst| {
            super::as_string::init(dst);
        });
        let mut name_space: Ptr = null_mut::<u8>();
        let mut dt_storage = std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
        let dt = dt_storage.create(|dst| {
            super::as_datatype::init(dst);
        });
        let mut r: i32 = super::as_builder::as_c_builder_parse_variable_declaration(
            bld,
            decl,
            *this.add(AS_C_MODULE_DEFAULT_NAMESPACE).cast::<Ptr>(),
            decl_name,
            (&raw mut name_space).cast::<u8>(),
            dt,
        );
        if (r < 0i32) {
            return r;
        }
        // Search global variables for a match
        while (!name_space.is_null()) {
            let mut id: i32 = {
                super::symbols::filtered_index(
                    this.add(AS_C_MODULE_SCRIPT_GLOBALS),
                    name_space,
                    decl_name,
                    dt,
                )
            };
            if (id != 1i32.wrapping_neg()) {
                return id;
            }
            // Recursively search parent namespace
            name_space = super::as_scriptengine::as_c_script_engine_get_parent_name_space(
                *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
                name_space,
            );
        }
        AS_NO_GLOBAL_VAR
    }
}

// asCModule::GetAddressOfGlobalVar

// interface
#[unsafe(export_name = "_ZN9asCModule21GetAddressOfGlobalVarEj")]
unsafe extern "C" fn as_c_module_get_address_of_global_var(this: Ptr, mut index: u32) -> Ptr {
    unsafe {
        let mut prop: Ptr = super::symbols::get(this.add(AS_C_MODULE_SCRIPT_GLOBALS), index);
        if prop.is_null() {
            return null_mut::<u8>();
        }
        // For object variables it's necessary to dereference the pointer to get the address of the value
        if (super::as_datatype::as_c_data_type_is_object(prop.add(AS_C_GLOBAL_PROPERTY_TYPE))
            && !(super::as_datatype::object_handle(prop.add(AS_C_GLOBAL_PROPERTY_TYPE))))
        {
            return *super::as_globalproperty::as_c_global_property_get_address_of_value(prop)
                .cast::<Ptr>();
        }
        super::as_globalproperty::as_c_global_property_get_address_of_value(prop)
    }
}

// asCModule::GetGlobalVarDeclaration

// interface
#[unsafe(export_name = "_ZNK9asCModule23GetGlobalVarDeclarationEjb")]
unsafe extern "C" fn as_c_module_get_global_var_declaration(
    this: Ptr,
    mut index: u32,
    mut include_namespace: bool,
) -> Ptr {
    unsafe {
        let mut prop: Ptr = super::symbols::get(this.add(AS_C_MODULE_SCRIPT_GLOBALS), index);
        if prop.is_null() {
            return null_mut::<u8>();
        }
        let mut temp_string: Ptr = super::as_thread::get_local().add(AS_C_THREAD_LOCAL_DATA_STRING);
        {
            let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
            super::as_string::assign_move(
                temp_string,
                tmp.create(|dst| {
                    super::as_datatype::format_local(
                        dst,
                        prop.add(AS_C_GLOBAL_PROPERTY_TYPE),
                        *this.add(AS_C_MODULE_DEFAULT_NAMESPACE).cast::<Ptr>(),
                    );
                }),
            );
        }
        super::as_string::append_c(temp_string, c_text(c" "));
        if (include_namespace
            && super::as_string::ne_c(
                (*prop.add(AS_C_GLOBAL_PROPERTY_NAME_SPACE).cast::<Ptr>())
                    .add(AS_S_NAME_SPACE_NAME),
                c_text(c""),
            ))
        {
            {
                let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                super::as_string::append_string(
                    temp_string,
                    tmp_2.create(|dst| {
                        super::as_string::join_right(
                            dst,
                            (*prop.add(AS_C_GLOBAL_PROPERTY_NAME_SPACE).cast::<Ptr>())
                                .add(AS_S_NAME_SPACE_NAME),
                            c_text(c"::"),
                        );
                    }),
                );
            }
        }
        super::as_string::append_string(temp_string, prop.add(AS_C_GLOBAL_PROPERTY_NAME));
        super::as_string::address(temp_string)
    }
}

// asCModule::GetGlobalVar

// interface
#[unsafe(export_name = "_ZNK9asCModule12GetGlobalVarEjPPKcS2_PiPb")]
unsafe extern "C" fn as_c_module_get_global_var(
    this: Ptr,
    mut index: u32,
    mut out_name: Ptr,
    mut out_name_space: Ptr,
    mut out_type_id: Ptr,
    mut out_is_const: Ptr,
) -> i32 {
    unsafe {
        let mut prop: Ptr = super::symbols::get(this.add(AS_C_MODULE_SCRIPT_GLOBALS), index);
        if prop.is_null() {
            return 0i32;
        }
        if (!out_name.is_null()) {
            *out_name.cast::<Ptr>() =
                super::as_string::address_const(prop.add(AS_C_GLOBAL_PROPERTY_NAME));
        }
        if (!out_name_space.is_null()) {
            *out_name_space.cast::<Ptr>() = super::as_string::address(
                (*prop.add(AS_C_GLOBAL_PROPERTY_NAME_SPACE).cast::<Ptr>())
                    .add(AS_S_NAME_SPACE_NAME),
            );
        }
        if (!out_type_id.is_null()) {
            *out_type_id.cast::<i32>() =
                super::as_scriptengine::as_c_script_engine_get_type_id_from_data_type(
                    *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
                    prop.add(AS_C_GLOBAL_PROPERTY_TYPE),
                );
        }
        if (!out_is_const.is_null()) {
            *out_is_const.cast::<bool>() = super::as_datatype::as_c_data_type_is_read_only(
                prop.add(AS_C_GLOBAL_PROPERTY_TYPE),
            );
        }
        AS_SUCCESS
    }
}

// asCModule::GetObjectTypeCount

// interface
#[unsafe(export_name = "_ZNK9asCModule18GetObjectTypeCountEv")]
unsafe extern "C" fn as_c_module_get_object_type_count(this: Ptr) -> u32 {
    unsafe { array::get_length(this.add(AS_C_MODULE_CLASS_TYPES)) }
}

// asCModule::GetObjectTypeByIndex

// interface
#[unsafe(export_name = "_ZNK9asCModule20GetObjectTypeByIndexEj")]
unsafe extern "C" fn as_c_module_get_object_type_by_index(this: Ptr, mut index: u32) -> Ptr {
    unsafe {
        if (index >= array::get_length(this.add(AS_C_MODULE_CLASS_TYPES))) {
            return null_mut::<u8>();
        }
        *(array::Array::<Ptr>::at(this.add(AS_C_MODULE_CLASS_TYPES), index)).cast::<Ptr>()
    }
}

// asCModule::GetTypeInfoByName

// interface
#[unsafe(export_name = "_ZNK9asCModule17GetTypeInfoByNameEPKc")]
unsafe extern "C" fn as_c_module_get_type_info_by_name(this: Ptr, mut in_name: Ptr) -> Ptr {
    unsafe {
        let mut ns: Ptr = *this.add(AS_C_MODULE_DEFAULT_NAMESPACE).cast::<Ptr>();
        while (!ns.is_null()) {
            {
                let mut n: u32 = (0i32 as u32);
                while (n < array::get_length(this.add(AS_C_MODULE_CLASS_TYPES))) {
                    {
                        if ((!(*(array::Array::<Ptr>::at(this.add(AS_C_MODULE_CLASS_TYPES), n))
                            .cast::<Ptr>())
                        .is_null()
                            && super::as_string::eq_c(
                                (*(array::Array::<Ptr>::at(this.add(AS_C_MODULE_CLASS_TYPES), n))
                                    .cast::<Ptr>())
                                .add(AS_C_TYPE_INFO_NAME),
                                in_name,
                            ))
                            && (*((*(array::Array::<Ptr>::at(
                                this.add(AS_C_MODULE_CLASS_TYPES),
                                n,
                            ))
                            .cast::<Ptr>())
                            .add(AS_C_TYPE_INFO_NAME_SPACE))
                            .cast::<Ptr>()
                                == ns))
                        {
                            return *(array::Array::<Ptr>::at(
                                this.add(AS_C_MODULE_CLASS_TYPES),
                                n,
                            ))
                            .cast::<Ptr>();
                        }
                    }
                    n = n.wrapping_add(1u32);
                }
            }
            {
                let mut n_2: u32 = (0i32 as u32);
                while (n_2 < array::get_length(this.add(AS_C_MODULE_ENUM_TYPES))) {
                    {
                        if ((!(*(array::Array::<Ptr>::at(this.add(AS_C_MODULE_ENUM_TYPES), n_2))
                            .cast::<Ptr>())
                        .is_null()
                            && super::as_string::eq_c(
                                (*(array::Array::<Ptr>::at(this.add(AS_C_MODULE_ENUM_TYPES), n_2))
                                    .cast::<Ptr>())
                                .add(AS_C_TYPE_INFO_NAME),
                                in_name,
                            ))
                            && (*((*(array::Array::<Ptr>::at(
                                this.add(AS_C_MODULE_ENUM_TYPES),
                                n_2,
                            ))
                            .cast::<Ptr>())
                            .add(AS_C_TYPE_INFO_NAME_SPACE))
                            .cast::<Ptr>()
                                == ns))
                        {
                            return *(array::Array::<Ptr>::at(
                                this.add(AS_C_MODULE_ENUM_TYPES),
                                n_2,
                            ))
                            .cast::<Ptr>();
                        }
                    }
                    n_2 = n_2.wrapping_add(1u32);
                }
            }
            {
                let mut n_3: u32 = (0i32 as u32);
                while (n_3 < array::get_length(this.add(AS_C_MODULE_TYPE_DEFS))) {
                    {
                        if ((!(*(array::Array::<Ptr>::at(this.add(AS_C_MODULE_TYPE_DEFS), n_3))
                            .cast::<Ptr>())
                        .is_null()
                            && super::as_string::eq_c(
                                (*(array::Array::<Ptr>::at(this.add(AS_C_MODULE_TYPE_DEFS), n_3))
                                    .cast::<Ptr>())
                                .add(AS_C_TYPE_INFO_NAME),
                                in_name,
                            ))
                            && (*((*(array::Array::<Ptr>::at(
                                this.add(AS_C_MODULE_TYPE_DEFS),
                                n_3,
                            ))
                            .cast::<Ptr>())
                            .add(AS_C_TYPE_INFO_NAME_SPACE))
                            .cast::<Ptr>()
                                == ns))
                        {
                            return *(array::Array::<Ptr>::at(
                                this.add(AS_C_MODULE_TYPE_DEFS),
                                n_3,
                            ))
                            .cast::<Ptr>();
                        }
                    }
                    n_3 = n_3.wrapping_add(1u32);
                }
            }
            // Recursively search parent namespace
            ns = super::as_scriptengine::as_c_script_engine_get_parent_name_space(
                *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
                ns,
            );
        }
        null_mut::<u8>()
    }
}

// asCModule::GetTypeIdByDecl

// interface
#[unsafe(export_name = "_ZNK9asCModule15GetTypeIdByDeclEPKc")]
unsafe extern "C" fn as_c_module_get_type_id_by_decl(this: Ptr, mut decl: Ptr) -> i32 {
    unsafe {
        let mut dt_storage = std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
        let dt = dt_storage.create(|dst| {
            super::as_datatype::init(dst);
        });
        // This const cast is safe since we know the engine won't be modified
        let mut bld_storage = std::pin::pin!(Storage::<496>::new(Some(
            super::as_builder::dispose_as_c_builder
        )));
        let bld = bld_storage.create(|dst| {
            super::as_builder::construct_as_c_builder(
                dst,
                *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
                this,
            );
        });
        // Don't write parser errors to the message callback
        *bld.add(AS_C_BUILDER_SILENT).cast::<bool>() = true;
        let mut r: i32 = super::as_builder::as_c_builder_parse_data_type(
            bld,
            decl,
            dt,
            *this.add(AS_C_MODULE_DEFAULT_NAMESPACE).cast::<Ptr>(),
            false,
        );
        if (r < 0i32) {
            return AS_INVALID_TYPE;
        }
        super::as_scriptengine::as_c_script_engine_get_type_id_from_data_type(
            *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
            dt,
        )
    }
}

// asCModule::GetTypeInfoByDecl

// interface
#[unsafe(export_name = "_ZNK9asCModule17GetTypeInfoByDeclEPKc")]
unsafe extern "C" fn as_c_module_get_type_info_by_decl(this: Ptr, mut decl: Ptr) -> Ptr {
    unsafe {
        let mut dt_storage = std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
        let dt = dt_storage.create(|dst| {
            super::as_datatype::init(dst);
        });
        // This const cast is safe since we know the engine won't be modified
        let mut bld_storage = std::pin::pin!(Storage::<496>::new(Some(
            super::as_builder::dispose_as_c_builder
        )));
        let bld = bld_storage.create(|dst| {
            super::as_builder::construct_as_c_builder(
                dst,
                *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
                this,
            );
        });
        // Don't write parser errors to the message callback
        *bld.add(AS_C_BUILDER_SILENT).cast::<bool>() = true;
        let mut r: i32 = super::as_builder::as_c_builder_parse_data_type(
            bld,
            decl,
            dt,
            *this.add(AS_C_MODULE_DEFAULT_NAMESPACE).cast::<Ptr>(),
            false,
        );
        if (r < 0i32) {
            return null_mut::<u8>();
        }
        super::as_datatype::info(dt)
    }
}

// asCModule::GetEnumCount

// interface
#[unsafe(export_name = "_ZNK9asCModule12GetEnumCountEv")]
unsafe extern "C" fn as_c_module_get_enum_count(this: Ptr) -> u32 {
    unsafe { array::get_length(this.add(AS_C_MODULE_ENUM_TYPES)) }
}

// asCModule::GetEnumByIndex

// interface
#[unsafe(export_name = "_ZNK9asCModule14GetEnumByIndexEj")]
unsafe extern "C" fn as_c_module_get_enum_by_index(this: Ptr, mut index: u32) -> Ptr {
    unsafe {
        if (index >= array::get_length(this.add(AS_C_MODULE_ENUM_TYPES))) {
            return null_mut::<u8>();
        }
        *(array::Array::<Ptr>::at(this.add(AS_C_MODULE_ENUM_TYPES), index)).cast::<Ptr>()
    }
}

// asCModule::GetTypedefCount

// interface
#[unsafe(export_name = "_ZNK9asCModule15GetTypedefCountEv")]
unsafe extern "C" fn as_c_module_get_typedef_count(this: Ptr) -> u32 {
    unsafe { array::get_length(this.add(AS_C_MODULE_TYPE_DEFS)) }
}

// asCModule::GetTypedefByIndex

// interface
#[unsafe(export_name = "_ZNK9asCModule17GetTypedefByIndexEj")]
unsafe extern "C" fn as_c_module_get_typedef_by_index(this: Ptr, mut index: u32) -> Ptr {
    unsafe {
        if (index >= array::get_length(this.add(AS_C_MODULE_TYPE_DEFS))) {
            return null_mut::<u8>();
        }
        *(array::Array::<Ptr>::at(this.add(AS_C_MODULE_TYPE_DEFS), index)).cast::<Ptr>()
    }
}

// asCModule::GetNextImportedFunctionId

// internal
#[unsafe(export_name = "_ZN9asCModule25GetNextImportedFunctionIdEv")]
pub(crate) unsafe extern "C" fn as_c_module_get_next_imported_function_id(this: Ptr) -> i32 {
    unsafe {
        // TODO: multithread: This will break if one thread if freeing a module, while another is being compiled
        if (array::get_length(
            (*this.add(AS_C_MODULE_ENGINE).cast::<Ptr>())
                .add(AS_C_SCRIPT_ENGINE_FREE_IMPORTED_FUNCTION_IDXS),
        ) != 0u32)
        {
            return (((1073741824i32 as u32)
                | (*(array::Array::<i32>::at(
                    (*this.add(AS_C_MODULE_ENGINE).cast::<Ptr>())
                        .add(AS_C_SCRIPT_ENGINE_FREE_IMPORTED_FUNCTION_IDXS),
                    (array::get_length(
                        (*this.add(AS_C_MODULE_ENGINE).cast::<Ptr>())
                            .add(AS_C_SCRIPT_ENGINE_FREE_IMPORTED_FUNCTION_IDXS),
                    ))
                    .wrapping_sub(1i32 as u32),
                ))
                .cast::<i32>() as u32)) as i32);
        }
        (((1073741824i32 as u32)
            | array::get_length(
                (*this.add(AS_C_MODULE_ENGINE).cast::<Ptr>())
                    .add(AS_C_SCRIPT_ENGINE_IMPORTED_FUNCTIONS),
            )) as i32)
    }
}

// asCModule::AddScriptFunction

// internal
#[unsafe(export_name = "_ZN9asCModule17AddScriptFunctionEiiiRK9asCStringRK11asCDataTypeRK8asCArrayIS3_ERKS6_IS0_ERKS6_I16asETypeModifiersERKS6_IPS0_EbP13asCObjectTypeb17asSFunctionTraitsP12asSNameSpace")]
pub(super) unsafe extern "C" fn as_c_module_add_script_function(
    this: Ptr,
    mut section_idx: i32,
    mut declared_at: i32,
    mut id: i32,
    mut func_name: Ptr,
    mut return_type: Ptr,
    mut params: Ptr,
    mut param_names: Ptr,
    mut in_out_flags: Ptr,
    mut default_args: Ptr,
    mut is_interface: bool,
    mut obj_type: Ptr,
    mut is_global_function: bool,
    mut func_traits: Ptr,
    mut ns: Ptr,
) -> i32 {
    unsafe {
        // Store the function information
        let mut func: Ptr = {
            let placement = as_memory::allocate(344u64);
            ffi::init_as_c_script_function(
                placement,
                *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
                this,
                (if is_interface {
                    AS_FUNC_INTERFACE
                } else {
                    AS_FUNC_SCRIPT
                }),
            );
            placement
        };
        if func.is_null() {
            // Free the default args
            {
                let mut n: u32 = (0i32 as u32);
                while (n < array::get_length(default_args)) {
                    {
                        if (!(*array::Array::<Ptr>::at(default_args, n).cast::<Ptr>()).is_null()) {
                            let mut tmp: Ptr =
                                *array::Array::<Ptr>::at(default_args, n).cast::<Ptr>();
                            super::as_string::destroy(
                                *array::Array::<Ptr>::at(default_args, n).cast::<Ptr>(),
                            );
                            as_memory::release(tmp);
                        }
                    }
                    n = n.wrapping_add(1u32);
                }
            }
            return AS_OUT_OF_MEMORY;
        }
        if ns.is_null() {
            ns = *(array::Array::<Ptr>::at(
                (*this.add(AS_C_MODULE_ENGINE).cast::<Ptr>()).add(AS_C_SCRIPT_ENGINE_NAME_SPACES),
                (0i32 as u32),
            ))
            .cast::<Ptr>();
        }
        // All methods of shared objects are also shared
        if (!obj_type.is_null() && super::as_typeinfo::as_c_type_info_is_shared(obj_type)) {
            super::candidate::set(func_traits, AS_TRAIT_SHARED, true);
        }
        super::as_string::assign_copy(func.add(AS_C_SCRIPT_FUNCTION_NAME), func_name);
        *func.add(AS_C_SCRIPT_FUNCTION_NAME_SPACE).cast::<Ptr>() = ns;
        *func.add(AS_C_SCRIPT_FUNCTION_ID).cast::<i32>() = id;
        super::as_datatype::as_c_data_type_assign(
            func.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE),
            return_type,
        );
        if (*func.add(AS_C_SCRIPT_FUNCTION_FUNC_TYPE).cast::<i32>() == AS_FUNC_SCRIPT) {
            *((*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                .add(SCRIPT_FUNCTION_DATA_SCRIPT_SECTION_IDX))
            .cast::<i32>() = section_idx;
            *((*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                .add(SCRIPT_FUNCTION_DATA_DECLARED_AT))
            .cast::<i32>() = declared_at;
        }
        array::Array::<array::DataType>::assign(
            func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
            params,
        );
        array::Array::<array::Text>::assign(
            func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_NAMES),
            param_names,
        );
        array::Array::<u32>::assign(func.add(AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS), in_out_flags);
        array::Array::<Ptr>::assign(func.add(AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS), default_args);
        *func.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>() = obj_type;
        if (!obj_type.is_null()) {
            super::dispatch::c_type_info_add_ref_internal(obj_type);
        }
        super::candidate::copy_traits(func.add(AS_C_SCRIPT_FUNCTION_TRAITS), func_traits);

        // The internal ref count was already set by the constructor
        array::Array::<Ptr>::push_last(
            this.add(AS_C_MODULE_SCRIPT_FUNCTIONS),
            (&raw mut func).cast::<u8>(),
        );
        super::as_scriptengine::as_c_script_engine_add_script_function(
            *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
            func,
        );
        // Compute the signature id
        if (!obj_type.is_null()) {
            super::as_scriptfunction::as_c_script_function_compute_signature_id(func);
        }
        // Add reference
        if is_global_function {
            super::symbols::put::<280, 72>(this.add(AS_C_MODULE_GLOBAL_FUNCTIONS), func);
        }
        0i32
    }
}

// asCModule::AddScriptFunction

// internal
#[unsafe(export_name = "_ZN9asCModule17AddScriptFunctionEP17asCScriptFunction")]
pub(crate) unsafe extern "C" fn as_c_module_add_script_function_2(this: Ptr, mut func: Ptr) -> i32 {
    unsafe {
        array::Array::<Ptr>::push_last(
            this.add(AS_C_MODULE_SCRIPT_FUNCTIONS),
            (&raw mut func).cast::<u8>(),
        );
        super::as_scriptfunction::as_c_script_function_add_ref_internal(func);
        super::as_scriptengine::as_c_script_engine_add_script_function(
            *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
            func,
        );
        // If the function that is being added is an already compiled shared function
        // then it is necessary to look for anonymous functions that may be declared
        // within it and add those as well
        if (super::dispatch::c_script_function_is_shared(func)
            && (*func.add(AS_C_SCRIPT_FUNCTION_FUNC_TYPE).cast::<i32>() == AS_FUNC_SCRIPT))
        {
            // Loop through the byte code and check all the
            // asBC_FuncPtr instructions for anonymous functions
            let mut bc: Ptr = array::address_of(
                (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                    .add(SCRIPT_FUNCTION_DATA_BYTE_CODE),
            );
            let mut bc_length: u32 = array::get_length(
                (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                    .add(SCRIPT_FUNCTION_DATA_BYTE_CODE),
            );
            {
                let mut n: u32 = (0i32 as u32);
                while (n < bc_length) {
                    let mut c: i32 = (*(array_element::<4>(bc, n as isize)).cast::<u8>() as i32);
                    if (c == (AS_BC_FUNC_PTR as i32)) {
                        let mut f: Ptr = (*((array_element::<4>(bc, n as isize))
                            .wrapping_offset((1i32 as isize) * 4))
                        .cast::<u64>() as Ptr);
                        // Anonymous functions start with $
                        // There are never two equal anonymous functions so it is not necessary to look for duplicates
                        if (!f.is_null()
                            && ((*(super::as_string::at(
                                f.add(AS_C_SCRIPT_FUNCTION_NAME),
                                (0i32 as u64),
                            ))
                            .cast::<i8>() as i32)
                                == (36i8 as i32)))
                        {
                            self::as_c_module_add_script_function_2(this, f);
                            super::symbols::put::<280, 72>(
                                this.add(AS_C_MODULE_GLOBAL_FUNCTIONS),
                                f,
                            );
                        }
                    }
                    n = n.wrapping_add(forms::layout(c as usize).words as u32);
                }
            }
        }
        0i32
    }
}

// asCModule::AddImportedFunction

// internal
#[unsafe(export_name = "_ZN9asCModule19AddImportedFunctionEiRK9asCStringRK11asCDataTypeRK8asCArrayIS3_ERKS6_I16asETypeModifiersERKS6_IPS0_EP12asSNameSpaceS2_")]
pub(crate) unsafe extern "C" fn as_c_module_add_imported_function(
    this: Ptr,
    mut id: i32,
    mut func_name: Ptr,
    mut return_type: Ptr,
    mut params: Ptr,
    mut in_out_flags: Ptr,
    mut default_args: Ptr,
    mut ns: Ptr,
    mut module_name: Ptr,
) -> i32 {
    unsafe {
        // Store the function information
        let mut func: Ptr = {
            let placement = as_memory::allocate(344u64);
            ffi::init_as_c_script_function(
                placement,
                *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
                this,
                AS_FUNC_IMPORTED,
            );
            placement
        };
        if func.is_null() {
            // Free the default args
            {
                let mut n: u32 = (0i32 as u32);
                while (n < array::get_length(default_args)) {
                    {
                        if (!(*array::Array::<Ptr>::at(default_args, n).cast::<Ptr>()).is_null()) {
                            let mut tmp: Ptr =
                                *array::Array::<Ptr>::at(default_args, n).cast::<Ptr>();
                            super::as_string::destroy(
                                *array::Array::<Ptr>::at(default_args, n).cast::<Ptr>(),
                            );
                            as_memory::release(tmp);
                        }
                    }
                    n = n.wrapping_add(1u32);
                }
            }
            return AS_OUT_OF_MEMORY;
        }
        super::as_string::assign_copy(func.add(AS_C_SCRIPT_FUNCTION_NAME), func_name);
        *func.add(AS_C_SCRIPT_FUNCTION_ID).cast::<i32>() = id;
        super::as_datatype::as_c_data_type_assign(
            func.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE),
            return_type,
        );
        *func.add(AS_C_SCRIPT_FUNCTION_NAME_SPACE).cast::<Ptr>() = ns;
        array::Array::<array::DataType>::assign(
            func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
            params,
        );
        array::Array::<u32>::assign(func.add(AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS), in_out_flags);
        array::Array::<Ptr>::assign(func.add(AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS), default_args);
        *func.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>() = null_mut::<u8>();
        let mut info: Ptr = {
            let placement = as_memory::allocate(40u64);
            super::records::named::<40, 8>(placement);
            placement
        };
        if info.is_null() {
            {
                let mut tmp_2: Ptr = func;
                super::dynamic::release_function(func);
                as_memory::release(tmp_2);
            }
            return AS_OUT_OF_MEMORY;
        }
        *info
            .add(S_BIND_INFO_IMPORTED_FUNCTION_SIGNATURE)
            .cast::<Ptr>() = func;
        *info.add(S_BIND_INFO_BOUND_FUNCTION_ID).cast::<i32>() = 1i32.wrapping_neg();
        super::as_string::assign_copy(info.add(S_BIND_INFO_IMPORT_FROM_MODULE), module_name);
        array::Array::<Ptr>::push_last(
            this.add(AS_C_MODULE_BIND_INFORMATIONS),
            (&raw mut info).cast::<u8>(),
        );
        // Add the info to the array in the engine
        if (array::get_length(
            (*this.add(AS_C_MODULE_ENGINE).cast::<Ptr>())
                .add(AS_C_SCRIPT_ENGINE_FREE_IMPORTED_FUNCTION_IDXS),
        ) != 0u32)
        {
            *(array::Array::<Ptr>::at(
                (*this.add(AS_C_MODULE_ENGINE).cast::<Ptr>())
                    .add(AS_C_SCRIPT_ENGINE_IMPORTED_FUNCTIONS),
                (array::Array::<i32>::pop_last(
                    (*this.add(AS_C_MODULE_ENGINE).cast::<Ptr>())
                        .add(AS_C_SCRIPT_ENGINE_FREE_IMPORTED_FUNCTION_IDXS),
                ) as u32),
            ))
            .cast::<Ptr>() = info;
        } else {
            array::Array::<Ptr>::push_last(
                (*this.add(AS_C_MODULE_ENGINE).cast::<Ptr>())
                    .add(AS_C_SCRIPT_ENGINE_IMPORTED_FUNCTIONS),
                (&raw mut info).cast::<u8>(),
            );
        }
        0i32
    }
}

// asCModule::GetImportedFunction

// internal
#[unsafe(export_name = "_ZNK9asCModule19GetImportedFunctionEi")]
pub(crate) unsafe extern "C" fn as_c_module_get_imported_function(
    this: Ptr,
    mut index: i32,
) -> Ptr {
    unsafe {
        *((*(array::Array::<Ptr>::at(this.add(AS_C_MODULE_BIND_INFORMATIONS), (index as u32)))
            .cast::<Ptr>())
        .add(S_BIND_INFO_IMPORTED_FUNCTION_SIGNATURE))
        .cast::<Ptr>()
    }
}

// asCModule::BindImportedFunction

// interface
#[unsafe(export_name = "_ZN9asCModule20BindImportedFunctionEjP17asIScriptFunction")]
unsafe extern "C" fn as_c_module_bind_imported_function(
    this: Ptr,
    mut index: u32,
    mut func: Ptr,
) -> i32 {
    unsafe {
        // First unbind the old function
        let mut r: i32 = super::dispatch::c_module_unbind_imported_function(this, index);
        if (r < 0i32) {
            return r;
        }
        // Must verify that the interfaces are equal
        let mut dst_value: Ptr = self::as_c_module_get_imported_function(this, (index as i32));
        if dst_value.is_null() {
            return AS_NO_FUNCTION;
        }
        if func.is_null() {
            return AS_INVALID_ARG;
        }
        let mut src_value: Ptr = super::as_scriptengine::as_c_script_engine_get_script_function(
            *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
            super::dispatch::i_script_function_get_id(func),
        );
        if src_value.is_null() {
            return AS_NO_FUNCTION;
        }
        // Verify return type
        if (super::as_datatype::as_c_data_type_different(
            dst_value.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE),
            src_value.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE),
        )) {
            return AS_INVALID_INTERFACE;
        }
        if (array::get_length(dst_value.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES))
            != array::get_length(src_value.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES)))
        {
            return AS_INVALID_INTERFACE;
        }
        {
            let mut n: u32 = (0i32 as u32);
            while (n < array::get_length(dst_value.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES))) {
                {
                    if (super::as_datatype::as_c_data_type_different(
                        array::Array::<array::DataType>::at(
                            dst_value.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                            n,
                        ),
                        array::Array::<array::DataType>::at(
                            src_value.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                            n,
                        ),
                    )) {
                        return AS_INVALID_INTERFACE;
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        *((*(array::Array::<Ptr>::at(this.add(AS_C_MODULE_BIND_INFORMATIONS), index))
            .cast::<Ptr>())
        .add(S_BIND_INFO_BOUND_FUNCTION_ID))
        .cast::<i32>() = super::dispatch::c_script_function_get_id(src_value);
        super::as_scriptfunction::as_c_script_function_add_ref_internal(src_value);
        AS_SUCCESS
    }
}

// asCModule::UnbindImportedFunction

// interface
#[unsafe(export_name = "_ZN9asCModule22UnbindImportedFunctionEj")]
unsafe extern "C" fn as_c_module_unbind_imported_function(this: Ptr, mut index: u32) -> i32 {
    unsafe {
        if (index >= array::get_length(this.add(AS_C_MODULE_BIND_INFORMATIONS))) {
            return AS_INVALID_ARG;
        }
        // Remove reference to old module
        if (!(*(array::Array::<Ptr>::at(this.add(AS_C_MODULE_BIND_INFORMATIONS), index))
            .cast::<Ptr>())
        .is_null())
        {
            let mut old_func_id: i32 =
                *((*(array::Array::<Ptr>::at(this.add(AS_C_MODULE_BIND_INFORMATIONS), index))
                    .cast::<Ptr>())
                .add(S_BIND_INFO_BOUND_FUNCTION_ID))
                .cast::<i32>();
            if (old_func_id != 1i32.wrapping_neg()) {
                *((*(array::Array::<Ptr>::at(this.add(AS_C_MODULE_BIND_INFORMATIONS), index))
                    .cast::<Ptr>())
                .add(S_BIND_INFO_BOUND_FUNCTION_ID))
                .cast::<i32>() = 1i32.wrapping_neg();
                super::as_scriptfunction::as_c_script_function_release_internal(
                    *(array::Array::<Ptr>::at(
                        (*this.add(AS_C_MODULE_ENGINE).cast::<Ptr>())
                            .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                        (old_func_id as u32),
                    ))
                    .cast::<Ptr>(),
                );
            }
        }
        AS_SUCCESS
    }
}

// asCModule::GetImportedFunctionDeclaration

// interface
#[unsafe(export_name = "_ZNK9asCModule30GetImportedFunctionDeclarationEj")]
unsafe extern "C" fn as_c_module_get_imported_function_declaration(
    this: Ptr,
    mut index: u32,
) -> Ptr {
    unsafe {
        let mut func: Ptr = self::as_c_module_get_imported_function(this, (index as i32));
        if func.is_null() {
            return null_mut::<u8>();
        }
        let mut temp_string: Ptr = super::as_thread::get_local().add(AS_C_THREAD_LOCAL_DATA_STRING);
        {
            let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
            super::as_string::assign_move(
                temp_string,
                tmp.create(|dst| {
                    super::as_scriptfunction::as_c_script_function_get_declaration_str(
                        dst, func, true, false, false,
                    );
                }),
            );
        }
        super::as_string::address(temp_string)
    }
}

// asCModule::GetImportedFunctionSourceModule

// interface
#[unsafe(export_name = "_ZNK9asCModule31GetImportedFunctionSourceModuleEj")]
unsafe extern "C" fn as_c_module_get_imported_function_source_module(
    this: Ptr,
    mut index: u32,
) -> Ptr {
    unsafe {
        if (index >= array::get_length(this.add(AS_C_MODULE_BIND_INFORMATIONS))) {
            return null_mut::<u8>();
        }
        super::as_string::address(
            (*(array::Array::<Ptr>::at(this.add(AS_C_MODULE_BIND_INFORMATIONS), index))
                .cast::<Ptr>())
            .add(S_BIND_INFO_IMPORT_FROM_MODULE),
        )
    }
}

// asCModule::BindAllImportedFunctions

// inteface
#[unsafe(export_name = "_ZN9asCModule24BindAllImportedFunctionsEv")]
unsafe extern "C" fn as_c_module_bind_all_imported_functions(this: Ptr) -> i32 {
    unsafe {
        let mut not_all_functions_were_bound: bool = false;
        // Bind imported functions
        let mut c: i32 = (super::dispatch::c_module_get_imported_function_count(this) as i32);
        {
            let mut n: i32 = 0i32;
            while (n < c) {
                {
                    let mut import_func: Ptr = self::as_c_module_get_imported_function(this, n);
                    if import_func.is_null() {
                        return AS_ERROR;
                    }
                    let mut str_value_storage =
                        std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                    let str_value = str_value_storage.create(|dst| {
                        super::as_scriptfunction::as_c_script_function_get_declaration_str(
                            dst,
                            import_func,
                            false,
                            true,
                            false,
                        );
                    });
                    // Get module name from where the function should be imported
                    let mut module_name: Ptr =
                        super::dispatch::c_module_get_imported_function_source_module(
                            this,
                            (n as u32),
                        );
                    if module_name.is_null() {
                        return AS_ERROR;
                    }
                    let mut src_mod: Ptr = super::as_scriptengine::as_c_script_engine_get_module_2(
                        *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
                        module_name,
                        false,
                    );
                    let mut func: Ptr = null_mut::<u8>();
                    if (!src_mod.is_null()) {
                        func = super::dispatch::c_module_get_function_by_decl(
                            src_mod,
                            super::as_string::address(str_value),
                        );
                    }
                    if func.is_null() {
                        not_all_functions_were_bound = true;
                    } else {
                        if (super::dispatch::c_module_bind_imported_function(
                            this,
                            (n as u32),
                            func,
                        ) < 0i32)
                        {
                            not_all_functions_were_bound = true;
                        }
                    }
                }
                n = n.wrapping_add(1i32);
            }
        }
        if not_all_functions_were_bound {
            return AS_CANT_BIND_ALL_FUNCTIONS;
        }
        AS_SUCCESS
    }
}

// asCModule::UnbindAllImportedFunctions

// interface
#[unsafe(export_name = "_ZN9asCModule26UnbindAllImportedFunctionsEv")]
unsafe extern "C" fn as_c_module_unbind_all_imported_functions(this: Ptr) -> i32 {
    unsafe {
        let mut c: u32 = super::dispatch::c_module_get_imported_function_count(this);
        {
            let mut n: u32 = (0i32 as u32);
            while (n < c) {
                {
                    super::dispatch::c_module_unbind_imported_function(this, n);
                }
                n = n.wrapping_add(1u32);
            }
        }
        AS_SUCCESS
    }
}

// asCModule::GetType

// internal
#[unsafe(export_name = "_ZN9asCModule7GetTypeEPKcP12asSNameSpace")]
pub(crate) unsafe extern "C" fn as_c_module_get_type(
    this: Ptr,
    mut type_value: Ptr,
    mut ns: Ptr,
) -> Ptr {
    unsafe {
        let mut n: u32 = 0u32;
        // TODO: optimize: Improve linear search
        {
            n = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_MODULE_CLASS_TYPES))) {
                {
                    if (super::as_string::eq_c(
                        (*(array::Array::<Ptr>::at(this.add(AS_C_MODULE_CLASS_TYPES), n))
                            .cast::<Ptr>())
                        .add(AS_C_TYPE_INFO_NAME),
                        type_value,
                    ) && (*((*(array::Array::<Ptr>::at(
                        this.add(AS_C_MODULE_CLASS_TYPES),
                        n,
                    ))
                    .cast::<Ptr>())
                    .add(AS_C_TYPE_INFO_NAME_SPACE))
                    .cast::<Ptr>()
                        == ns))
                    {
                        return *(array::Array::<Ptr>::at(this.add(AS_C_MODULE_CLASS_TYPES), n))
                            .cast::<Ptr>();
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        {
            n = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_MODULE_ENUM_TYPES))) {
                {
                    if (super::as_string::eq_c(
                        (*(array::Array::<Ptr>::at(this.add(AS_C_MODULE_ENUM_TYPES), n))
                            .cast::<Ptr>())
                        .add(AS_C_TYPE_INFO_NAME),
                        type_value,
                    ) && (*((*(array::Array::<Ptr>::at(this.add(AS_C_MODULE_ENUM_TYPES), n))
                        .cast::<Ptr>())
                    .add(AS_C_TYPE_INFO_NAME_SPACE))
                    .cast::<Ptr>()
                        == ns))
                    {
                        return *(array::Array::<Ptr>::at(this.add(AS_C_MODULE_ENUM_TYPES), n))
                            .cast::<Ptr>();
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        {
            n = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_MODULE_TYPE_DEFS))) {
                {
                    if (super::as_string::eq_c(
                        (*(array::Array::<Ptr>::at(this.add(AS_C_MODULE_TYPE_DEFS), n))
                            .cast::<Ptr>())
                        .add(AS_C_TYPE_INFO_NAME),
                        type_value,
                    ) && (*((*(array::Array::<Ptr>::at(this.add(AS_C_MODULE_TYPE_DEFS), n))
                        .cast::<Ptr>())
                    .add(AS_C_TYPE_INFO_NAME_SPACE))
                    .cast::<Ptr>()
                        == ns))
                    {
                        return *(array::Array::<Ptr>::at(this.add(AS_C_MODULE_TYPE_DEFS), n))
                            .cast::<Ptr>();
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        {
            n = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_MODULE_FUNC_DEFS))) {
                {
                    if (super::as_string::eq_c(
                        (*(array::Array::<Ptr>::at(this.add(AS_C_MODULE_FUNC_DEFS), n))
                            .cast::<Ptr>())
                        .add(AS_C_TYPE_INFO_NAME),
                        type_value,
                    ) && (*((*(array::Array::<Ptr>::at(this.add(AS_C_MODULE_FUNC_DEFS), n))
                        .cast::<Ptr>())
                    .add(AS_C_TYPE_INFO_NAME_SPACE))
                    .cast::<Ptr>()
                        == ns))
                    {
                        return *(array::Array::<Ptr>::at(this.add(AS_C_MODULE_FUNC_DEFS), n))
                            .cast::<Ptr>();
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        null_mut::<u8>()
    }
}

// asCModule::GetObjectType

// internal
#[unsafe(export_name = "_ZN9asCModule13GetObjectTypeEPKcP12asSNameSpace")]
unsafe extern "C" fn as_c_module_get_object_type(
    this: Ptr,
    mut type_value: Ptr,
    mut ns: Ptr,
) -> Ptr {
    unsafe {
        let mut n: u32 = 0u32;
        // TODO: optimize: Improve linear search
        {
            n = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_MODULE_CLASS_TYPES))) {
                {
                    if (super::as_string::eq_c(
                        (*(array::Array::<Ptr>::at(this.add(AS_C_MODULE_CLASS_TYPES), n))
                            .cast::<Ptr>())
                        .add(AS_C_TYPE_INFO_NAME),
                        type_value,
                    ) && (*((*(array::Array::<Ptr>::at(
                        this.add(AS_C_MODULE_CLASS_TYPES),
                        n,
                    ))
                    .cast::<Ptr>())
                    .add(AS_C_TYPE_INFO_NAME_SPACE))
                    .cast::<Ptr>()
                        == ns))
                    {
                        return *(array::Array::<Ptr>::at(this.add(AS_C_MODULE_CLASS_TYPES), n))
                            .cast::<Ptr>();
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        null_mut::<u8>()
    }
}

// asCModule::AllocateGlobalProperty

// internal
#[unsafe(export_name = "_ZN9asCModule22AllocateGlobalPropertyEPKcRK11asCDataTypeP12asSNameSpace")]
pub(crate) unsafe extern "C" fn as_c_module_allocate_global_property(
    this: Ptr,
    mut prop_name: Ptr,
    mut dt: Ptr,
    mut ns: Ptr,
) -> Ptr {
    unsafe {
        let mut prop: Ptr = super::as_scriptengine::as_c_script_engine_allocate_global_property(
            *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
        );
        super::as_string::assign_c(prop.add(AS_C_GLOBAL_PROPERTY_NAME), prop_name);
        *prop.add(AS_C_GLOBAL_PROPERTY_NAME_SPACE).cast::<Ptr>() = ns;
        // Allocate the memory for this property based on its type
        super::as_datatype::as_c_data_type_assign(prop.add(AS_C_GLOBAL_PROPERTY_TYPE), dt);
        super::as_globalproperty::as_c_global_property_allocate_memory(prop);
        // Make an entry in the address to variable map
        {
            let mut tmp = std::pin::pin!(Storage::<8>::new(None));
            super::map::Map::<Ptr, Ptr>::insert(
                (*this.add(AS_C_MODULE_ENGINE).cast::<Ptr>())
                    .add(AS_C_SCRIPT_ENGINE_VAR_ADDRESS_MAP),
                tmp.put(super::as_globalproperty::as_c_global_property_get_address_of_value(prop)),
                (&raw mut prop).cast::<u8>(),
            );
        }
        // Store the variable in the module scope
        super::symbols::put::<56, 0>(this.add(AS_C_MODULE_SCRIPT_GLOBALS), prop);
        super::as_globalproperty::as_c_global_property_add_ref(prop);
        prop
    }
}

// asCModule::IsEmpty

// internal
#[unsafe(export_name = "_ZNK9asCModule7IsEmptyEv")]
pub(crate) unsafe extern "C" fn as_c_module_is_empty(this: Ptr) -> bool {
    unsafe {
        if (array::get_length(this.add(AS_C_MODULE_SCRIPT_FUNCTIONS)) != 0u32) {
            return false;
        }
        if (super::symbols::size(this.add(AS_C_MODULE_GLOBAL_FUNCTIONS)) != 0u32) {
            return false;
        }
        if (array::get_length(this.add(AS_C_MODULE_BIND_INFORMATIONS)) != 0u32) {
            return false;
        }
        if (super::symbols::size(this.add(AS_C_MODULE_SCRIPT_GLOBALS)) != 0u32) {
            return false;
        }
        if (array::get_length(this.add(AS_C_MODULE_CLASS_TYPES)) != 0u32) {
            return false;
        }
        if (array::get_length(this.add(AS_C_MODULE_ENUM_TYPES)) != 0u32) {
            return false;
        }
        if (array::get_length(this.add(AS_C_MODULE_TYPE_DEFS)) != 0u32) {
            return false;
        }
        if (array::get_length(this.add(AS_C_MODULE_FUNC_DEFS)) != 0u32) {
            return false;
        }
        true
    }
}

// asCModule::SaveByteCode

// interface
#[unsafe(export_name = "_ZNK9asCModule12SaveByteCodeEP15asIBinaryStreamb")]
unsafe extern "C" fn as_c_module_save_byte_code(
    this: Ptr,
    mut out_value: Ptr,
    mut strip_debug_info: bool,
) -> i32 {
    unsafe {
        if out_value.is_null() {
            return AS_INVALID_ARG;
        }
        // Make sure there is actually something to save
        if self::as_c_module_is_empty(this) {
            return AS_ERROR;
        }
        let mut write_storage = std::pin::pin!(Storage::<592>::new(Some(
            super::as_restore::dispose_as_c_writer
        )));
        let write = write_storage.create(|dst| {
            super::as_restore::initialize_as_c_writer_as_c_writer(
                dst,
                this,
                out_value,
                *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
                strip_debug_info,
            );
        });
        super::as_restore::as_c_writer_write(write)
    }
}

// asCModule::LoadByteCode

// interface
#[unsafe(export_name = "_ZN9asCModule12LoadByteCodeEP15asIBinaryStreamPb")]
unsafe extern "C" fn as_c_module_load_byte_code(
    this: Ptr,
    mut in_value: Ptr,
    mut was_debug_info_stripped: Ptr,
) -> i32 {
    unsafe {
        if in_value.is_null() {
            return AS_INVALID_ARG;
        }
        // Don't allow the module to be rebuilt if there are still
        // external references that will need the previous code
        if self::as_c_module_has_external_references(this, false) {
            super::dispatch::c_script_engine_write_message(
                *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
                c_text(c""),
                0i32,
                0i32,
                AS_MSGTYPE_ERROR,
                c_text(c"The module is still in use and cannot be rebuilt. Discard it and request another module"),
            );
            return AS_MODULE_IS_IN_USE;
        }
        // Only permit loading bytecode if no other thread is currently compiling
        // TODO: It should be possible to have multiple threads perform compilations
        let mut r: i32 = super::as_scriptengine::as_c_script_engine_request_build(
            *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
        );
        if (r < 0i32) {
            return r;
        }
        let mut read_storage = std::pin::pin!(Storage::<544>::new(Some(
            super::as_restore::dispose_as_c_reader
        )));
        let read = read_storage.create(|dst| {
            super::as_restore::initialize_as_c_reader_as_c_reader(
                dst,
                this,
                in_value,
                *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
            );
        });
        r = super::as_restore::as_c_reader_read(read, was_debug_info_stripped);
        if (r < 0i32) {
            super::as_scriptengine::as_c_script_engine_build_completed(
                *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
            );
            return r;
        }
        self::as_c_module_jit_compile(this);
        super::as_scriptengine::as_c_script_engine_build_completed(
            *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
        );
        r
    }
}

// asCModule::CompileGlobalVar

// interface
#[unsafe(export_name = "_ZN9asCModule16CompileGlobalVarEPKcS1_i")]
unsafe extern "C" fn as_c_module_compile_global_var(
    this: Ptr,
    mut section_name: Ptr,
    mut code: Ptr,
    mut line_offset: i32,
) -> i32 {
    unsafe {
        // Validate arguments
        if code.is_null() {
            return AS_INVALID_ARG;
        }
        // Only one thread may build at one time
        // TODO: It should be possible to have multiple threads perform compilations
        let mut r: i32 = super::as_scriptengine::as_c_script_engine_request_build(
            *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
        );
        if (r < 0i32) {
            return r;
        }
        // Prepare the engine
        super::as_scriptengine::as_c_script_engine_prepare_engine(
            *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
        );
        if (*((*this.add(AS_C_MODULE_ENGINE).cast::<Ptr>()).add(AS_C_SCRIPT_ENGINE_CONFIG_FAILED))
            .cast::<bool>())
        {
            super::dispatch::c_script_engine_write_message(
                *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
                c_text(c""),
                0i32,
                0i32,
                AS_MSGTYPE_ERROR,
                c_text(c"Invalid configuration. Verify the registered application interface."),
            );
            super::as_scriptengine::as_c_script_engine_build_completed(
                *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
            );
            return AS_INVALID_CONFIGURATION;
        }
        // Compile the global variable and add it to the module scope
        let mut var_builder_storage = std::pin::pin!(Storage::<496>::new(Some(
            super::as_builder::dispose_as_c_builder
        )));
        let var_builder = var_builder_storage.create(|dst| {
            super::as_builder::construct_as_c_builder(
                dst,
                *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
                this,
            );
        });
        let mut str_value_storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
        let str_value = str_value_storage.create(|dst| {
            super::as_string::from_c(dst, code);
        });
        r = super::as_builder::as_c_builder_compile_global_var(
            var_builder,
            section_name,
            super::as_string::address(str_value),
            line_offset,
        );
        super::as_scriptengine::as_c_script_engine_build_completed(
            *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
        );
        // Initialize the variable
        if ((r >= 0i32)
            && *(((*this.add(AS_C_MODULE_ENGINE).cast::<Ptr>()).add(AS_C_SCRIPT_ENGINE_EP))
                .add(INIT_GLOBAL_VARS_AFTER_BUILD))
            .cast::<bool>())
        {
            // Clear the memory
            let mut prop: Ptr = super::symbols::last(this.add(AS_C_MODULE_SCRIPT_GLOBALS));
            if (!prop.is_null()) {
                super::records::fill(
                    super::as_globalproperty::as_c_global_property_get_address_of_value(prop),
                    0i32,
                    4u64.wrapping_mul(
                        (super::as_datatype::as_c_data_type_get_size_on_stack_d_words(
                            prop.add(AS_C_GLOBAL_PROPERTY_TYPE),
                        ) as u64),
                    ),
                );
                if (!super::as_globalproperty::as_c_global_property_get_init_func(prop).is_null()) {
                    // Call the init function for the global variable
                    let mut ctx: Ptr = null_mut::<u8>();
                    r = super::as_scriptengine::as_c_script_engine_create_context_2(
                        *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
                        (&raw mut ctx).cast::<u8>(),
                        true,
                    );
                    if (r < 0i32) {
                        return r;
                    }
                    r = super::dispatch::i_script_context_prepare(
                        ctx,
                        super::as_globalproperty::as_c_global_property_get_init_func(prop),
                    );
                    if (r >= 0i32) {
                        r = super::dispatch::i_script_context_execute(ctx);
                    }
                    super::dispatch::i_script_context_release(ctx);
                }
            }
        }
        r
    }
}

// asCModule::CompileFunction

// interface
#[unsafe(export_name = "_ZN9asCModule15CompileFunctionEPKcS1_ijPP17asIScriptFunction")]
unsafe extern "C" fn as_c_module_compile_function(
    this: Ptr,
    mut section_name: Ptr,
    mut code: Ptr,
    mut line_offset: i32,
    mut compile_flags: u32,
    mut out_func: Ptr,
) -> i32 {
    unsafe {
        // Make sure the outFunc is null if the function fails, so the
        // application doesn't attempt to release a non-existent function
        if (!out_func.is_null()) {
            *out_func.cast::<Ptr>() = null_mut::<u8>();
        }
        // Validate arguments
        if (code.is_null()
            || ((compile_flags != (0i32 as u32)) && (compile_flags != AS_COMP_ADD_TO_MODULE)))
        {
            return AS_INVALID_ARG;
        }
        // Only one thread may build at one time
        // TODO: It should be possible to have multiple threads perform compilations
        let mut r: i32 = super::as_scriptengine::as_c_script_engine_request_build(
            *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
        );
        if (r < 0i32) {
            return r;
        }
        // Prepare the engine
        super::as_scriptengine::as_c_script_engine_prepare_engine(
            *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
        );
        if (*((*this.add(AS_C_MODULE_ENGINE).cast::<Ptr>()).add(AS_C_SCRIPT_ENGINE_CONFIG_FAILED))
            .cast::<bool>())
        {
            super::dispatch::c_script_engine_write_message(
                *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
                c_text(c""),
                0i32,
                0i32,
                AS_MSGTYPE_ERROR,
                c_text(c"Invalid configuration. Verify the registered application interface."),
            );
            super::as_scriptengine::as_c_script_engine_build_completed(
                *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
            );
            return AS_INVALID_CONFIGURATION;
        }
        // Compile the single function
        let mut func_builder_storage = std::pin::pin!(Storage::<496>::new(Some(
            super::as_builder::dispose_as_c_builder
        )));
        let func_builder = func_builder_storage.create(|dst| {
            super::as_builder::construct_as_c_builder(
                dst,
                *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
                this,
            );
        });
        let mut str_value_storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
        let str_value = str_value_storage.create(|dst| {
            super::as_string::from_c(dst, code);
        });
        let mut func: Ptr = null_mut::<u8>();
        r = super::as_builder::as_c_builder_compile_function(
            func_builder,
            section_name,
            super::as_string::address(str_value),
            line_offset,
            compile_flags,
            (&raw mut func).cast::<u8>(),
        );
        super::as_scriptengine::as_c_script_engine_build_completed(
            *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
        );
        if (((r >= 0i32) && !out_func.is_null()) && !func.is_null()) {
            // Return the function to the caller and add an external reference
            *out_func.cast::<Ptr>() = func;
            super::dispatch::c_script_function_add_ref(func);
        }
        // Release our reference to the function
        if (!func.is_null()) {
            super::as_scriptfunction::as_c_script_function_release_internal(func);
        }
        r
    }
}

// asCModule::RemoveFunction

// interface
#[unsafe(export_name = "_ZN9asCModule14RemoveFunctionEP17asIScriptFunction")]
unsafe extern "C" fn as_c_module_remove_function(this: Ptr, mut func: Ptr) -> i32 {
    unsafe {
        // Find the global function
        let mut f: Ptr = func;
        let mut idx: i32 = super::symbols::index(this.add(AS_C_MODULE_GLOBAL_FUNCTIONS), f);
        if (idx >= 0i32) {
            super::symbols::erase::<280, 72>(this.add(AS_C_MODULE_GLOBAL_FUNCTIONS), (idx as u32));
            array::Array::<Ptr>::remove_value(
                this.add(AS_C_MODULE_SCRIPT_FUNCTIONS),
                (&raw mut f).cast::<u8>(),
            );
            super::as_scriptfunction::as_c_script_function_release_internal(f);
            return 0i32;
        }
        AS_NO_FUNCTION
    }
}

// asCModule::AddFuncDef

// internal
#[unsafe(export_name = "_ZN9asCModule10AddFuncDefERK9asCStringP12asSNameSpaceP13asCObjectType")]
pub(crate) unsafe extern "C" fn as_c_module_add_func_def(
    this: Ptr,
    mut func_name: Ptr,
    mut ns: Ptr,
    mut parent: Ptr,
) -> i32 {
    unsafe {
        let mut func: Ptr = {
            let placement = as_memory::allocate(344u64);
            ffi::init_as_c_script_function(
                placement,
                *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
                null_mut::<u8>(),
                AS_FUNC_FUNCDEF,
            );
            placement
        };
        if func.is_null() {
            return AS_OUT_OF_MEMORY;
        }
        super::as_string::assign_copy(func.add(AS_C_SCRIPT_FUNCTION_NAME), func_name);
        *func.add(AS_C_SCRIPT_FUNCTION_NAME_SPACE).cast::<Ptr>() = ns;
        *func.add(AS_C_SCRIPT_FUNCTION_MODULE).cast::<Ptr>() = this;
        let mut fdt: Ptr = {
            let placement = as_memory::allocate(136u64);
            ffi::init_as_c_funcdef_type(
                placement,
                *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
                func,
            );
            placement
        };
        array::Array::<Ptr>::push_last(
            this.add(AS_C_MODULE_FUNC_DEFS),
            (&raw mut fdt).cast::<u8>(),
        );
        array::Array::<Ptr>::push_last(
            (*this.add(AS_C_MODULE_ENGINE).cast::<Ptr>()).add(AS_C_SCRIPT_ENGINE_FUNC_DEFS),
            (&raw mut fdt).cast::<u8>(),
        );
        *func.add(AS_C_SCRIPT_FUNCTION_ID).cast::<i32>() =
            super::as_scriptengine::as_c_script_engine_get_next_script_function_id(
                *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
            );
        super::as_scriptengine::as_c_script_engine_add_script_function(
            *this.add(AS_C_MODULE_ENGINE).cast::<Ptr>(),
            func,
        );
        if (!parent.is_null()) {
            array::Array::<Ptr>::push_last(
                parent.add(AS_C_OBJECT_TYPE_CHILD_FUNC_DEFS),
                (&raw mut fdt).cast::<u8>(),
            );
            *fdt.add(AS_C_FUNCDEF_TYPE_PARENT_CLASS).cast::<Ptr>() = parent;
        }
        (array::get_length(this.add(AS_C_MODULE_FUNC_DEFS)) as i32).wrapping_sub(1i32)
    }
}

// asCModule::SetAccessMask

// interface
#[unsafe(export_name = "_ZN9asCModule13SetAccessMaskEj")]
unsafe extern "C" fn as_c_module_set_access_mask(this: Ptr, mut mask: u32) -> u32 {
    unsafe {
        let mut old: u32 = *this.add(AS_C_MODULE_ACCESS_MASK).cast::<u32>();
        *this.add(AS_C_MODULE_ACCESS_MASK).cast::<u32>() = mask;
        old
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) unsafe fn add_top_function(
    module: Ptr,
    section: i32,
    location: i32,
    id: i32,
    name: Ptr,
    result: Ptr,
    params: Ptr,
    names: Ptr,
    modifiers: Ptr,
    defaults: Ptr,
    interface: bool,
) -> i32 {
    let mut traits = 0u32;
    unsafe {
        as_c_module_add_script_function(
            module,
            section,
            location,
            id,
            name,
            result,
            params,
            names,
            modifiers,
            defaults,
            interface,
            NULL,
            false,
            std::ptr::addr_of_mut!(traits).cast(),
            NULL,
        )
    }
}
