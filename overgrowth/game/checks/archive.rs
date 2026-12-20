//! Use Minizip as an oracle for existing caches and a reader for Rust output.
#[path = "../src/internal/zip_util/archive.rs"]
mod archive;
use std::{
    ffi::{CStr, CString, c_char},
    fs,
    io::Read,
    path::Path,
    ptr::null_mut,
};
type P = *mut u8;
unsafe extern "C" {
    fn unzOpen64(path: *const c_char) -> P;
    fn unzGoToFirstFile(f: P) -> i32;
    fn unzGoToNextFile(f: P) -> i32;
    fn unzGetCurrentFileInfo64(
        f: P,
        info: P,
        name: P,
        n: u64,
        extra: P,
        m: u64,
        comment: P,
        size: u64,
    ) -> i32;
    fn unzOpenCurrentFile(f: P) -> i32;
    fn unzReadCurrentFile(f: P, data: P, n: u32) -> i32;
    fn unzCloseCurrentFile(f: P) -> i32;
    fn unzClose(f: P) -> i32;
}

fn verify(path: &Path, data: &archive::Archive<'_>, rewrite: bool) -> usize {
    let path = CString::new(path.as_os_str().as_encoded_bytes()).unwrap();
    let mut buf = vec![0; 65536];
    let mut sum = 0;
    unsafe {
        let file = unzOpen64(path.as_ptr());
        assert!(!file.is_null(), "{path:?}");
        assert_eq!(unzGoToFirstFile(file), 0);
        for member in &data.entries {
            assert_eq!(
                unzGetCurrentFileInfo64(
                    file,
                    null_mut(),
                    buf.as_mut_ptr(),
                    buf.len() as u64,
                    null_mut(),
                    0,
                    null_mut(),
                    0
                ),
                0
            );
            let name = CStr::from_ptr(buf.as_ptr().cast()).to_bytes();
            assert_eq!(name, member.name);
            let bytes = member
                .expand()
                .unwrap_or_else(|e| panic!("{path:?}, {name:?}: {e}"));
            assert_eq!(unzOpenCurrentFile(file), 0);
            let mut offset = 0;
            loop {
                let n = unzReadCurrentFile(file, buf.as_mut_ptr(), buf.len() as u32);
                assert!(n >= 0);
                if n == 0 {
                    break;
                }
                let n = n as usize;
                assert!(
                    bytes[offset..].starts_with(&buf[..n]),
                    "{path:?} at {offset}"
                );
                offset += n;
            }
            assert_eq!(offset, member.len);
            assert_eq!(unzCloseCurrentFile(file), 0);
            sum += offset;
            if rewrite {
                let new = archive::pack(None, member.name, &bytes).unwrap();
                let result = archive::Archive::read(&new).unwrap();
                assert_eq!(result.entries.len(), 1);
                assert_eq!(member.name, result.entries[0].name);
                assert!(result.entries[0].expand().unwrap() == bytes);
                fs::write("new.zip", &new).unwrap();
                assert_eq!(verify(Path::new("new.zip"), &result, false), offset);
            }
            let status = unzGoToNextFile(file);
            assert!(status == 0 || status == -100);
        }
        assert_eq!(unzGoToNextFile(file), -100);
        assert_eq!(unzClose(file), 0);
    }
    sum
}

fn main() {
    let (mut files, mut members, mut size) = (0, 0, 0usize);
    let mut list = String::new();
    std::io::stdin().read_to_string(&mut list).unwrap();
    for path in list.lines() {
        let bytes = fs::read(path).unwrap();
        let arc = archive::Archive::read(&bytes).unwrap_or_else(|err| panic!("{path}: {err}"));
        size += verify(Path::new(path), &arc, true);
        files += 1;
        members += arc.entries.len();
    }
    println!("{files} archives, {members} members, {size} bytes match in both directions");
}
