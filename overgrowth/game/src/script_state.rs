//! The VM owns all names and addresses. These descriptors are transient,
//! valid only for the loaded script and on the engine thread. The script
//! engine and its context must remain alive throughout each inspection.
use std::ffi::{c_char, c_void};
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Kind {
    pub name: *const c_char,
    pub size: u32,
    pub script: bool,
    pub handle: bool,
    pub pod: bool,
    pub enumeration: bool,
}
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Value {
    pub cell: *mut c_void,
    pub name: *const c_char,
    pub kind: i32,
}
mod reflect;
#[cfg(not(test))]
pub(crate) use reflect::describe_draw;
pub use reflect::*;

/// Read a script texture by the manager's key rather than its address or
/// process-local ID. A cleared handle is distinct from a missing file.
///
/// # Safety
/// `object` is a live TextureAssetRef on the engine thread. The callback must
/// not change the handle or call into the asset manager while borrowing it.
pub unsafe fn with_texture_key<R>(
    object: *mut c_void,
    visit: impl FnOnce(Option<(&[u8], u32)>) -> R,
) -> R {
    unsafe {
        let asset = crate::asset::assetref::get(object.cast());
        if asset.is_null() {
            return visit(None);
        }
        crate::asset::assetmanager::index::key(asset, |bytes, flags| visit(Some((bytes, flags))))
    }
}

/// Rebind a texture after restoring a script. Keep the current reference
/// until the manager has successfully returned a replacement.
///
/// # Safety
/// `object` points to a constructed, writable TextureAssetRef in a running
/// engine. Call this on the engine thread outside an asset manager callback.
pub unsafe fn restore_texture(object: *mut c_void, desired: Option<(&[u8], u32)>) -> bool {
    use crate::{Storage, asset::assetref, scripting::angelscript::asfuncs, text};
    unsafe {
        if with_texture_key(object, |current| current == desired) {
            return true;
        }
        let Some((bytes, flags)) = desired else {
            assetref::clear(object.cast());
            return true;
        };
        if bytes.is_empty() || bytes.len() >= 2048 || bytes.contains(&0) {
            return false;
        }
        let path = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
        let name =
            path.create(|dst| text::from_bytes(dst, bytes.as_ptr().cast_mut(), bytes.len() as u64));
        let temporary = std::pin::pin!(Storage::<16>::new(Some(assetref::release)));
        let loaded = temporary.create(|dst| {
            asfuncs::as_load_texture(dst, name, flags);
        });
        if !assetref::valid(loaded) || !with_texture_key(loaded.cast(), |actual| actual == desired)
        {
            return false;
        }
        assetref::assign(object.cast(), loaded);
        true
    }
}
