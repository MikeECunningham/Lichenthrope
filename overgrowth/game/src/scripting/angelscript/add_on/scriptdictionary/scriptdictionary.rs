//! Scripting/angelscript/add_on/scriptdictionary/scriptdictionary from Overdone. Modified and translated to Rust.
// Adapted from the AngelScript SDK script dictionary add-on, zlib license.

#[rustfmt::skip]
#[path = "bindings/scriptdictionary.rs"]
mod ffi;
use crate::{NULL, Ptr, c_text};

const S_DICTIONARY_CACHE_DICT_TYPE: usize = 0;
const S_DICTIONARY_CACHE_ARRAY_TYPE: usize = 8;
const C_SCRIPT_DICTIONARY_REF_COUNT: usize = 16;
const C_SCRIPT_DICTIONARY_GC_FLAG: usize = 20;
const C_SCRIPT_DICTIONARY_ENGINE: usize = 8;
const M_VALUE_OBJ: usize = 0;
const C_SCRIPT_DICT_VALUE_M_TYPE_ID: usize = 8;
const AS_OBJ_VALUE: u32 = 2u32;
const AS_TYPEID_DOUBLE: u32 = 11u32;
const AS_TYPEID_INT64: u32 = 5u32;
const AS_OBJ_ASHANDLE: u32 = 128u32;
const AS_BEHAVE_CONSTRUCT: u32 = 0u32;
const AS_BEHAVE_DESTRUCT: u32 = 2u32;
const AS_OBJ_REF: u32 = 1u32;
const AS_OBJ_GC: u32 = 4u32;
const AS_BEHAVE_FACTORY: u32 = 3u32;
const AS_BEHAVE_LIST_FACTORY: u32 = 4u32;
const AS_BEHAVE_ADDREF: u32 = 5u32;
const AS_BEHAVE_RELEASE: u32 = 6u32;
const AS_BEHAVE_GETREFCOUNT: u32 = 9u32;
const AS_BEHAVE_SETGCFLAG: u32 = 10u32;
const AS_BEHAVE_GETGCFLAG: u32 = 11u32;
const AS_BEHAVE_ENUMREFS: u32 = 12u32;
const AS_BEHAVE_RELEASEREFS: u32 = 13u32;

// SDictionaryCache::Setup

// This is called from RegisterScriptDictionary
pub(crate) unsafe extern "C" fn s_dictionary_cache_setup(engine: Ptr) {
    unsafe {
        let mut cache: Ptr = ffi::as_i_script_engine_get_user_data(engine, 1003u64);
        if cache == NULL {
            cache = ffi::new_s_dictionary_cache();
            ffi::as_i_script_engine_set_user_data(engine, cache, 1003u64);
            ffi::as_i_script_engine_set_engine_user_data_cleanup_callback(
                engine,
                self::s_dictionary_cache_cleanup as *const () as Ptr,
                1003u64,
            );
            *cache.add(S_DICTIONARY_CACHE_DICT_TYPE).cast::<Ptr>() =
                ffi::as_i_script_engine_get_type_info_by_name(engine, c_text(c"dictionary"));
            *cache.add(S_DICTIONARY_CACHE_ARRAY_TYPE).cast::<Ptr>() =
                ffi::as_i_script_engine_get_type_info_by_decl(engine, c_text(c"array<string>"));
        }
    }
}

// SDictionaryCache::Cleanup

// This is called from the engine when shutting down
pub(crate) unsafe extern "C" fn s_dictionary_cache_cleanup(engine: Ptr) {
    unsafe {
        let cache: Ptr = ffi::as_i_script_engine_get_user_data(engine, 1003u64);
        if !cache.is_null() {
            ffi::delete_s_dictionary_cache(cache);
        }
    }
}

// lich_dict_key_destroy
pub(crate) unsafe extern "C" fn lich_dict_key_destroy(p: Ptr) {
    unsafe {
        ffi::basic_string_basic_string(p);
    }
}

// lich_dict_error
pub(crate) unsafe extern "C" fn lich_dict_error() {
    unsafe {
        let ctx: Ptr = ffi::as_get_active_context();
        if !ctx.is_null() {
            ffi::as_i_script_context_set_exception(
                ctx,
                c_text(c"Invalid access to non-existing value"),
            );
        }
    }
}

// lich_dict_enum
pub(crate) unsafe extern "C" fn lich_dict_enum(e: Ptr, obj: Ptr) {
    unsafe {
        ffi::as_i_script_engine_gc_enum_callback(e, obj);
    }
}

/// # Safety
/// The engine and type must be live. Any object argument belongs to
/// that type and is held by the caller for this reference operation.
pub unsafe fn lich_dict_create(e: Ptr, id: i32) -> Ptr {
    unsafe {
        ffi::as_i_script_engine_create_script_object(
            e,
            ffi::as_i_script_engine_get_type_info_by_id(e, id),
        )
    }
}

/// # Safety
/// The engine and type must be live. Any object argument belongs to
/// that type and is held by the caller for this reference operation.
pub unsafe fn lich_dict_release(e: Ptr, p: Ptr, id: i32) {
    unsafe {
        ffi::as_i_script_engine_release_script_object(
            e,
            p,
            ffi::as_i_script_engine_get_type_info_by_id(e, id),
        );
    }
}

/// # Safety
/// The engine and type must be live. Any object argument belongs to
/// that type and is held by the caller for this reference operation.
pub unsafe fn lich_dict_retain(e: Ptr, p: Ptr, id: i32) {
    unsafe {
        ffi::as_i_script_engine_add_ref_script_object(
            e,
            p,
            ffi::as_i_script_engine_get_type_info_by_id(e, id),
        );
    }
}

// lich_dict_copy
pub(crate) unsafe extern "C" fn lich_dict_copy(e: Ptr, p: Ptr, id: i32) -> Ptr {
    unsafe {
        ffi::as_i_script_engine_create_script_object_copy(
            e,
            p,
            ffi::as_i_script_engine_get_type_info_by_id(e, id),
        )
    }
}

// lich_dict_assign
pub(crate) unsafe extern "C" fn lich_dict_assign(e: Ptr, dst_value: Ptr, src_value: Ptr, id: i32) {
    unsafe {
        ffi::as_i_script_engine_assign_script_object(
            e,
            dst_value,
            src_value,
            ffi::as_i_script_engine_get_type_info_by_id(e, id),
        );
    }
}

// lich_dict_cast
pub(crate) unsafe extern "C" fn lich_dict_cast(e: Ptr, p: Ptr, id: i32, dest: i32, out_value: Ptr) {
    unsafe {
        ffi::as_i_script_engine_ref_cast_object(
            e,
            p,
            ffi::as_i_script_engine_get_type_info_by_id(e, id),
            ffi::as_i_script_engine_get_type_info_by_id(e, dest),
            out_value,
        );
    }
}

// lich_dict_width
pub(crate) unsafe extern "C" fn lich_dict_width(e: Ptr, id: i32) -> i32 {
    unsafe {
        let t: Ptr = ffi::as_i_script_engine_get_type_info_by_id(e, id);
        if t.is_null() {
            0i32
        } else {
            if (ffi::as_i_type_info_get_flags(t) & AS_OBJ_VALUE) != 0u32 {
                ffi::as_i_type_info_get_size(t) as i32
            } else {
                (8u64 as i32).wrapping_neg()
            }
        }
    }
}

// lich_dict_keys
pub(crate) unsafe extern "C" fn lich_dict_keys(e: Ptr, count: u32) -> Ptr {
    unsafe {
        let types: Ptr = ffi::as_i_script_engine_get_user_data(e, 1003u64);
        ffi::c_script_array_create(
            *types.add(S_DICTIONARY_CACHE_ARRAY_TYPE).cast::<Ptr>(),
            count,
        )
    }
}

// lich_dict_key
pub(crate) unsafe extern "C" fn lich_dict_key(keys: Ptr, i: u32) -> Ptr {
    unsafe { ffi::c_script_array_at(keys, i) }
}

// CScriptDictionary::Create
pub(crate) unsafe extern "C" fn c_script_dictionary_create(engine: Ptr) -> Ptr {
    unsafe {
        // Use the custom memory routine from AngelScript to allow application to better control how much memory is used
        let obj: Ptr = ffi::as_alloc_mem(80u64.wrapping_add(8u64));
        {
            let placement = obj;
            ffi::init_c_script_dictionary(placement, engine);
            placement
        };
        obj
    }
}

// CScriptDictionary::Create
pub(crate) unsafe extern "C" fn c_script_dictionary_create_2(buffer: Ptr) -> Ptr {
    unsafe {
        // Use the custom memory routine from AngelScript to allow application to better control how much memory is used
        let obj: Ptr = ffi::as_alloc_mem(80u64.wrapping_add(8u64));
        {
            let placement = obj;
            ffi::init_c_script_dictionary_2(placement, buffer);
            placement
        };
        obj
    }
}

// CScriptDictionary::CScriptDictionary
pub(crate) unsafe extern "C" fn initialize_c_script_dictionary_c_script_dictionary(
    this: Ptr,
    engine: Ptr,
) {
    unsafe {
        this.cast::<*const ()>().write(VIRTUALS);
        ffi::c_script_dictionary_init(this, engine);
    }
}

// CScriptDictionary::Init
pub(crate) unsafe extern "C" fn c_script_dictionary_init(this: Ptr, e: Ptr) {
    unsafe {
        // We start with one reference
        *this.add(C_SCRIPT_DICTIONARY_REF_COUNT).cast::<i32>() = 1i32;
        *this.add(C_SCRIPT_DICTIONARY_GC_FLAG).cast::<bool>() = false;
        // Keep a reference to the engine for as long as we live
        // We don't increment the reference counter, because the
        // engine will hold a pointer to the object in the GC.
        *this.add(C_SCRIPT_DICTIONARY_ENGINE).cast::<Ptr>() = e;
        ffi::lich_dictionary_new(this.cast());
        // The dictionary object type is cached to avoid dynamically parsing it each time
        let cache: Ptr = ffi::as_i_script_engine_get_user_data(
            *this.add(C_SCRIPT_DICTIONARY_ENGINE).cast::<Ptr>(),
            1003u64,
        );
        // Notify the garbage collector of this object
        ffi::as_i_script_engine_notify_garbage_collector_of_new_object(
            *this.add(C_SCRIPT_DICTIONARY_ENGINE).cast::<Ptr>(),
            this,
            *cache.add(S_DICTIONARY_CACHE_DICT_TYPE).cast::<Ptr>(),
        );
    }
}

// CScriptDictionary::CScriptDictionary
pub(crate) unsafe extern "C" fn initialize_c_script_dictionary_c_script_dictionary_2(
    this: Ptr,
    buffer: Ptr,
) {
    unsafe {
        this.cast::<*const ()>().write(VIRTUALS);
        // This constructor will always be called from a script
        // so we can get the engine from the active context
        let ctx: Ptr = ffi::as_get_active_context();
        ffi::c_script_dictionary_init(this, ffi::as_i_script_context_get_engine(ctx));
        ffi::lich_dictionary_list(&mut *this.cast(), buffer);
    }
}

// CScriptDictionary::~CScriptDictionary
pub(crate) unsafe extern "C" fn destroy_c_script_dictionary_c_script_dictionary(this: Ptr) {
    unsafe {
        // Delete all keys and values
        ffi::lich_dictionary_drop(&mut *this.cast());
    }
}

// CScriptDictionary::AddRef
pub(crate) unsafe extern "C" fn c_script_dictionary_add_ref(this: Ptr) {
    unsafe {
        // We need to clear the GC flag
        *this.add(C_SCRIPT_DICTIONARY_GC_FLAG).cast::<bool>() = false;
        ffi::as_atomic_inc(this.add(C_SCRIPT_DICTIONARY_REF_COUNT));
    }
}

// CScriptDictionary::Release
pub(crate) unsafe extern "C" fn c_script_dictionary_release(this: Ptr) {
    unsafe {
        // We need to clear the GC flag
        *this.add(C_SCRIPT_DICTIONARY_GC_FLAG).cast::<bool>() = false;
        if ffi::as_atomic_dec(this.add(C_SCRIPT_DICTIONARY_REF_COUNT)) == 0i32 {
            ffi::c_script_dictionary_c_script_dictionary(this);
            ffi::as_free_mem(this);
        }
    }
}

// CScriptDictionary::GetRefCount
pub(crate) unsafe extern "C" fn c_script_dictionary_get_ref_count(this: Ptr) -> i32 {
    unsafe { *this.add(C_SCRIPT_DICTIONARY_REF_COUNT).cast::<i32>() }
}

// CScriptDictionary::SetGCFlag
pub(crate) unsafe extern "C" fn c_script_dictionary_set_gc_flag(this: Ptr) {
    unsafe {
        *this.add(C_SCRIPT_DICTIONARY_GC_FLAG).cast::<bool>() = true;
    }
}

// CScriptDictionary::GetGCFlag
pub(crate) unsafe extern "C" fn c_script_dictionary_get_gc_flag(this: Ptr) -> bool {
    unsafe { *this.add(C_SCRIPT_DICTIONARY_GC_FLAG).cast::<bool>() }
}

// ScriptDictionaryFactory_Generic
pub(crate) unsafe extern "C" fn script_dictionary_factory_generic(gen_value: Ptr) {
    unsafe {
        *ffi::as_i_script_generic_get_address_of_return_location(gen_value).cast::<Ptr>() =
            ffi::c_script_dictionary_create(ffi::as_i_script_generic_get_engine(gen_value));
    }
}

// ScriptDictionaryListFactory_Generic
pub(crate) unsafe extern "C" fn script_dictionary_list_factory_generic(gen_value: Ptr) {
    unsafe {
        let buffer: Ptr = ffi::as_i_script_generic_get_arg_address(gen_value, 0i32 as u32);
        *ffi::as_i_script_generic_get_address_of_return_location(gen_value).cast::<Ptr>() =
            ffi::c_script_dictionary_create_2(buffer);
    }
}

// ScriptDictionaryAddRef_Generic
pub(crate) unsafe extern "C" fn script_dictionary_add_ref_generic(gen_value: Ptr) {
    unsafe {
        let dict: Ptr = ffi::as_i_script_generic_get_object(gen_value);
        ffi::c_script_dictionary_add_ref(dict);
    }
}

// ScriptDictionaryRelease_Generic
pub(crate) unsafe extern "C" fn script_dictionary_release_generic(gen_value: Ptr) {
    unsafe {
        let dict: Ptr = ffi::as_i_script_generic_get_object(gen_value);
        ffi::c_script_dictionary_release(dict);
    }
}

// ScriptDictionaryAssign_Generic
pub(crate) unsafe extern "C" fn script_dictionary_assign_generic(gen_value: Ptr) {
    unsafe {
        let dict: Ptr = ffi::as_i_script_generic_get_object(gen_value);
        let other: Ptr =
            *(ffi::as_i_script_generic_get_address_of_arg(gen_value, 0i32 as u32)).cast::<Ptr>();
        ffi::c_script_dictionary_assign(dict.cast(), other.cast());
        *ffi::as_i_script_generic_get_address_of_return_location(gen_value).cast::<Ptr>() = dict;
    }
}

// ScriptDictionarySet_Generic
pub(crate) unsafe extern "C" fn script_dictionary_set_generic(gen_value: Ptr) {
    unsafe {
        let dict: Ptr = ffi::as_i_script_generic_get_object(gen_value);
        let key_value: Ptr =
            *(ffi::as_i_script_generic_get_address_of_arg(gen_value, 0i32 as u32)).cast::<Ptr>();
        let ref_value: Ptr =
            *(ffi::as_i_script_generic_get_address_of_arg(gen_value, 1i32 as u32)).cast::<Ptr>();
        let type_id: i32 = ffi::as_i_script_generic_get_arg_type_id(gen_value, 1i32 as u32);
        ffi::c_script_dictionary_set(&mut *dict.cast(), &*key_value.cast(), ref_value, type_id);
    }
}

// ScriptDictionarySetInt_Generic
pub(crate) unsafe extern "C" fn script_dictionary_set_int_generic(gen_value: Ptr) {
    unsafe {
        let dict: Ptr = ffi::as_i_script_generic_get_object(gen_value);
        let key_value: Ptr =
            *(ffi::as_i_script_generic_get_address_of_arg(gen_value, 0i32 as u32)).cast::<Ptr>();
        let ref_value: Ptr =
            *(ffi::as_i_script_generic_get_address_of_arg(gen_value, 1i32 as u32)).cast::<Ptr>();
        ffi::c_script_dictionary_set_2(&mut *dict.cast(), &*key_value.cast(), ref_value);
    }
}

// ScriptDictionarySetFlt_Generic
pub(crate) unsafe extern "C" fn script_dictionary_set_flt_generic(gen_value: Ptr) {
    unsafe {
        let dict: Ptr = ffi::as_i_script_generic_get_object(gen_value);
        let key_value: Ptr =
            *(ffi::as_i_script_generic_get_address_of_arg(gen_value, 0i32 as u32)).cast::<Ptr>();
        let ref_value: Ptr =
            *(ffi::as_i_script_generic_get_address_of_arg(gen_value, 1i32 as u32)).cast::<Ptr>();
        ffi::c_script_dictionary_set_3(&mut *dict.cast(), &*key_value.cast(), ref_value);
    }
}

// ScriptDictionaryGet_Generic
pub(crate) unsafe extern "C" fn script_dictionary_get_generic(gen_value: Ptr) {
    unsafe {
        let dict: Ptr = ffi::as_i_script_generic_get_object(gen_value);
        let key_value: Ptr =
            *(ffi::as_i_script_generic_get_address_of_arg(gen_value, 0i32 as u32)).cast::<Ptr>();
        let ref_value: Ptr =
            *(ffi::as_i_script_generic_get_address_of_arg(gen_value, 1i32 as u32)).cast::<Ptr>();
        let type_id: i32 = ffi::as_i_script_generic_get_arg_type_id(gen_value, 1i32 as u32);
        *ffi::as_i_script_generic_get_address_of_return_location(gen_value).cast::<bool>() =
            ffi::c_script_dictionary_get(&*dict.cast(), &*key_value.cast(), ref_value, type_id);
    }
}

// ScriptDictionaryGetInt_Generic
pub(crate) unsafe extern "C" fn script_dictionary_get_int_generic(gen_value: Ptr) {
    unsafe {
        let dict: Ptr = ffi::as_i_script_generic_get_object(gen_value);
        let key_value: Ptr =
            *(ffi::as_i_script_generic_get_address_of_arg(gen_value, 0i32 as u32)).cast::<Ptr>();
        let ref_value: Ptr =
            *(ffi::as_i_script_generic_get_address_of_arg(gen_value, 1i32 as u32)).cast::<Ptr>();
        *ffi::as_i_script_generic_get_address_of_return_location(gen_value).cast::<bool>() =
            ffi::c_script_dictionary_get_2(&*dict.cast(), &*key_value.cast(), ref_value);
    }
}

// ScriptDictionaryGetFlt_Generic
pub(crate) unsafe extern "C" fn script_dictionary_get_flt_generic(gen_value: Ptr) {
    unsafe {
        let dict: Ptr = ffi::as_i_script_generic_get_object(gen_value);
        let key_value: Ptr =
            *(ffi::as_i_script_generic_get_address_of_arg(gen_value, 0i32 as u32)).cast::<Ptr>();
        let ref_value: Ptr =
            *(ffi::as_i_script_generic_get_address_of_arg(gen_value, 1i32 as u32)).cast::<Ptr>();
        *ffi::as_i_script_generic_get_address_of_return_location(gen_value).cast::<bool>() =
            ffi::c_script_dictionary_get_3(&*dict.cast(), &*key_value.cast(), ref_value);
    }
}

// ScriptDictionaryExists_Generic
pub(crate) unsafe extern "C" fn script_dictionary_exists_generic(gen_value: Ptr) {
    unsafe {
        let dict: Ptr = ffi::as_i_script_generic_get_object(gen_value);
        let key_value: Ptr =
            *(ffi::as_i_script_generic_get_address_of_arg(gen_value, 0i32 as u32)).cast::<Ptr>();
        let ret: bool = ffi::c_script_dictionary_exists(&*dict.cast(), &*key_value.cast());
        *ffi::as_i_script_generic_get_address_of_return_location(gen_value).cast::<bool>() = ret;
    }
}

// ScriptDictionaryIsEmpty_Generic
pub(crate) unsafe extern "C" fn script_dictionary_is_empty_generic(gen_value: Ptr) {
    unsafe {
        let dict: Ptr = ffi::as_i_script_generic_get_object(gen_value);
        let ret: bool = ffi::c_script_dictionary_is_empty(&*dict.cast());
        *ffi::as_i_script_generic_get_address_of_return_location(gen_value).cast::<bool>() = ret;
    }
}

// ScriptDictionaryGetSize_Generic
pub(crate) unsafe extern "C" fn script_dictionary_get_size_generic(gen_value: Ptr) {
    unsafe {
        let dict: Ptr = ffi::as_i_script_generic_get_object(gen_value);
        let ret: u32 = ffi::c_script_dictionary_get_size(&*dict.cast());
        *ffi::as_i_script_generic_get_address_of_return_location(gen_value).cast::<u32>() = ret;
    }
}

// ScriptDictionaryDelete_Generic
pub(crate) unsafe extern "C" fn script_dictionary_delete_generic(gen_value: Ptr) {
    unsafe {
        let dict: Ptr = ffi::as_i_script_generic_get_object(gen_value);
        let key_value: Ptr =
            *(ffi::as_i_script_generic_get_address_of_arg(gen_value, 0i32 as u32)).cast::<Ptr>();
        *ffi::as_i_script_generic_get_address_of_return_location(gen_value).cast::<bool>() =
            ffi::c_script_dictionary_delete(&mut *dict.cast(), &*key_value.cast());
    }
}

// ScriptDictionaryDeleteAll_Generic
pub(crate) unsafe extern "C" fn script_dictionary_delete_all_generic(gen_value: Ptr) {
    unsafe {
        let dict: Ptr = ffi::as_i_script_generic_get_object(gen_value);
        ffi::c_script_dictionary_delete_all(&mut *dict.cast());
    }
}

// ScriptDictionaryGetRefCount_Generic
pub(crate) unsafe extern "C" fn script_dictionary_get_ref_count_generic(gen_value: Ptr) {
    unsafe {
        let self_value: Ptr = ffi::as_i_script_generic_get_object(gen_value);
        *ffi::as_i_script_generic_get_address_of_return_location(gen_value).cast::<i32>() =
            ffi::c_script_dictionary_get_ref_count(self_value);
    }
}

// ScriptDictionarySetGCFlag_Generic
pub(crate) unsafe extern "C" fn script_dictionary_set_gc_flag_generic(gen_value: Ptr) {
    unsafe {
        let self_value: Ptr = ffi::as_i_script_generic_get_object(gen_value);
        ffi::c_script_dictionary_set_gc_flag(self_value);
    }
}

// ScriptDictionaryGetGCFlag_Generic
pub(crate) unsafe extern "C" fn script_dictionary_get_gc_flag_generic(gen_value: Ptr) {
    unsafe {
        let self_value: Ptr = ffi::as_i_script_generic_get_object(gen_value);
        *ffi::as_i_script_generic_get_address_of_return_location(gen_value).cast::<bool>() =
            ffi::c_script_dictionary_get_gc_flag(self_value);
    }
}

// ScriptDictionaryEnumReferences_Generic
pub(crate) unsafe extern "C" fn script_dictionary_enum_references_generic(gen_value: Ptr) {
    unsafe {
        let self_value: Ptr = ffi::as_i_script_generic_get_object(gen_value);
        let engine: Ptr =
            *(ffi::as_i_script_generic_get_address_of_arg(gen_value, 0i32 as u32)).cast::<Ptr>();
        ffi::c_script_dictionary_enum_references(&*self_value.cast(), engine);
    }
}

// ScriptDictionaryReleaseAllReferences_Generic
pub(crate) unsafe extern "C" fn script_dictionary_release_all_references_generic(gen_value: Ptr) {
    unsafe {
        let self_value: Ptr = ffi::as_i_script_generic_get_object(gen_value);
        let engine: Ptr =
            *(ffi::as_i_script_generic_get_address_of_arg(gen_value, 0i32 as u32)).cast::<Ptr>();
        ffi::c_script_dictionary_release_all_references(&mut *self_value.cast(), engine);
    }
}

// CScriptDictionaryGetKeys_Generic
pub(crate) unsafe extern "C" fn c_script_dictionary_get_keys_generic(gen_value: Ptr) {
    unsafe {
        let self_value: Ptr = ffi::as_i_script_generic_get_object(gen_value);
        *ffi::as_i_script_generic_get_address_of_return_location(gen_value).cast::<Ptr>() =
            ffi::c_script_dictionary_get_keys(&*self_value.cast());
    }
}

// CScriptDictionary_opIndex_Generic
pub(crate) unsafe extern "C" fn c_script_dictionary_op_index_generic(gen_value: Ptr) {
    unsafe {
        let self_value: Ptr = ffi::as_i_script_generic_get_object(gen_value);
        let key_value: Ptr =
            *(ffi::as_i_script_generic_get_address_of_arg(gen_value, 0i32 as u32)).cast::<Ptr>();
        *ffi::as_i_script_generic_get_address_of_return_location(gen_value).cast::<Ptr>() =
            ffi::c_script_dictionary_at(&mut *self_value.cast(), &*key_value.cast()).cast();
    }
}

// CScriptDictionary_opIndex_const_Generic
pub(crate) unsafe extern "C" fn c_script_dictionary_op_index_const_generic(gen_value: Ptr) {
    unsafe {
        let self_value: Ptr = ffi::as_i_script_generic_get_object(gen_value);
        let key_value: Ptr =
            *(ffi::as_i_script_generic_get_address_of_arg(gen_value, 0i32 as u32)).cast::<Ptr>();
        *ffi::as_i_script_generic_get_address_of_return_location(gen_value).cast::<Ptr>() =
            ffi::c_script_dictionary_at_2(&*self_value.cast(), &*key_value.cast()).cast_mut().cast();
    }
}

// CScriptDictValue::CScriptDictValue
pub(crate) unsafe extern "C" fn initialize_c_script_dict_value_c_script_dict_value(this: Ptr) {
    unsafe {
        *this.add(0).add(M_VALUE_OBJ).cast::<Ptr>() = NULL;
        *this.add(C_SCRIPT_DICT_VALUE_M_TYPE_ID).cast::<i32>() = 0i32;
    }
}
pub(crate) unsafe extern "C" fn base_initialize_c_script_dict_value_c_script_dict_value(this: Ptr) {
    unsafe { initialize_c_script_dict_value_c_script_dict_value(this) }
}

// CScriptDictValue::CScriptDictValue
pub(crate) unsafe extern "C" fn initialize_c_script_dict_value_c_script_dict_value_2(
    this: Ptr,
    engine: Ptr,
    value: Ptr,
    type_id: i32,
) {
    unsafe {
        *this.add(0).add(M_VALUE_OBJ).cast::<Ptr>() = NULL;
        *this.add(C_SCRIPT_DICT_VALUE_M_TYPE_ID).cast::<i32>() = 0i32;
        ffi::c_script_dict_value_set(&mut *this.cast(), engine, value, type_id);
    }
}
pub(crate) unsafe extern "C" fn base_initialize_c_script_dict_value_c_script_dict_value_2(
    this: Ptr,
    engine: Ptr,
    value: Ptr,
    type_id: i32,
) {
    unsafe { initialize_c_script_dict_value_c_script_dict_value_2(this, engine, value, type_id) }
}

// CScriptDictValue::~CScriptDictValue
pub(crate) unsafe extern "C" fn destroy_c_script_dict_value_c_script_dict_value(_this: Ptr) {
    {
        {};
    }
}
pub(crate) unsafe extern "C" fn base_destroy_c_script_dict_value_c_script_dict_value(_this: Ptr) {
    unsafe { destroy_c_script_dict_value_c_script_dict_value(_this) }
}

// CScriptDictValue_Construct
pub(crate) unsafe extern "C" fn c_script_dict_value_construct(mem: Ptr) {
    unsafe {
        {
            let placement = mem;
            ffi::init_c_script_dict_value(placement);
            placement
        };
    }
}

// CScriptDictValue_Destruct
pub(crate) unsafe extern "C" fn c_script_dict_value_destruct(obj: Ptr) {
    unsafe {
        let ctx: Ptr = ffi::as_get_active_context();
        if !ctx.is_null() {
            let engine: Ptr = ffi::as_i_script_context_get_engine(ctx);
            ffi::c_script_dict_value_free_value(&mut *obj.cast(), engine);
        }
        ffi::c_script_dict_value_c_script_dict_value(obj);
    }
}

// CScriptDictValue_opAssign
pub(crate) unsafe extern "C" fn c_script_dict_value_op_assign(
    ref_value: Ptr,
    type_id: i32,
    obj: Ptr,
) -> Ptr {
    unsafe {
        let ctx: Ptr = ffi::as_get_active_context();
        if !ctx.is_null() {
            let engine: Ptr = ffi::as_i_script_context_get_engine(ctx);
            ffi::c_script_dict_value_set(&mut *obj.cast(), engine, ref_value, type_id);
        }
        obj
    }
}

// CScriptDictValue_opAssign
pub(crate) unsafe extern "C" fn c_script_dict_value_op_assign_2(other: Ptr, obj: Ptr) -> Ptr {
    unsafe {
        let ctx: Ptr = ffi::as_get_active_context();
        if !ctx.is_null() {
            let engine: Ptr = ffi::as_i_script_context_get_engine(ctx);
            ffi::c_script_dict_value_set_2(obj.cast(), engine, other.cast());
        }
        obj
    }
}

// CScriptDictValue_opAssign
pub(crate) unsafe extern "C" fn c_script_dict_value_op_assign_3(mut val: f64, obj: Ptr) -> Ptr {
    unsafe {
        ffi::c_script_dict_value_op_assign(
            (&raw mut val).cast::<u8>(),
            AS_TYPEID_DOUBLE as i32,
            obj,
        )
    }
}

// CScriptDictValue_opAssign
pub(crate) unsafe extern "C" fn c_script_dict_value_op_assign_4(mut val: i64, obj: Ptr) -> Ptr {
    unsafe {
        ffi::c_script_dict_value_op_assign((&raw mut val).cast::<u8>(), AS_TYPEID_INT64 as i32, obj)
    }
}

// CScriptDictValue_opCast
pub(crate) unsafe extern "C" fn c_script_dict_value_op_cast(
    ref_value: Ptr,
    type_id: i32,
    obj: Ptr,
) {
    unsafe {
        let ctx: Ptr = ffi::as_get_active_context();
        if !ctx.is_null() {
            let engine: Ptr = ffi::as_i_script_context_get_engine(ctx);
            ffi::c_script_dict_value_get(&*obj.cast(), engine, ref_value, type_id);
        }
    }
}

// CScriptDictValue_opConvInt
pub(crate) unsafe extern "C" fn c_script_dict_value_op_conv_int(obj: Ptr) -> i64 {
    unsafe {
        let mut value: i64 = 0i64;
        ffi::c_script_dict_value_op_cast(
            (&raw mut value).cast::<u8>(),
            AS_TYPEID_INT64 as i32,
            obj,
        );
        value
    }
}

// CScriptDictValue_opConvDouble
pub(crate) unsafe extern "C" fn c_script_dict_value_op_conv_double(obj: Ptr) -> f64 {
    unsafe {
        let mut value: f64 = 0.0f64;
        ffi::c_script_dict_value_op_cast(
            (&raw mut value).cast::<u8>(),
            AS_TYPEID_DOUBLE as i32,
            obj,
        );
        value
    }
}

// CScriptDictValue_opConvDouble_Generic
pub(crate) unsafe extern "C" fn c_script_dict_value_op_conv_double_generic(gen_value: Ptr) {
    unsafe {
        let self_value: Ptr = ffi::as_i_script_generic_get_object(gen_value);
        let mut value: f64 = 0.0f64;
        ffi::c_script_dict_value_get_2(
            &*self_value.cast(),
            ffi::as_i_script_generic_get_engine(gen_value),
            (&raw mut value).cast::<u8>(),
        );
        *ffi::as_i_script_generic_get_address_of_return_location(gen_value).cast::<f64>() = value;
    }
}

// CScriptDictValue_opConvInt_Generic
pub(crate) unsafe extern "C" fn c_script_dict_value_op_conv_int_generic(gen_value: Ptr) {
    unsafe {
        let self_value: Ptr = ffi::as_i_script_generic_get_object(gen_value);
        let mut value: i64 = 0i64;
        ffi::c_script_dict_value_get_3(
            &*self_value.cast(),
            ffi::as_i_script_generic_get_engine(gen_value),
            (&raw mut value).cast::<u8>(),
        );
        *ffi::as_i_script_generic_get_address_of_return_location(gen_value).cast::<i64>() = value;
    }
}

// CScriptDictValue_opCast_Generic
pub(crate) unsafe extern "C" fn c_script_dict_value_op_cast_generic(gen_value: Ptr) {
    unsafe {
        let self_value: Ptr = ffi::as_i_script_generic_get_object(gen_value);
        ffi::c_script_dict_value_get(
            &*self_value.cast(),
            ffi::as_i_script_generic_get_engine(gen_value),
            ffi::as_i_script_generic_get_arg_address(gen_value, 0i32 as u32),
            ffi::as_i_script_generic_get_arg_type_id(gen_value, 0i32 as u32),
        );
    }
}

// CScriptDictValue_opAssign_int64_Generic
pub(crate) unsafe extern "C" fn c_script_dict_value_op_assign_int64_generic(gen_value: Ptr) {
    unsafe {
        let self_value: Ptr = ffi::as_i_script_generic_get_object(gen_value);
        *ffi::as_i_script_generic_get_address_of_return_location(gen_value).cast::<Ptr>() =
            ffi::c_script_dict_value_op_assign_2(
                ffi::as_i_script_generic_get_arg_q_word(gen_value, 0i32 as u32) as i64,
                self_value,
            );
    }
}

// CScriptDictValue_opAssign_double_Generic
pub(crate) unsafe extern "C" fn c_script_dict_value_op_assign_double_generic(gen_value: Ptr) {
    unsafe {
        let self_value: Ptr = ffi::as_i_script_generic_get_object(gen_value);
        *ffi::as_i_script_generic_get_address_of_return_location(gen_value).cast::<Ptr>() =
            ffi::c_script_dict_value_op_assign_3(
                ffi::as_i_script_generic_get_arg_double(gen_value, 0i32 as u32),
                self_value,
            );
    }
}

// CScriptDictValue_opAssign_Generic
pub(crate) unsafe extern "C" fn c_script_dict_value_op_assign_generic(gen_value: Ptr) {
    unsafe {
        let self_value: Ptr = ffi::as_i_script_generic_get_object(gen_value);
        *ffi::as_i_script_generic_get_address_of_return_location(gen_value).cast::<Ptr>() =
            ffi::c_script_dict_value_op_assign(
                ffi::as_i_script_generic_get_arg_address(gen_value, 0i32 as u32),
                ffi::as_i_script_generic_get_arg_type_id(gen_value, 0i32 as u32),
                self_value,
            );
    }
}

// CScriptDictValue_opCopyAssign_Generic
pub(crate) unsafe extern "C" fn c_script_dict_value_op_copy_assign_generic(gen_value: Ptr) {
    unsafe {
        let self_value: Ptr = ffi::as_i_script_generic_get_object(gen_value);
        *ffi::as_i_script_generic_get_address_of_return_location(gen_value).cast::<Ptr>() =
            ffi::c_script_dict_value_op_assign_4(
                ffi::as_i_script_generic_get_arg_address(gen_value, 0i32 as u32),
                self_value,
            );
    }
}

// CScriptDictValue_Construct_Generic
pub(crate) unsafe extern "C" fn c_script_dict_value_construct_generic(gen_value: Ptr) {
    unsafe {
        let self_value: Ptr = ffi::as_i_script_generic_get_object(gen_value);
        ffi::c_script_dict_value_construct(self_value);
    }
}

// CScriptDictValue_Destruct_Generic
pub(crate) unsafe extern "C" fn c_script_dict_value_destruct_generic(gen_value: Ptr) {
    unsafe {
        let self_value: Ptr = ffi::as_i_script_generic_get_object(gen_value);
        ffi::c_script_dict_value_destruct(self_value);
    }
}

use crate::scripting::angelscript::callable::HostCall;
use std::ffi::CStr;

/// Both dispatch paths register exactly the same declarations in exactly
/// the same order. The VM assigns their numeric IDs as it visits this list.
struct Binding {
    declaration: &'static CStr,
    behaviour: Option<u32>,
    native: HostCall,
    generic: *const (),
}

unsafe fn register_type(
    engine: Ptr,
    generic: bool,
    name: &'static CStr,
    size: i32,
    flags: u32,
    methods: &[Binding],
) {
    unsafe {
        let class = c_text(name);
        let result = ffi::as_i_script_engine_register_object_type(engine, class, size, flags);
        debug_assert!(result >= 0, "could not register {name:?}");
        for method in methods {
            let call = if generic {
                HostCall::Generic(method.generic)
            } else {
                method.native
            };
            let result = call.register_direct(engine, name, method.declaration, method.behaviour);
            debug_assert!(result >= 0, "could not register {:?}", method.declaration);
        }
    }
}

pub(crate) unsafe extern "C" fn register_script_dictionary(engine: Ptr) {
    unsafe {
        let generic =
            !ffi::strstr(ffi::as_get_library_options(), c_text(c"AS_MAX_PORTABILITY")).is_null();
        if generic {
            ffi::as_i_script_engine_set_engine_user_data_cleanup_callback(
                engine,
                self::s_dictionary_cache_cleanup as *const () as Ptr,
                1003,
            );
        }
        register_type(
            engine,
            generic,
            c"dictionaryValue",
            16,
            AS_OBJ_VALUE | AS_OBJ_ASHANDLE | crate::scripting::angelscript::registration::CLASS_CDK,
            &[
                Binding {
                    declaration: c"void f()",
                    behaviour: Some(AS_BEHAVE_CONSTRUCT),
                    native: HostCall::ObjectLast(c_script_dict_value_construct as *const ()),
                    generic: c_script_dict_value_construct_generic as *const (),
                },
                Binding {
                    declaration: c"void f()",
                    behaviour: Some(AS_BEHAVE_DESTRUCT),
                    native: HostCall::ObjectLast(c_script_dict_value_destruct as *const ()),
                    generic: c_script_dict_value_destruct_generic as *const (),
                },
                Binding {
                    declaration: c"dictionaryValue &opAssign(const dictionaryValue &in)",
                    behaviour: None,
                    native: HostCall::ObjectLast(c_script_dict_value_op_assign_2 as *const ()),
                    generic: c_script_dict_value_op_copy_assign_generic as *const (),
                },
                Binding {
                    declaration: c"dictionaryValue &opHndlAssign(const ?&in)",
                    behaviour: None,
                    native: HostCall::ObjectLast(c_script_dict_value_op_assign as *const ()),
                    generic: c_script_dict_value_op_assign_generic as *const (),
                },
                Binding {
                    declaration: c"dictionaryValue &opAssign(const ?&in)",
                    behaviour: None,
                    native: HostCall::ObjectLast(c_script_dict_value_op_assign as *const ()),
                    generic: c_script_dict_value_op_assign_generic as *const (),
                },
                Binding {
                    declaration: c"dictionaryValue &opAssign(double)",
                    behaviour: None,
                    native: HostCall::ObjectLast(c_script_dict_value_op_assign_3 as *const ()),
                    generic: c_script_dict_value_op_assign_double_generic as *const (),
                },
                Binding {
                    declaration: c"dictionaryValue &opAssign(int64)",
                    behaviour: None,
                    native: HostCall::ObjectLast(c_script_dict_value_op_assign_4 as *const ()),
                    generic: c_script_dict_value_op_assign_int64_generic as *const (),
                },
                Binding {
                    declaration: c"void opCast(?&out)",
                    behaviour: None,
                    native: HostCall::ObjectLast(c_script_dict_value_op_cast as *const ()),
                    generic: c_script_dict_value_op_cast_generic as *const (),
                },
                Binding {
                    declaration: c"void opConv(?&out)",
                    behaviour: None,
                    native: HostCall::ObjectLast(c_script_dict_value_op_cast as *const ()),
                    generic: c_script_dict_value_op_cast_generic as *const (),
                },
                Binding {
                    declaration: c"int64 opConv()",
                    behaviour: None,
                    native: HostCall::ObjectLast(c_script_dict_value_op_conv_int as *const ()),
                    generic: c_script_dict_value_op_conv_int_generic as *const (),
                },
                Binding {
                    declaration: c"double opConv()",
                    behaviour: None,
                    native: HostCall::ObjectLast(c_script_dict_value_op_conv_double as *const ()),
                    generic: c_script_dict_value_op_conv_double_generic as *const (),
                },
            ],
        );
        // Both factories require the active engine and always use generic dispatch.
        register_type(
            engine,
            generic,
            c"dictionary",
            80,
            AS_OBJ_REF | AS_OBJ_GC,
            &[
                Binding {
                    declaration: c"dictionary@ f()",
                    behaviour: Some(AS_BEHAVE_FACTORY),
                    native: HostCall::Generic(script_dictionary_factory_generic as *const ()),
                    generic: script_dictionary_factory_generic as *const (),
                },
                Binding {
                    declaration: c"dictionary @f(int &in) {repeat {string, ?}}",
                    behaviour: Some(AS_BEHAVE_LIST_FACTORY),
                    native: HostCall::Generic(script_dictionary_list_factory_generic as *const ()),
                    generic: script_dictionary_list_factory_generic as *const (),
                },
                Binding {
                    declaration: c"void f()",
                    behaviour: Some(AS_BEHAVE_ADDREF),
                    native: HostCall::Method(c_script_dictionary_add_ref as *const ()),
                    generic: script_dictionary_add_ref_generic as *const (),
                },
                Binding {
                    declaration: c"void f()",
                    behaviour: Some(AS_BEHAVE_RELEASE),
                    native: HostCall::Method(c_script_dictionary_release as *const ()),
                    generic: script_dictionary_release_generic as *const (),
                },
                Binding {
                    declaration: c"dictionary &opAssign(const dictionary &in)",
                    behaviour: None,
                    native: HostCall::Method(ffi::c_script_dictionary_assign as *const ()),
                    generic: script_dictionary_assign_generic as *const (),
                },
                Binding {
                    declaration: c"void set(const string &in, const ?&in)",
                    behaviour: None,
                    native: HostCall::Method(ffi::c_script_dictionary_set as *const ()),
                    generic: script_dictionary_set_generic as *const (),
                },
                Binding {
                    declaration: c"bool get(const string &in, ?&out) const",
                    behaviour: None,
                    native: HostCall::Method(ffi::c_script_dictionary_get as *const ()),
                    generic: script_dictionary_get_generic as *const (),
                },
                Binding {
                    declaration: c"void set(const string &in, const int64&in)",
                    behaviour: None,
                    native: HostCall::Method(ffi::c_script_dictionary_set_2 as *const ()),
                    generic: script_dictionary_set_int_generic as *const (),
                },
                Binding {
                    declaration: c"bool get(const string &in, int64&out) const",
                    behaviour: None,
                    native: HostCall::Method(ffi::c_script_dictionary_get_2 as *const ()),
                    generic: script_dictionary_get_int_generic as *const (),
                },
                Binding {
                    declaration: c"void set(const string &in, const double&in)",
                    behaviour: None,
                    native: HostCall::Method(ffi::c_script_dictionary_set_3 as *const ()),
                    generic: script_dictionary_set_flt_generic as *const (),
                },
                Binding {
                    declaration: c"bool get(const string &in, double&out) const",
                    behaviour: None,
                    native: HostCall::Method(ffi::c_script_dictionary_get_3 as *const ()),
                    generic: script_dictionary_get_flt_generic as *const (),
                },
                Binding {
                    declaration: c"bool exists(const string &in) const",
                    behaviour: None,
                    native: HostCall::Method(ffi::c_script_dictionary_exists as *const ()),
                    generic: script_dictionary_exists_generic as *const (),
                },
                Binding {
                    declaration: c"bool isEmpty() const",
                    behaviour: None,
                    native: HostCall::Method(ffi::c_script_dictionary_is_empty as *const ()),
                    generic: script_dictionary_is_empty_generic as *const (),
                },
                Binding {
                    declaration: c"uint getSize() const",
                    behaviour: None,
                    native: HostCall::Method(ffi::c_script_dictionary_get_size as *const ()),
                    generic: script_dictionary_get_size_generic as *const (),
                },
                Binding {
                    declaration: c"bool delete(const string &in)",
                    behaviour: None,
                    native: HostCall::Method(ffi::c_script_dictionary_delete as *const ()),
                    generic: script_dictionary_delete_generic as *const (),
                },
                Binding {
                    declaration: c"void deleteAll()",
                    behaviour: None,
                    native: HostCall::Method(ffi::c_script_dictionary_delete_all as *const ()),
                    generic: script_dictionary_delete_all_generic as *const (),
                },
                Binding {
                    declaration: c"array<string> @getKeys() const",
                    behaviour: None,
                    native: HostCall::Method(ffi::c_script_dictionary_get_keys as *const ()),
                    generic: c_script_dictionary_get_keys_generic as *const (),
                },
                Binding {
                    declaration: c"dictionaryValue &opIndex(const string &in)",
                    behaviour: None,
                    native: HostCall::Method(ffi::c_script_dictionary_at as *const ()),
                    generic: c_script_dictionary_op_index_generic as *const (),
                },
                Binding {
                    declaration: c"const dictionaryValue &opIndex(const string &in) const",
                    behaviour: None,
                    native: HostCall::Method(ffi::c_script_dictionary_at_2 as *const ()),
                    generic: c_script_dictionary_op_index_const_generic as *const (),
                },
                Binding {
                    declaration: c"int f()",
                    behaviour: Some(AS_BEHAVE_GETREFCOUNT),
                    native: HostCall::Method(c_script_dictionary_get_ref_count as *const ()),
                    generic: script_dictionary_get_ref_count_generic as *const (),
                },
                Binding {
                    declaration: c"void f()",
                    behaviour: Some(AS_BEHAVE_SETGCFLAG),
                    native: HostCall::Method(c_script_dictionary_set_gc_flag as *const ()),
                    generic: script_dictionary_set_gc_flag_generic as *const (),
                },
                Binding {
                    declaration: c"bool f()",
                    behaviour: Some(AS_BEHAVE_GETGCFLAG),
                    native: HostCall::Method(c_script_dictionary_get_gc_flag as *const ()),
                    generic: script_dictionary_get_gc_flag_generic as *const (),
                },
                Binding {
                    declaration: c"void f(int&in)",
                    behaviour: Some(AS_BEHAVE_ENUMREFS),
                    native: HostCall::Method(ffi::c_script_dictionary_enum_references as *const ()),
                    generic: script_dictionary_enum_references_generic as *const (),
                },
                Binding {
                    declaration: c"void f(int&in)",
                    behaviour: Some(AS_BEHAVE_RELEASEREFS),
                    native: HostCall::Method(
                        ffi::c_script_dictionary_release_all_references as *const (),
                    ),
                    generic: script_dictionary_release_all_references_generic as *const (),
                },
            ],
        );
        ffi::s_dictionary_cache_setup(engine);
    }
}

// The SDK prefix is followed by the pointer to the Rust dictionary.
// Both factories allocate the whole object using the VM allocator.
crate::class::root_class!("17CScriptDictionary";destroy_c_script_dictionary_c_script_dictionary,delete);
unsafe extern "C" fn base_from_engine(p: Ptr, engine: Ptr) {
    unsafe { initialize_c_script_dictionary_c_script_dictionary(p, engine) }
}
unsafe extern "C" fn base_from_list(p: Ptr, data: Ptr) {
    unsafe { initialize_c_script_dictionary_c_script_dictionary_2(p, data) }
}
unsafe extern "C" fn destroy_base(p: Ptr) {
    unsafe { destroy_c_script_dictionary_c_script_dictionary(p) }
}
unsafe extern "C" fn delete(p: Ptr) {
    unsafe {
        destroy_c_script_dictionary_c_script_dictionary(p);
        ffi::as_free_mem(p);
    }
}
