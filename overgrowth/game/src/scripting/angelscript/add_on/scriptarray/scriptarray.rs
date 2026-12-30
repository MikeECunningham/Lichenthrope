//! Rust port of the AngelScript 2.32 array add-on used by Overdone.
//! See the AngelScript license in the source SDK. Keep the class layout,
//! allocator hooks, GC observations and callback order visible to the VM.
//!
//! SAFETY: `This` always points to a live or constructing array. Active
//! elements belong to its buffer. SDK calls can run script, so we never
//! retain a Rust reference into the array across a call into the VM.
use crate::{NULL, Ptr, c_text, dispatch::script::*};
use std::{
    ffi::CStr,
    ptr,
    sync::atomic::{
        AtomicBool, AtomicI32, AtomicPtr,
        Ordering::{Acquire, Release, SeqCst},
    },
};

#[path = "buffer.rs"]
mod buffer;
#[path = "comparison.rs"]
mod comparison;
#[path = "registration.rs"]
pub(crate) mod registration;
use buffer::*;
pub(crate) use buffer::{at, len, push, resize};
use comparison::*;

const OBJECT: i32 = 0x1c00_0000;
const HANDLE: i32 = 0x4000_0000;
const READ_ONLY: i32 = 0x2000_0000;
const GC: u32 = 4;
const REF: u32 = 1;
const VALUE: u32 = 2;
const POD: u32 = 8;
const SCRIPT: u32 = 1 << 21;
const FINAL: u32 = 1 << 23;

type This = *mut Array;
type Allocate = unsafe extern "C" fn(u64) -> Ptr;
type Free = unsafe extern "C" fn(Ptr);
#[cfg(lich_addon_fixture)]
unsafe extern "C" {
    fn asGetActiveContext() -> Ptr;
    fn asGetLibraryOptions() -> Ptr;
    fn asAllocMem(size: u64) -> Ptr;
    fn asFreeMem(data: Ptr);
    fn asAcquireExclusiveLock();
    fn asReleaseExclusiveLock();
}
#[cfg(not(lich_addon_fixture))]
use lichenthrope_language::host::current as asGetActiveContext;
#[cfg(not(lich_addon_fixture))]
use lichenthrope_language::host::as_get_library_options as asGetLibraryOptions;
#[cfg(not(lich_addon_fixture))]
use lichenthrope_language::host::allocate as asAllocMem;
#[cfg(not(lich_addon_fixture))]
use lichenthrope_language::host::release as asFreeMem;
#[cfg(not(lich_addon_fixture))]
use lichenthrope_language::host::lock_writer as asAcquireExclusiveLock;
#[cfg(not(lich_addon_fixture))]
use lichenthrope_language::host::unlock_writer as asReleaseExclusiveLock;

#[repr(C)]
pub(crate) struct Array {
    vptr: Ptr,
    refs: AtomicI32,
    marked: AtomicBool,
    ty: Ptr,
    buffer: *mut Buffer,
    width: i32,
    id: i32,
}
const _: () = {
    assert!(size_of::<Array>() == 40 && align_of::<Array>() == 8);
    assert!(std::mem::offset_of!(Array, refs) == 8);
    assert!(std::mem::offset_of!(Array, marked) == 12);
    assert!(std::mem::offset_of!(Array, ty) == 16);
    assert!(std::mem::offset_of!(Array, buffer) == 24);
    assert!(std::mem::offset_of!(Array, width) == 32);
    assert!(std::mem::offset_of!(Array, id) == 36);
};

// The memory functions are configured before the first use of the
// add-on. As in the original SDK, the same pair must remain installed
// until every array (and every type cache) has been released.
static ALLOC: AtomicPtr<u8> = AtomicPtr::new(asAllocMem as Ptr);
static FREE: AtomicPtr<u8> = AtomicPtr::new(asFreeMem as Ptr);
#[cfg_attr(
    lich_addon_fixture,
    unsafe(export_name = "_ZN12CScriptArray18SetMemoryFunctionsEPFPvmEPFvS0_E")
)]
unsafe extern "C" fn memory(alloc: Allocate, free: Free) {
    ALLOC.store(alloc as Ptr, Release);
    FREE.store(free as Ptr, Release);
}
unsafe fn error(message: &CStr) {
    unsafe {
        let ctx = asGetActiveContext();
        if !ctx.is_null() {
            context_set_exception(ctx, message.as_ptr().cast_mut().cast());
        }
    }
}
unsafe fn alloc(n: usize) -> Ptr {
    unsafe {
        let result = std::mem::transmute::<Ptr, Allocate>(ALLOC.load(Acquire))(n as u64);
        if result.is_null() {
            error(c"Out of memory");
        }
        result
    }
}
unsafe fn free(p: Ptr) {
    unsafe { std::mem::transmute::<Ptr, Free>(FREE.load(Acquire))(p) }
}
unsafe fn initialize(a: This, ty: Ptr) {
    unsafe {
        a.write(Array {
            vptr: VIRTUALS.cast_mut().cast(),
            refs: AtomicI32::new(1),
            marked: AtomicBool::new(false),
            ty,
            buffer: ptr::null_mut(),
            width: 0,
            id: 0,
        });
        type_info_add_ref(ty);
        precache(a);
        (*a).width = if (*a).id & OBJECT != 0 {
            size_of::<Ptr>() as i32
        } else {
            engine_get_size_of_primitive_type(type_info_get_engine(ty), (*a).id)
        };
    }
}
unsafe fn register_gc(a: This) {
    unsafe {
        let ty = (*a).ty;
        if type_info_get_flags(ty) & GC != 0 {
            engine_notify_garbage_collector_of_new_object(type_info_get_engine(ty), a.cast(), ty);
        }
    }
}

unsafe extern "C" fn init(a: This, n: u32, ty: Ptr) {
    unsafe {
        initialize(a, ty);
        if allowed(a, n) {
            create_buffer(a, &raw mut (*a).buffer, n);
            register_gc(a);
        }
    }
}

unsafe extern "C" fn init_repeated(a: This, n: u32, value: Ptr, ty: Ptr) {
    unsafe {
        init(a, n, ty);
        for i in 0..len(a) {
            set(a, i, value);
        }
    }
}

#[cfg_attr(lich_addon_fixture, unsafe(export_name = "_ZN12CScriptArrayC1ERKS_"))]
unsafe extern "C" fn init_copy(a: This, other: This) {
    unsafe {
        initialize(a, (*other).ty);
        register_gc(a);
        create_buffer(a, &raw mut (*a).buffer, 0);
        assign(a, other);
    }
}
unsafe extern "C" fn init_list(a: This, ty: Ptr, list: Ptr) {
    unsafe {
        initialize(a, ty);
        let count = list.cast::<u32>().read_unaligned();
        if !allowed(a, count) {
            return;
        }
        let start = list.add(4);
        let object = (*a).id & OBJECT != 0;
        let sub = if object {
            type_info_get_sub_type(ty, 0)
        } else {
            NULL
        };
        let take = object && ((*a).id & HANDLE != 0 || type_info_get_flags(sub) & REF != 0);
        // Lists transfer ownership of handles and reference values to
        // the array. Value types arrive inline at a four-byte offset.
        let storage = allocate_buffer(a, count, count);
        (*a).buffer = storage;
        if storage.is_null() {
            return;
        }
        if take || !object {
            let bytes = count as usize * (*a).width as usize;
            ptr::copy_nonoverlapping(start, data(storage), bytes);
            if take {
                start.write_bytes(0, bytes);
            }
        } else {
            construct(a, storage, 0, count);
            let engine = type_info_get_engine(ty);
            let stride = type_info_get_size(sub) as usize;
            for i in 0..count {
                let dst = at(a, i);
                if dst.is_null() {
                    break;
                }
                engine_assign_script_object(engine, dst, start.add(i as usize * stride), sub);
            }
        }
        register_gc(a);
    }
}

unsafe extern "C" fn base_init(a: This, n: u32, ty: Ptr) {
    unsafe { init(a, n, ty) }
}
unsafe extern "C" fn base_repeated(a: This, n: u32, value: Ptr, ty: Ptr) {
    unsafe { init_repeated(a, n, value, ty) }
}
#[cfg_attr(lich_addon_fixture, unsafe(export_name = "_ZN12CScriptArrayC2ERKS_"))]
unsafe extern "C" fn base_copy(a: This, other: This) {
    unsafe { init_copy(a, other) }
}
unsafe extern "C" fn base_list(a: This, ty: Ptr, list: Ptr) {
    unsafe { init_list(a, ty, list) }
}

unsafe fn make(f: impl FnOnce(This)) -> This {
    let a = unsafe { alloc(size_of::<Array>()).cast::<Array>() };
    if !a.is_null() {
        f(a);
    }
    a
}
#[cfg_attr(
    lich_addon_fixture,
    unsafe(export_name = "_ZN12CScriptArray6CreateEP11asITypeInfo")
)]
pub(crate) unsafe extern "C" fn empty(ty: Ptr) -> This {
    unsafe { create(ty, 0) }
}
pub(crate) unsafe extern "C" fn create(ty: Ptr, n: u32) -> This {
    unsafe { make(|a| init(a, n, ty)) }
}
#[cfg_attr(
    lich_addon_fixture,
    unsafe(export_name = "_ZN12CScriptArray6CreateEP11asITypeInfojPv")
)]
unsafe extern "C" fn repeated(ty: Ptr, n: u32, value: Ptr) -> This {
    unsafe { make(|a| init_repeated(a, n, value, ty)) }
}
unsafe extern "C" fn list(ty: Ptr, values: Ptr) -> This {
    unsafe { make(|a| init_list(a, ty, values)) }
}

crate::class::root_class!("12CScriptArray";destroy,delete);
#[cfg_attr(lich_addon_fixture, unsafe(export_name = "_ZN12CScriptArrayD2Ev"))]
unsafe extern "C" fn destroy_base(a: This) {
    unsafe { destroy(a) }
}
#[cfg_attr(lich_addon_fixture, unsafe(export_name = "_ZN12CScriptArrayD0Ev"))]
unsafe extern "C" fn delete(a: This) {
    unsafe {
        destroy(a);
        free(a.cast());
    }
}
#[cfg_attr(lich_addon_fixture, unsafe(export_name = "_ZN12CScriptArrayD1Ev"))]
unsafe extern "C" fn destroy(a: This) {
    unsafe {
        let b = (*a).buffer;
        if !b.is_null() {
            delete_buffer(a, b);
            (*a).buffer = ptr::null_mut();
        }
        if !(*a).ty.is_null() {
            type_info_release((*a).ty);
        }
    }
}
#[cfg_attr(
    lich_addon_fixture,
    unsafe(export_name = "_ZNK12CScriptArray6AddRefEv")
)]
pub(crate) unsafe extern "C" fn retain(a: This) {
    unsafe {
        (*a).marked.store(false, SeqCst);
        (*a).refs.fetch_add(1, SeqCst);
    }
}
#[cfg_attr(
    lich_addon_fixture,
    unsafe(export_name = "_ZNK12CScriptArray7ReleaseEv")
)]
pub(crate) unsafe extern "C" fn release(a: This) {
    unsafe {
        (*a).marked.store(false, SeqCst);
        if (*a).refs.fetch_sub(1, SeqCst) == 1 {
            delete(a);
        }
    }
}
#[cfg_attr(
    lich_addon_fixture,
    unsafe(export_name = "_ZN12CScriptArray11GetRefCountEv")
)]
unsafe extern "C" fn references(a: This) -> i32 {
    unsafe { (*a).refs.load(SeqCst) }
}
#[cfg_attr(
    lich_addon_fixture,
    unsafe(export_name = "_ZN12CScriptArray7SetFlagEv")
)]
unsafe extern "C" fn mark(a: This) {
    unsafe { (*a).marked.store(true, SeqCst) }
}
#[cfg_attr(
    lich_addon_fixture,
    unsafe(export_name = "_ZN12CScriptArray7GetFlagEv")
)]
unsafe extern "C" fn marked(a: This) -> bool {
    unsafe { (*a).marked.load(SeqCst) }
}
#[cfg_attr(
    lich_addon_fixture,
    unsafe(export_name = "_ZNK12CScriptArray18GetArrayObjectTypeEv")
)]
unsafe extern "C" fn array_type(a: This) -> Ptr {
    unsafe { (*a).ty }
}
#[cfg_attr(
    lich_addon_fixture,
    unsafe(export_name = "_ZNK12CScriptArray14GetArrayTypeIdEv")
)]
unsafe extern "C" fn type_id(a: This) -> i32 {
    unsafe { type_info_get_type_id((*a).ty) }
}
#[cfg_attr(
    lich_addon_fixture,
    unsafe(export_name = "_ZNK12CScriptArray16GetElementTypeIdEv")
)]
pub(crate) unsafe extern "C" fn element_id(a: This) -> i32 {
    unsafe { (*a).id }
}

/// Only primitives have packed storage. Even value objects are indirect.
/// The borrowed span expires with the next array mutation or VM call.
pub(crate) unsafe fn primitive_data(a: This, len: u32, width: u32) -> Ptr {
    unsafe {
        if width as i32 != (*a).width || (*a).id & OBJECT != 0 || buffer::len(a) != len {
            return NULL;
        }
        buffer::raw(a)
    }
}

/// Arrays of value objects have one owning pointer per slot. Never expose
/// this representation for handles or packed primitive arrays.
pub(crate) unsafe fn value_cells(a: This, len: u32) -> Ptr {
    unsafe {
        if (*a).id & OBJECT == 0
            || (*a).id & HANDLE != 0
            || (*a).width != size_of::<Ptr>() as i32
            || buffer::len(a) != len
        {
            return NULL;
        }
        buffer::raw(a)
    }
}

#[path = "handles.rs"]
pub(crate) mod handles;
