// Copyright 2022 Wolfire Games LLC
// SPDX-License-Identifier: Apache-2.0
//! The requested path survives lookup, even when a mod supplies the file.
//! Keep filenames as bytes. Canonicalize only for an explicit absolute path.
use crate::{EngineText, Ptr};
use lichenthrope_storage::OsStrExt;
use std::ffi::OsStr;

pub(super) const CAP: usize = 2048;
#[derive(Clone)]
#[repr(C)]
pub struct AssetPath {
    pub(super) module: i32,
    original: [u8; CAP],
    pub(super) resolved: [u8; CAP],
    source: i32,
    valid: u8,
}
impl Default for AssetPath {
    fn default() -> Self {
        Self {
            module: -1,
            original: [0; CAP],
            resolved: [0; CAP],
            source: 0,
            valid: 0,
        }
    }
}
const _: () = {
    assert!(size_of::<AssetPath>() == 4108);
    assert!(std::mem::offset_of!(AssetPath, original) == 4);
    assert!(std::mem::offset_of!(AssetPath, resolved) == 2052);
    assert!(std::mem::offset_of!(AssetPath, source) == 4100);
    assert!(std::mem::offset_of!(AssetPath, valid) == 4104);
};
fn terminated(bytes: &[u8]) -> &[u8] {
    bytes.split(|c| *c == 0).next().unwrap_or_default()
}
impl AssetPath {
    /// Keep both names within the size of a Path, including its terminator.
    /// An invalid name must never resolve as its (possibly valid) prefix.
    pub(crate) fn resolve(
        requested: &std::ffi::CStr,
        lookup: impl FnOnce(&mut [u8], &mut i32, &mut i32) -> bool,
    ) -> Self {
        let mut path = Self::default();
        let Some(bytes) = path.original.get_mut(..requested.to_bytes_with_nul().len()) else {
            return path;
        };
        bytes.copy_from_slice(requested.to_bytes_with_nul());
        if lookup(&mut path.resolved, &mut path.source, &mut path.module)
            && path.resolved.contains(&0)
        {
            path.valid = 1;
        } else {
            path.resolved[0] = 0;
        }
        path
    }
    pub(crate) fn module_id(&self) -> i32 {
        self.module
    }
    pub fn resolved(&self) -> &[u8] {
        terminated(&self.resolved)
    }
    pub fn valid(&self) -> bool {
        self.valid != 0
    }
    pub(crate) fn requested(&self) -> &[u8] {
        terminated(&self.original)
    }
}
// AssetPath is initialized in caller-owned storage. The two paths are
// borrowed, NUL-terminated byte sequences with the lifetime of the asset.
pub(crate) unsafe fn new(out: Ptr) {
    unsafe { out.cast::<AssetPath>().write(AssetPath::default()) }
}

pub(crate) unsafe fn full(p: Ptr) -> Ptr {
    unsafe { (*p.cast::<AssetPath>()).resolved.as_ptr().cast_mut() }
}

pub(crate) unsafe fn original(p: Ptr) -> Ptr {
    unsafe { (*p.cast::<AssetPath>()).original.as_ptr().cast_mut() }
}

pub(crate) unsafe fn valid(p: Ptr) -> bool {
    unsafe { (&*p.cast::<AssetPath>()).valid() }
}

// The source kind and both byte paths define identity. A mod can be
// re-indexed on a subsequent load without changing that identity.
impl PartialEq for AssetPath {
    fn eq(&self, b: &Self) -> bool {
        let a = self;
        a.source == b.source
            && a.valid == b.valid
            && terminated(&a.original) == terminated(&b.original)
            && terminated(&a.resolved) == terminated(&b.resolved)
    }
}
impl Eq for AssetPath {}

// String return values are constructed at their final address. Short strings
// store a pointer to their own inline bytes.
unsafe fn put(out: Ptr, value: &[u8]) {
    unsafe {
        EngineText::create(out.cast(), value);
    }
}
pub(crate) unsafe extern "C" fn absolute_string(out: Ptr, path: Ptr) {
    let path = unsafe { &*path.cast::<AssetPath>() };
    let abs = std::fs::canonicalize(OsStr::from_bytes(path.resolved())).unwrap_or_default();
    // The engine normalizes separators and repeated slashes, which would
    // turn a Windows verbatim prefix into an invalid /?/C:/ asset name.
    #[cfg(windows)]
    unsafe {
        put(out, lichenthrope_storage::game_path(&abs).as_bytes())
    }
    #[cfg(unix)]
    unsafe {
        put(out, abs.as_os_str().as_bytes())
    }
}
pub(crate) unsafe extern "C" fn full_string(out: Ptr, path: Ptr) {
    unsafe { put(out, (&*path.cast::<AssetPath>()).resolved()) }
}
pub(crate) unsafe extern "C" fn requested_string(out: Ptr, path: Ptr) {
    unsafe { put(out, (&*path.cast::<AssetPath>()).requested()) }
}
pub(crate) unsafe extern "C" fn source(out: Ptr, path: Ptr) {
    unsafe {
        out.cast::<i32>().write((*path.cast::<AssetPath>()).module);
    }
}
pub(crate) unsafe extern "C" fn assign(dst: Ptr, path: Ptr) -> Ptr {
    // Both arrays and the module id are inline, including after a move.
    unsafe {
        std::ptr::copy(path.cast::<AssetPath>(), dst.cast::<AssetPath>(), 1);
    }
    dst
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn filename_limit_includes_nul_and_failed_lookups_return_no_alias() {
        use std::ffi::CString;
        let name = CString::new(vec![b'a'; CAP - 1]).unwrap();
        let result = AssetPath::resolve(&name, |out, kind, id| {
            *id = 2;
            *kind = 4;
            out[..3].copy_from_slice(b"mod");
            true
        });
        assert!(result.valid());
        assert_eq!(result.requested(), name.to_bytes());
        assert_eq!(result.resolved(), b"mod");
        assert_eq!((result.source, result.module), (4, 2));
        let name = CString::new(vec![b'a'; CAP]).unwrap();
        let invalid = AssetPath::resolve(&name, |_, _, _| panic!("oversize lookup"));
        assert!(!invalid.valid());
        let missing = AssetPath::resolve(c"title", |buf, _, _| {
            buf.fill(b'x');
            false
        });
        assert_eq!(missing.resolved(), b"");
        assert!(!missing.valid());
        assert_eq!(missing.requested(), b"title");
    }
    #[test]
    fn original_name_and_non_utf8_override_survive_copy() {
        let mut file = AssetPath {
            module: 27,
            source: 4,
            valid: 1,
            ..Default::default()
        };
        file.original[..4].copy_from_slice(b"orig");
        file.resolved[..9].copy_from_slice(b"mod/\xff.dat");
        let mut copy = AssetPath::default();
        unsafe {
            let dst = (&raw mut copy).cast();
            assign(dst, (&raw mut file).cast());
            assign(dst, dst);
        }
        assert!(file == copy && copy.valid());
        assert_eq!(copy.module, 27);
        assert_eq!(copy.requested(), b"orig");
        assert_eq!(copy.resolved(), b"mod/\xff.dat");
        assert_eq!(terminated(&[1; CAP]).len(), CAP);
    }
}
