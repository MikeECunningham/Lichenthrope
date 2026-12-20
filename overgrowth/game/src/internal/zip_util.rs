//! Internal/zip_util from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: zip_util.cpp
//      Developer: Wolfire Games LLC
//    Description:
//        License: Read below
//-----------------------------------------------------------------------------
//
//   Copyright 2022 Wolfire Games LLC
//
//   Licensed under the Apache License, Version 2.0 (the "License");
//   you may not use this file except in compliance with the License.
//   You may obtain a copy of the License at
//
//       http://www.apache.org/licenses/LICENSE-2.0
//
//   Unless required by applicable law or agreed to in writing, software
//   distributed under the License is distributed on an "AS IS" BASIS,
//   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
//   See the License for the specific language governing permissions and
//   limitations under the License.
//
//-----------------------------------------------------------------------------

#[rustfmt::skip]
#[path = "bindings/zip_util.rs"]
mod ffi;
use crate::{NULL, Ptr, array_element, c_text};
mod archive;

const EXPANDED_ZIP_FILE_BUF: usize = 0;
const EXPANDED_ZIP_FILE_FILENAME_BUF: usize = 8;
const EXPANDED_ZIP_FILE_ENTRIES: usize = 16;
const EXPANDED_ZIP_FILE_NUM_ENTRIES: usize = 24;
const EXPANDED_ZIP_ENTRY_FILENAME: usize = 0;
const EXPANDED_ZIP_ENTRY_DATA: usize = 8;
const EXPANDED_ZIP_ENTRY_SIZE: usize = 16;

// ExpandedZipFile::ExpandedZipFile
pub(crate) unsafe extern "C" fn initialize_expanded_zip_file_expanded_zip_file(this: Ptr) {
    unsafe {
        *this.add(EXPANDED_ZIP_FILE_BUF).cast::<Ptr>() = NULL;
        *this.add(EXPANDED_ZIP_FILE_FILENAME_BUF).cast::<Ptr>() = NULL;
        *this.add(EXPANDED_ZIP_FILE_ENTRIES).cast::<Ptr>() = NULL;
        *this.add(EXPANDED_ZIP_FILE_NUM_ENTRIES).cast::<u32>() = 0i64 as u32;
    }
}

// ExpandedZipFile::~ExpandedZipFile
pub(crate) unsafe extern "C" fn destroy_expanded_zip_file_expanded_zip_file(this: Ptr) {
    unsafe {
        expanded_zip_file_dispose(this);
    }
}

// ExpandedZipFile::Dispose
pub(crate) unsafe extern "C" fn expanded_zip_file_dispose(this: Ptr) {
    unsafe {
        ffi::og_free(*this.add(EXPANDED_ZIP_FILE_BUF).cast::<Ptr>());
        ffi::og_free(*this.add(EXPANDED_ZIP_FILE_FILENAME_BUF).cast::<Ptr>());
        ffi::og_free(*this.add(EXPANDED_ZIP_FILE_ENTRIES).cast::<Ptr>());
        initialize_expanded_zip_file_expanded_zip_file(this);
    }
}

// ExpandedZipFile::ResizeEntries
pub(crate) unsafe extern "C" fn expanded_zip_file_resize_entries(this: Ptr, num_entries: u32) {
    unsafe {
        *this.add(EXPANDED_ZIP_FILE_NUM_ENTRIES).cast::<u32>() = num_entries;
        ffi::og_free(*this.add(EXPANDED_ZIP_FILE_ENTRIES).cast::<Ptr>());
        *this.add(EXPANDED_ZIP_FILE_ENTRIES).cast::<Ptr>() = ffi::og_malloc(
            24u64.wrapping_mul(*this.add(EXPANDED_ZIP_FILE_NUM_ENTRIES).cast::<u32>() as u64),
            0i32 as u8,
        );
    }
}

// ExpandedZipFile::ResizeFilenameBuffer
pub(crate) unsafe extern "C" fn expanded_zip_file_resize_filename_buffer(
    this: Ptr,
    num_chars: u32,
) {
    unsafe {
        ffi::og_free(*this.add(EXPANDED_ZIP_FILE_FILENAME_BUF).cast::<Ptr>());
        *this.add(EXPANDED_ZIP_FILE_FILENAME_BUF).cast::<Ptr>() =
            ffi::og_malloc(num_chars as u64, 0i32 as u8);
    }
}

// ExpandedZipFile::ResizeDataBuffer
pub(crate) unsafe extern "C" fn expanded_zip_file_resize_data_buffer(this: Ptr, num_bytes: u32) {
    unsafe {
        ffi::og_free(*this.add(EXPANDED_ZIP_FILE_BUF).cast::<Ptr>());
        *this.add(EXPANDED_ZIP_FILE_BUF).cast::<Ptr>() =
            ffi::og_malloc(num_bytes as u64, 0i32 as u8);
    }
}

// ExpandedZipFile::SetFilename
pub(crate) unsafe extern "C" fn expanded_zip_file_set_filename(
    this: Ptr,
    offset: u32,
    data: Ptr,
    size: u32,
) {
    unsafe {
        ffi::memcpy(
            (*this.add(EXPANDED_ZIP_FILE_FILENAME_BUF).cast::<Ptr>())
                .wrapping_offset(offset as isize),
            data,
            size as u64,
        );
    }
}

// ExpandedZipFile::SetData
pub(crate) unsafe extern "C" fn expanded_zip_file_set_data(
    this: Ptr,
    offset: u32,
    data: Ptr,
    size: u32,
) {
    unsafe {
        ffi::memcpy(
            (*this.add(EXPANDED_ZIP_FILE_BUF).cast::<Ptr>()).wrapping_offset(offset as isize),
            data,
            size as u64,
        );
    }
}

// ExpandedZipFile::SetEntry
pub(crate) unsafe extern "C" fn expanded_zip_file_set_entry(
    this: Ptr,
    which: u32,
    file_name_offset: u32,
    data_offset: u32,
    size: u32,
) {
    unsafe {
        let entry: Ptr = array_element::<24>(
            *this.add(EXPANDED_ZIP_FILE_ENTRIES).cast::<Ptr>(),
            which as isize,
        );
        *entry.add(EXPANDED_ZIP_ENTRY_FILENAME).cast::<Ptr>() =
            (*this.add(EXPANDED_ZIP_FILE_FILENAME_BUF).cast::<Ptr>())
                .wrapping_offset(file_name_offset as isize);
        *entry.add(EXPANDED_ZIP_ENTRY_DATA).cast::<Ptr>() =
            (*this.add(EXPANDED_ZIP_FILE_BUF).cast::<Ptr>()).wrapping_offset(data_offset as isize);
        *entry.add(EXPANDED_ZIP_ENTRY_SIZE).cast::<u32>() = size;
    }
}

// ExpandedZipFile::GetEntry
pub(crate) unsafe extern "C" fn expanded_zip_file_get_entry(
    this: Ptr,
    which: u32,
    filename: Ptr,
    data: Ptr,
    size: Ptr,
) {
    unsafe {
        if which >= this.add(EXPANDED_ZIP_FILE_NUM_ENTRIES).cast::<u32>().read() {
            filename.cast::<Ptr>().write(NULL);
            data.cast::<Ptr>().write(NULL);
            size.cast::<u32>().write(0);
            return;
        }
        let entry: Ptr = array_element::<24>(
            *this.add(EXPANDED_ZIP_FILE_ENTRIES).cast::<Ptr>(),
            which as isize,
        );
        *filename.cast::<Ptr>() = *entry.add(EXPANDED_ZIP_ENTRY_FILENAME).cast::<Ptr>();
        *data.cast::<Ptr>() = *entry.add(EXPANDED_ZIP_ENTRY_DATA).cast::<Ptr>();
        *size.cast::<u32>() = *entry.add(EXPANDED_ZIP_ENTRY_SIZE).cast::<u32>();
    }
}

// Use a sibling temporary for overwrites and appends. A failed compression
// or write must not leave a previously usable navigation cache half written.
fn install(path: &std::path::Path, bytes: &[u8], overwrite: u32) -> std::io::Result<()> {
    use std::{fs, io::Write};
    if overwrite == 0 && path.try_exists()? {
        return Ok(());
    }
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(0);
    if path.file_name().is_none() {
        return Err(std::io::ErrorKind::InvalidInput.into());
    }
    let (temp, mut output) = loop {
        // Concurrent saves, stale files and recycled process IDs must never
        // lead us to truncate another writer's temporary file.
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let temp = path.with_file_name(format!(".lich-{}-{id}.zip-part", std::process::id()));
        if temp == path {
            continue;
        }
        match fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp)
        {
            Ok(file) => break (temp, file),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    };
    let result = (|| {
        output.write_all(bytes)?;
        output.flush()?;
        drop(output);
        if overwrite == 0 {
            // Create-only installs must not clobber a winner of the race.
            match fs::hard_link(&temp, path) {
                Ok(()) => {}
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(e) => return Err(e),
            }
            fs::remove_file(&temp)
        } else {
            fs::rename(&temp, path)
        }
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result
}

unsafe fn path<'a>(s: Ptr) -> &'a std::path::Path {
    use lichenthrope_storage::OsStrExt;
    std::path::Path::new(std::ffi::OsStr::from_bytes(unsafe {
        crate::text::bytes(s)
    }))
}

fn report(src: &std::path::Path, err: std::io::Error) {
    let message = format!("Cannot process archive {} ({err})", src.display());
    let text = std::ffi::CString::new(message.replace('\0', "?")).unwrap();
    unsafe {
        crate::internal::printing::fatal_s(
            c_text(c"ZIP error"),
            c_text(c"%s"),
            text.as_ptr().cast_mut().cast(),
        );
    }
}

fn pack_file(
    src: &std::path::Path,
    archive: &std::path::Path,
    name: &[u8],
    mode: u32,
) -> std::io::Result<()> {
    use std::fs;
    if mode == 0 && archive.try_exists()? {
        return Ok(());
    }
    // Appends are read-modify-write operations. Only serializing the
    // final rename would allow two workers to drop each other's entries.
    static APPENDING: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _append = (mode == 2).then(|| APPENDING.lock().unwrap_or_else(|p| p.into_inner()));
    let old = if mode == 2 && archive.try_exists()? {
        Some(fs::read(archive)?)
    } else {
        None
    };
    let packed = archive::pack(old.as_deref(), name, &fs::read(src)?)?;
    install(archive, &packed, mode)
}

pub(crate) unsafe extern "C" fn zip(src: Ptr, dst: Ptr, member: Ptr, overwrite: u32) {
    unsafe {
        let dst = path(dst);
        if let Err(e) = pack_file(path(src), dst, crate::text::bytes(member), overwrite) {
            report(dst, e);
        }
    }
}

// Expand the archive transactionally. A damaged second member leaves the
// caller's buffers untouched. Only the game ABI uses 32-bit aggregate offsets.
unsafe fn expand(out: Ptr, bytes: &[u8]) -> std::io::Result<()> {
    let parsed = archive::Archive::read(bytes)?;
    let invalid = || std::io::Error::from(std::io::ErrorKind::InvalidData);
    let mut contents = Vec::with_capacity(parsed.entries.len());
    let (mut names, mut size) = (0u32, 0u32);
    for entry in &parsed.entries {
        names = names
            .checked_add(entry.name.len() as u32 + 1)
            .ok_or_else(invalid)?;
        size = size
            .checked_add(u32::try_from(entry.len).map_err(|_| invalid())?)
            .ok_or_else(invalid)?;
        contents.push(entry.expand()?);
    }
    unsafe {
        expanded_zip_file_resize_entries(out, parsed.entries.len() as u32);
        expanded_zip_file_resize_filename_buffer(out, names.max(1));
        expanded_zip_file_resize_data_buffer(out, size.max(1));
        let (mut name_at, mut data_at) = (0u32, 0u32);
        let buf = out.add(EXPANDED_ZIP_FILE_FILENAME_BUF).cast::<Ptr>().read();
        for (i, (entry, content)) in parsed.entries.iter().zip(contents).enumerate() {
            expanded_zip_file_set_entry(out, i as u32, name_at, data_at, entry.len as u32);
            expanded_zip_file_set_filename(
                out,
                name_at,
                entry.name.as_ptr().cast_mut(),
                entry.name.len() as u32,
            );
            name_at += entry.name.len() as u32;
            buf.add(name_at as usize).write(0);
            name_at += 1;
            if !content.is_empty() {
                expanded_zip_file_set_data(
                    out,
                    data_at,
                    content.as_ptr().cast_mut(),
                    content.len() as u32,
                );
                data_at += content.len() as u32;
            }
        }
    }
    Ok(())
}

pub(crate) unsafe extern "C" fn un_zip(src: Ptr, expanded: Ptr) {
    unsafe {
        let src = path(src);
        if let Err(e) = std::fs::read(src).and_then(|raw| expand(expanded, &raw)) {
            report(src, e);
        }
    }
}

#[cfg(test)]
mod file_tests {
    use super::{archive::Archive, install, pack_file};
    use std::fs;

    #[test]
    fn simultaneous_create_and_append_keep_complete_members() {
        let dir = std::env::temp_dir().join(format!(
            "lich-zip-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&dir).unwrap();
        let source = dir.join("test");
        let dst = dir.join("test.zip");
        std::thread::scope(|s| {
            for index in 1..=8 {
                let source = &source;
                s.spawn(move || install(source, &[index; 1024], 0).unwrap());
            }
        });
        let original = fs::read(&source).unwrap();
        assert_eq!(original, vec![original[0]; 1024]);
        std::thread::scope(|s| {
            for index in 1..=8 {
                let (source, dst) = (&source, &dst);
                s.spawn(move || pack_file(source, dst, &[b'a' + index], 2).unwrap());
            }
        });
        let raw = fs::read(dst).unwrap();
        let archive = Archive::read(&raw).unwrap();
        let mut names = Vec::new();
        for entry in archive.entries {
            assert_eq!(entry.expand().unwrap(), original);
            names.push(entry.name[0]);
        }
        names.sort_unstable();
        assert_eq!(names, b"bcdefghi");
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 2);
        fs::remove_dir_all(dir).unwrap();
    }
}

pub(crate) fn pack_one(name: &[u8], data: &[u8]) -> std::io::Result<Vec<u8>> {
    archive::pack(None, name, data)
}
pub(crate) fn single(data: &[u8]) -> std::io::Result<Vec<u8>> {
    let archive = archive::Archive::read(data)?;
    match archive.entries.as_slice() {
        [entry] if (1..=512 * 1024 * 1024).contains(&entry.len) => entry.expand(),
        _ => Err(std::io::ErrorKind::InvalidData.into()),
    }
}
