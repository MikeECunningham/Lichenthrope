//! In-place lifetime and synchronous steps for AssetLoaderBase.
use crate::{NULL, Ptr, c_text, text};
use std::{ffi::CStr, mem::MaybeUninit};

type Message = unsafe extern "C" fn(Ptr) -> Ptr;
pub(super) struct Kind {
    pub(super) name: &'static CStr,
    pub(super) load: unsafe extern "C" fn(Ptr, Ptr, u32) -> i32,
    pub(super) unload: unsafe extern "C" fn(Ptr),
    pub(super) report: unsafe fn(Ptr),
    pub(super) error: Message,
    pub(super) detail: Message,
}

// Inline SDK strings point into their own storage. Always initialize them
// in the final object. The virtual deleting destructor calls finish once.
type StringStorage = [MaybeUninit<u64>; 4];
#[repr(C)]
struct Loader {
    table: *const (),
    kind: &'static Kind,
    asset: Ptr,
    flags: u32,
    path: StringStorage,
    error: StringStorage,
    detail: StringStorage,
}
const _: () = assert!(size_of::<Loader>() == 128 && align_of::<Loader>() == 8);
const ASSET_PATH: usize = 16;
static SYNC_JOB: u32 = 2;

mod interface {
    crate::class::abstract_interface!("15AssetLoaderBase";
        initialize,load_steps,load_count,load,unload_steps,unload_count,unload,name,error,detail
    );
}

crate::class::derived_class!("N12lichenthrope11AssetLoaderE","15AssetLoaderBase";
    finish, delete, initialize, steps,count,load,steps,unload_count,unload,name,error,detail
);

pub(super) unsafe fn create(kind: &'static Kind) -> Ptr {
    unsafe {
        let dst =
            crate::view::allocations::new_scalar::<{ size_of::<Loader>() }>().cast::<Loader>();
        (&raw mut (*dst).table).write(VIRTUALS);
        (&raw mut (*dst).kind).write(kind);
        (&raw mut (*dst).asset).write(NULL);
        (&raw mut (*dst).flags).write(0);
        text::empty((&raw mut (*dst).path).cast());
        text::empty((&raw mut (*dst).error).cast());
        text::empty((&raw mut (*dst).detail).cast());
        dst.cast()
    }
}

unsafe extern "C" fn delete(dst: *mut Loader) {
    unsafe {
        finish(dst);
        crate::view::allocations::delete_scalar::<{ size_of::<Loader>() }>(dst.cast());
    }
}

unsafe extern "C" fn finish(dst: *mut Loader) {
    unsafe {
        text::destroy((&raw mut (*dst).detail).cast());
        text::destroy((&raw mut (*dst).error).cast());
        text::destroy((&raw mut (*dst).path).cast());
    }
}

unsafe extern "C" fn initialize(dst: *mut Loader, path: Ptr, flags: u32, asset: Ptr) {
    unsafe {
        (*dst).flags = flags;
        text::assign((&raw mut (*dst).path).cast(), path);
        (*dst).asset = asset;
    }
}
extern "C" fn steps(_: *const Loader) -> *const u32 {
    &SYNC_JOB
}
extern "C" fn unload_count(_: *const Loader) -> u32 {
    1
}
extern "C" fn count(_: *const Loader) -> i32 {
    1
}

unsafe extern "C" fn load(dst: *mut Loader, step: i32) -> i32 {
    if step != 0 {
        return 0;
    }
    unsafe {
        let kind = (*dst).kind;
        let asset = (*dst).asset;
        let path = (&raw mut (*dst).path).cast();
        // Load may recursively populate the manager. No manager borrows
        // or references into its reallocatable asset list survive the call.
        text::assign(asset.add(ASSET_PATH), path);
        let result = (kind.load)(asset, path, (*dst).flags);
        if result == 0 {
            (kind.report)(asset);
        } else {
            // A callback may reuse its buffer for the next message.
            let reason = |p: Ptr| if p.is_null() { c_text(c"") } else { p };
            text::assign_c((&raw mut (*dst).error).cast(), reason((kind.error)(asset)));
            text::assign_c(
                (&raw mut (*dst).detail).cast(),
                reason((kind.detail)(asset)),
            );
        }
        result
    }
}
unsafe extern "C" fn unload(dst: *mut Loader, step: i32) -> bool {
    if step != 0 {
        return false;
    }
    unsafe {
        let asset = (*dst).asset;
        text::assign(asset.add(ASSET_PATH), (&raw mut (*dst).path).cast());
        ((*dst).kind.unload)(asset);
    }
    true
}

unsafe extern "C" fn name(dst: *const Loader) -> Ptr {
    unsafe { c_text((*dst).kind.name) }
}

unsafe extern "C" fn error(dst: *mut Loader) -> Ptr {
    unsafe { (&raw mut (*dst).error).cast::<Ptr>().read() }
}
unsafe extern "C" fn detail(dst: *mut Loader) -> Ptr {
    unsafe { (&raw mut (*dst).detail).cast::<Ptr>().read() }
}
