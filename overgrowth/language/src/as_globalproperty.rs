//! Altered Rust implementation of AngelScript 2.32 as_globalproperty.cpp.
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
const AS_C_GLOBAL_PROPERTY_STORAGE: usize = 88;
const AS_C_GLOBAL_PROPERTY_MEMORY: usize = 80;
const AS_C_GLOBAL_PROPERTY_MEMORY_ALLOCATED: usize = 72;
const AS_C_GLOBAL_PROPERTY_REAL_ADDRESS: usize = 64;
const AS_C_GLOBAL_PROPERTY_INIT_FUNC: usize = 96;
const AS_C_GLOBAL_PROPERTY_ACCESS_MASK: usize = 104;
const AS_C_GLOBAL_PROPERTY_REF_COUNT: usize = 108;
const AS_C_GLOBAL_PROPERTY_TYPE: usize = 24;
mod ffi {
    use super::Ptr;
    unsafe extern "C" {}
}
// asCGlobalProperty::asCGlobalProperty
unsafe extern "C" fn initialize_as_c_global_property_as_c_global_property(this: Ptr) {
    unsafe {
        *this.add(AS_C_GLOBAL_PROPERTY_MEMORY).cast::<Ptr>() =
            this.add(AS_C_GLOBAL_PROPERTY_STORAGE);
        *this
            .add(AS_C_GLOBAL_PROPERTY_MEMORY_ALLOCATED)
            .cast::<bool>() = false;
        *this.add(AS_C_GLOBAL_PROPERTY_REAL_ADDRESS).cast::<Ptr>() = null_mut::<u8>();
        *this.add(AS_C_GLOBAL_PROPERTY_INIT_FUNC).cast::<Ptr>() = null_mut::<u8>();
        *this.add(AS_C_GLOBAL_PROPERTY_ACCESS_MASK).cast::<u32>() = 4294967295u32;
        super::as_atomic::set(this.add(AS_C_GLOBAL_PROPERTY_REF_COUNT), (1i32 as u32));
    }
}

// asCGlobalProperty::~asCGlobalProperty
unsafe extern "C" fn destroy_as_c_global_property_as_c_global_property(this: Ptr) {
    unsafe {
        if (*this
            .add(AS_C_GLOBAL_PROPERTY_MEMORY_ALLOCATED)
            .cast::<bool>())
        {
            as_memory::release(*this.add(AS_C_GLOBAL_PROPERTY_MEMORY).cast::<Ptr>());
        }
        if (!(*this.add(AS_C_GLOBAL_PROPERTY_INIT_FUNC).cast::<Ptr>()).is_null()) {
            super::as_scriptfunction::as_c_script_function_release_internal(
                *this.add(AS_C_GLOBAL_PROPERTY_INIT_FUNC).cast::<Ptr>(),
            );
        }
    }
}

// asCGlobalProperty::AddRef
#[unsafe(export_name = "_ZN17asCGlobalProperty6AddRefEv")]
pub(crate) unsafe extern "C" fn as_c_global_property_add_ref(this: Ptr) {
    unsafe {
        super::as_atomic::increment(this.add(AS_C_GLOBAL_PROPERTY_REF_COUNT));
    }
}

// asCGlobalProperty::Release
#[unsafe(export_name = "_ZN17asCGlobalProperty7ReleaseEv")]
pub(crate) unsafe extern "C" fn as_c_global_property_release(this: Ptr) {
    unsafe {
        if (super::as_atomic::decrement(this.add(AS_C_GLOBAL_PROPERTY_REF_COUNT)) == (0i32 as u32))
        {
            let mut tmp: Ptr = this;
            super::as_globalproperty::dispose_as_c_global_property(this);
            as_memory::release(tmp);
        }
    }
}

// asCGlobalProperty::DestroyInternal
#[unsafe(export_name = "_ZN17asCGlobalProperty15DestroyInternalEv")]
pub(crate) unsafe extern "C" fn as_c_global_property_destroy_internal(this: Ptr) {
    unsafe {
        if (!(*this.add(AS_C_GLOBAL_PROPERTY_INIT_FUNC).cast::<Ptr>()).is_null()) {
            super::as_scriptfunction::as_c_script_function_release_internal(
                *this.add(AS_C_GLOBAL_PROPERTY_INIT_FUNC).cast::<Ptr>(),
            );
            *this.add(AS_C_GLOBAL_PROPERTY_INIT_FUNC).cast::<Ptr>() = null_mut::<u8>();
        }
    }
}

// asCGlobalProperty::GetAddressOfValue
#[unsafe(export_name = "_ZN17asCGlobalProperty17GetAddressOfValueEv")]
pub(crate) unsafe extern "C" fn as_c_global_property_get_address_of_value(this: Ptr) -> Ptr {
    unsafe { *this.add(AS_C_GLOBAL_PROPERTY_MEMORY).cast::<Ptr>() }
}

// asCGlobalProperty::AllocateMemory

// The global property structure is responsible for allocating the storage
// method for script declared variables. Each allocation is independent of
// other global properties, so that variables can be added and removed at
// any time.
#[unsafe(export_name = "_ZN17asCGlobalProperty14AllocateMemoryEv")]
pub(crate) unsafe extern "C" fn as_c_global_property_allocate_memory(this: Ptr) {
    unsafe {
        if (super::as_datatype::as_c_data_type_get_size_on_stack_d_words(
            this.add(AS_C_GLOBAL_PROPERTY_TYPE),
        ) > 2i32)
        {
            *this.add(AS_C_GLOBAL_PROPERTY_MEMORY).cast::<Ptr>() =
                as_memory::allocate(4u64.wrapping_mul(
                    (super::as_datatype::as_c_data_type_get_size_on_stack_d_words(
                        this.add(AS_C_GLOBAL_PROPERTY_TYPE),
                    ) as u64),
                ));
            *this
                .add(AS_C_GLOBAL_PROPERTY_MEMORY_ALLOCATED)
                .cast::<bool>() = true;
        }
    }
}

// asCGlobalProperty::SetRegisteredAddress
#[unsafe(export_name = "_ZN17asCGlobalProperty20SetRegisteredAddressEPv")]
pub(crate) unsafe extern "C" fn as_c_global_property_set_registered_address(this: Ptr, mut p: Ptr) {
    unsafe {
        *this.add(AS_C_GLOBAL_PROPERTY_REAL_ADDRESS).cast::<Ptr>() = p;
        if ((super::as_datatype::as_c_data_type_is_object(this.add(AS_C_GLOBAL_PROPERTY_TYPE))
            && !(super::as_datatype::reference(this.add(AS_C_GLOBAL_PROPERTY_TYPE))))
            && !(super::as_datatype::object_handle(this.add(AS_C_GLOBAL_PROPERTY_TYPE))))
        {
            // The global property is a pointer to a pointer
            *this.add(AS_C_GLOBAL_PROPERTY_MEMORY).cast::<Ptr>() =
                this.add(AS_C_GLOBAL_PROPERTY_REAL_ADDRESS);
        } else {
            *this.add(AS_C_GLOBAL_PROPERTY_MEMORY).cast::<Ptr>() = p;
        }
    }
}

// asCGlobalProperty::GetRegisteredAddress
#[unsafe(export_name = "_ZNK17asCGlobalProperty20GetRegisteredAddressEv")]
pub(crate) unsafe extern "C" fn as_c_global_property_get_registered_address(this: Ptr) -> Ptr {
    unsafe { *this.add(AS_C_GLOBAL_PROPERTY_REAL_ADDRESS).cast::<Ptr>() }
}

// asCGlobalProperty::SetInitFunc
#[unsafe(export_name = "_ZN17asCGlobalProperty11SetInitFuncEP17asCScriptFunction")]
pub(crate) unsafe extern "C" fn as_c_global_property_set_init_func(
    this: Ptr,
    mut in_init_func: Ptr,
) {
    unsafe {
        *this.add(AS_C_GLOBAL_PROPERTY_INIT_FUNC).cast::<Ptr>() = in_init_func;
        super::as_scriptfunction::as_c_script_function_add_ref_internal(
            *this.add(AS_C_GLOBAL_PROPERTY_INIT_FUNC).cast::<Ptr>(),
        );
    }
}

// asCGlobalProperty::GetInitFunc
#[unsafe(export_name = "_ZN17asCGlobalProperty11GetInitFuncEv")]
pub(crate) unsafe extern "C" fn as_c_global_property_get_init_func(this: Ptr) -> Ptr {
    unsafe { *this.add(AS_C_GLOBAL_PROPERTY_INIT_FUNC).cast::<Ptr>() }
}

// asCGlobalProperty member lifetime follows declaration order, reversed on destruction.
#[unsafe(export_name = "_ZN17asCGlobalPropertyC1Ev")]
pub(super) unsafe extern "C" fn construct_as_c_global_property(this: Ptr) {
    unsafe {
        super::as_string::init(this);
        super::as_datatype::init(this.add(24));
        super::as_atomic::initialize(this.add(108));
        initialize_as_c_global_property_as_c_global_property(this);
    }
}
#[unsafe(export_name = "_ZN17asCGlobalPropertyC2Ev")]
unsafe extern "C" fn base_construct_as_c_global_property(this: Ptr) {
    unsafe { construct_as_c_global_property(this) }
}

// asCGlobalProperty member lifetime follows declaration order, reversed on destruction.
#[unsafe(export_name = "_ZN17asCGlobalPropertyD1Ev")]
pub(super) unsafe extern "C" fn dispose_as_c_global_property(this: Ptr) {
    unsafe {
        destroy_as_c_global_property_as_c_global_property(this);
        super::as_datatype::destroy(this.add(24));
        super::as_string::destroy(this);
    }
}
#[unsafe(export_name = "_ZN17asCGlobalPropertyD2Ev")]
unsafe extern "C" fn base_dispose_as_c_global_property(this: Ptr) {
    unsafe { dispose_as_c_global_property(this) }
}
