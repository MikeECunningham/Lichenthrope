// SPDX-License-Identifier: Apache-2.0
//! Windows host operations for the script and engine file APIs. The game
//! sees UTF-8 with slash separators. Rust and the CRT wide entry point handle
//! native paths, including Steam libraries outside Program Files.
use crate::{Ptr, Storage, sdk, text};
use lichenthrope_storage::OsStrExt;
use std::{
    ffi::{CStr, CString},
    fs,
    path::{Path, PathBuf},
};

pub(crate) unsafe fn path<'a>(p: Ptr) -> &'a Path {
    let bytes = unsafe { CStr::from_ptr(p.cast()) }.to_bytes();
    Path::new(std::ffi::OsStr::from_bytes(bytes))
}

pub(crate) use lichenthrope_storage::game_path;

pub(crate) unsafe fn fopen(name: Ptr, mode: Ptr) -> Ptr {
    use std::os::windows::ffi::OsStrExt as Wide;
    unsafe extern "C" {
        fn _wfopen(name: *const u16, mode: *const u16) -> Ptr;
    }
    let name: Vec<_> = unsafe { path(name) }
        .as_os_str()
        .encode_wide()
        .chain([0])
        .collect();
    let mode: Vec<_> = unsafe { CStr::from_ptr(mode.cast()) }
        .to_bytes()
        .iter()
        .map(|&b| b as u16)
        .chain([0])
        .collect();
    unsafe { _wfopen(name.as_ptr(), mode.as_ptr()) }
}

pub(crate) unsafe extern "C" fn working_dir(out: Ptr) {
    if let Ok(path) = std::env::current_dir() {
        let s = game_path(&path);
        unsafe {
            text::assign_n(out, s.as_ptr().cast_mut(), s.len() as u64);
        }
    }
}

pub(crate) unsafe extern "C" fn init_write_dir(out: Ptr, size: i32) -> i32 {
    let Some(dir) = std::env::var_os("LOCALAPPDATA") else {
        return -1;
    };
    let mut v = game_path(&PathBuf::from(dir).join("Lichenthrope")).into_bytes();
    v.extend_from_slice(b"/\0");
    if size <= 0 || v.len() > size as usize {
        return -1;
    }
    unsafe { std::ptr::copy_nonoverlapping(v.as_ptr(), out, v.len()) };
    0
}

// The Windows filesystem handles case folding during lookup.
pub(crate) unsafe extern "C" fn case_correct(output: Ptr, input: Ptr) -> Ptr {
    unsafe { text::copy(output, input) };
    output
}
pub(crate) unsafe extern "C" fn case_correct_2(_path: Ptr) {}

unsafe fn append(out: Ptr, name: &str) {
    let Ok(s) = CString::new(name) else { return };
    let tmp = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
    unsafe {
        let item = tmp.create(|dst| text::from_c(dst, s.as_ptr().cast_mut().cast()));
        sdk::vector_push_back_v4(out, item);
    }
}

fn entries(root: &Path) -> Vec<fs::DirEntry> {
    let mut items: Vec<_> = fs::read_dir(root).into_iter().flatten().flatten().collect();
    items.sort_by_key(|entry| entry.file_name());
    items
}

pub(crate) unsafe extern "C" fn get_subdirectories(base: Ptr, out: Ptr) -> Ptr {
    for item in entries(unsafe { path(base) }) {
        if item.path().is_dir() {
            unsafe { append(out, &game_path(&item.path())) }
        }
    }
    out
}

pub(crate) unsafe extern "C" fn get_deep_manifest(base: Ptr, prefix: Ptr, out: Ptr) -> Ptr {
    use std::os::windows::fs::MetadataExt;
    use windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_REPARSE_POINT;
    let mut pending = vec![(
        unsafe { path(base) }.to_owned(),
        unsafe { path(prefix) }.to_owned(),
    )];
    while let Some((dir, relative)) = pending.pop() {
        for item in entries(&dir) {
            let Ok(meta) = item.metadata() else { continue };
            if meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
                continue;
            }
            let name = relative.join(item.file_name());
            if meta.is_dir() {
                pending.push((item.path(), name));
            } else if meta.is_file() {
                unsafe { append(out, &game_path(&name)) };
            }
        }
    }
    out
}

pub(crate) unsafe extern "C" fn file_exist(p: Ptr) -> bool {
    unsafe { path(p) }.exists()
}
pub(crate) unsafe extern "C" fn is_file(p: Ptr) -> bool {
    unsafe { path(p) }.is_file()
}
pub(crate) unsafe extern "C" fn file_readable(p: Ptr) -> bool {
    let p = unsafe { path(p) };
    p.is_dir() || fs::File::open(p).is_ok()
}
pub(crate) use file_readable as check_file_access;
pub(crate) unsafe extern "C" fn are_same(a: Ptr, b: Ptr) -> bool {
    match unsafe { (path(a).canonicalize(), path(b).canonicalize()) } {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    }
}
pub(crate) unsafe extern "C" fn create_parent_dirs(p: Ptr) {
    let name = unsafe { path(p) };
    let path = if name.as_os_str().as_bytes().ends_with(b"/") {
        Some(name)
    } else {
        name.parent()
    };
    if let Some(parent) = path {
        let _ = fs::create_dir_all(parent);
    }
}
pub(crate) unsafe extern "C" fn os_movefile(a: Ptr, b: Ptr) -> i32 {
    if unsafe { fs::rename(path(a), path(b)) }.is_ok() {
        0
    } else {
        -1
    }
}
pub(crate) unsafe extern "C" fn os_copyfile(a: Ptr, b: Ptr) -> i32 {
    unsafe { fs::copy(path(a), path(b)) }.map_or(-1, |n| n.min(i32::MAX as u64) as i32)
}
pub(crate) unsafe extern "C" fn os_deletefile(p: Ptr) -> i32 {
    let path = unsafe { path(p) };
    let result = if path.is_dir() {
        fs::remove_dir(path)
    } else {
        fs::remove_file(path)
    };
    if result.is_ok() { 0 } else { -1 }
}
pub(crate) unsafe extern "C" fn os_createfile(p: Ptr) -> i32 {
    i32::from(fs::File::create(unsafe { path(p) }).is_err())
}
pub(crate) unsafe extern "C" fn os_fileexists(p: Ptr) -> i32 {
    if unsafe { file_exist(p) } { 0 } else { -1 }
}
