// SPDX-License-Identifier: Apache-2.0
//! A lookup pins one coherent set of roots and owners. Asset workers never
//! borrow a table which a mod activation or priority change can move.
#![forbid(unsafe_code)]
use super::{FILES, K_DATA_PATHS, K_MOD_PATHS};
use std::{
    borrow::Cow,
    ffi::{CStr, CString},
    sync::{Arc, LazyLock, RwLock},
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Mount {
    pub(crate) path: CString,
    pub(super) id: i32,
    pub(super) cache: CString,
}

#[derive(Clone, Default)]
pub(crate) struct Mounts {
    pub(crate) data: Vec<Mount>,
    pub(crate) mods: Vec<Mount>,
}

static MOUNTS: LazyLock<RwLock<Arc<Mounts>>> = LazyLock::new(Default::default);

pub(crate) fn mounts() -> Arc<Mounts> {
    Arc::clone(&MOUNTS.read().unwrap())
}

pub(super) fn edit<T>(change: impl FnOnce(&mut Mounts) -> T) -> T {
    let mut published = MOUNTS.write().unwrap();
    let result = change(Arc::make_mut(&mut published));
    // No cache lock is held during a filesystem probe. Invalidate before
    // allowing a reader to acquire the next root set.
    FILES.invalidate();
    result
}

pub(super) fn sane(bytes: &[u8]) -> bool {
    !bytes.contains(&b'\\') && !bytes.windows(2).any(|s| s == b"//")
}

pub(super) fn slash(bytes: &mut [u8]) {
    for b in bytes {
        if *b == b'\\' {
            *b = b'/';
        }
    }
}

/// Convert native separators and collapse adjacent separators. Keep Unix
/// byte names intact, including non-UTF8 asset roots.
pub(super) fn sanitize(bytes: &[u8]) -> Cow<'_, [u8]> {
    if sane(bytes) {
        return Cow::Borrowed(bytes);
    }
    let mut path = Vec::with_capacity(bytes.len());
    for &b in bytes {
        let b = if b == b'\\' { b'/' } else { b };
        if b != b'/' || path.last() != Some(&b'/') {
            path.push(b);
        }
    }
    Cow::Owned(path)
}

pub(super) fn directory(path: &CStr) -> Option<CString> {
    let mut bytes = sanitize(path.to_bytes()).into_owned();
    if bytes.is_empty() {
        return None;
    }
    if !bytes.ends_with(b"/") {
        bytes.push(b'/');
    }
    if bytes.len() >= 2048 {
        return None;
    }
    CString::new(bytes).ok()
}

/// Platform setup chooses one write directory before any workers start.
/// The emergency log path must stay available without taking a lock.
pub(super) static WRITE: std::sync::OnceLock<CString> = std::sync::OnceLock::new();
pub(crate) fn write_dir() -> &'static CStr {
    WRITE.get().map_or(c"", |s| s.as_c_str())
}

pub(super) fn cache_dir(base: &CStr, name: &CStr) -> CString {
    let mut out = base.to_bytes().to_vec();
    out.extend_from_slice(b"ModsDataCache/");
    out.extend_from_slice(name.to_bytes());
    out.push(b'/');
    CString::new(out).expect("components were C strings")
}

impl Mounts {
    pub(super) fn register(&mut self, kind: u32, path: CString, id: i32, cache: CString) -> bool {
        let entries = match kind {
            K_DATA_PATHS => &mut self.data,
            K_MOD_PATHS => &mut self.mods,
            _ => return false,
        };
        if let Some(i) = entries.iter().position(|e| e.path == path) {
            entries.remove(i);
        }
        entries.push(Mount { path, id, cache });
        true
    }
    pub(super) fn remove(&mut self, flags: u32, path: &CStr) {
        if flags & K_DATA_PATHS != 0 {
            self.data.retain(|e| e.path.as_c_str() != path);
        }
        if flags & K_MOD_PATHS != 0 {
            self.mods.retain(|e| e.path.as_c_str() != path);
        }
    }
}

/// Test actual create access without truncating an existing user's file, or
/// overflowing the fixed buffer used by the old permission check.
pub(super) fn probe_write_dir(dir: &CStr) -> bool {
    use lichenthrope_storage::OsStrExt;
    use std::{
        ffi::OsStr,
        fs,
        io::ErrorKind,
        path::Path,
        sync::atomic::{AtomicU64, Ordering},
    };
    static SERIAL: AtomicU64 = AtomicU64::new(0);
    let bytes = sanitize(dir.to_bytes());
    if bytes.is_empty() {
        return false;
    }
    let dir = Path::new(OsStr::from_bytes(&bytes));
    for _ in 0..16 {
        let n = SERIAL.fetch_add(1, Ordering::Relaxed);
        let file = dir.join(format!(
            ".lichenthrope-write-{}-{n}.tmp",
            std::process::id()
        ));
        match fs::File::create_new(&file) {
            Ok(probe) => {
                drop(probe);
                return fs::remove_file(&file).is_ok();
            }
            Err(e) if e.kind() == ErrorKind::AlreadyExists => continue,
            Err(_) => return false,
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn separators_in_engine_text_may_follow_an_embedded_nul() {
        let mut name = *b"/a\\path\0b\\z//";
        slash(&mut name);
        assert_eq!(&name, b"/a/path\0b/z//");
        assert!(!sane(&name));
        assert!(sane(&sanitize(&name)));
    }

    #[test]
    fn write_probe_leaves_other_files_alone() {
        use lichenthrope_storage::OsStrExt;
        use std::fs;
        let dir =
            std::env::temp_dir().join(format!("lichenthrope-permissions-{}", std::process::id()));
        let path = CString::new(dir.as_os_str().as_bytes()).unwrap();
        fs::create_dir(&dir).unwrap();
        let old = dir.join("ogtestfile.tmp");
        fs::write(&old, b"keep").unwrap();
        assert!(probe_write_dir(&path));
        assert_eq!(fs::read(&old).unwrap(), b"keep");
        fs::remove_file(old).unwrap();
        fs::remove_dir(&dir).unwrap();
        assert!(!probe_write_dir(&path));
        assert!(!probe_write_dir(c""));
    }

    #[test]
    fn a_loading_worker_holds_the_previous_names_and_ids_until_done() {
        let mut registry = Arc::new(Mounts::default());
        let add = |state: &mut Arc<Mounts>, path: &CStr, id| {
            Arc::make_mut(state).register(
                K_MOD_PATHS,
                directory(path).unwrap(),
                id,
                cache_dir(c"/w/", path),
            );
        };
        add(&mut registry, c"one", 7);
        add(&mut registry, c"two", 11);
        let reading = registry.clone();
        add(&mut registry, c"one//", 19);
        let contents = |r: &Mounts| {
            r.mods
                .iter()
                .map(|m| (m.path.to_bytes().to_owned(), m.id))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            contents(&reading),
            [(b"one/".to_vec(), 7), (b"two/".to_vec(), 11)]
        );
        assert_eq!(
            contents(&registry),
            [(b"two/".to_vec(), 11), (b"one/".to_vec(), 19)]
        );
        Arc::make_mut(&mut registry).remove(K_MOD_PATHS, c"two/");
        assert_eq!(contents(&registry), [(b"one/".to_vec(), 19)]);
    }

    #[test]
    fn each_mod_carries_its_own_cache_path() {
        assert_eq!(
            cache_dir(c"/write/", c"example").as_bytes(),
            b"/write/ModsDataCache/example/"
        );
    }

    #[test]
    fn root_spelling_is_byte_exact_and_never_truncated() {
        assert_eq!(
            directory(c"/root//dir\\test\\").unwrap().to_bytes(),
            b"/root/dir/test/"
        );
        assert_eq!(directory(c"/\xff").unwrap().to_bytes(), b"/\xff/");
        assert!(directory(c"").is_none());
        assert!(directory(&CString::new(vec![b'x'; 2047]).unwrap()).is_none());
        assert!(matches!(sanitize(b"/root/dir"), Cow::Borrowed(_)));
    }
}
