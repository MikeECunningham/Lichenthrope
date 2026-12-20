//! Keep recovery and checkpoint files local to the profile. Never follow
//! a redirect in place of a journal or the per-installation device key.
#[cfg(unix)]
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt};
#[cfg(windows)]
use std::os::windows::{fs::OpenOptionsExt, io::AsRawHandle};
use std::{
    fs::{self, File, OpenOptions},
    io,
    path::Path,
};
#[cfg(windows)]
use windows_sys::Win32::Storage::FileSystem::*;

pub(super) fn create_private(path: &Path) -> io::Result<File> {
    let mut options = OpenOptions::new();
    #[cfg(unix)]
    options.mode(0o600);
    options.write(true).create_new(true).open(path)
}
pub(super) fn ensure_dir(path: &Path) -> io::Result<()> {
    let mut builder = fs::DirBuilder::new();
    #[cfg(unix)]
    builder.mode(0o700);
    builder.recursive(true).create(path)
}

#[cfg(windows)]
fn info(file: &File) -> io::Result<BY_HANDLE_FILE_INFORMATION> {
    let mut out = std::mem::MaybeUninit::uninit();
    // SAFETY: the handle stays open for the query. Only read the result on success.
    if unsafe { GetFileInformationByHandle(file.as_raw_handle(), out.as_mut_ptr()) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(unsafe { out.assume_init() })
}
pub(super) fn local_file(path: &Path, create: bool) -> io::Result<File> {
    let mut options = OpenOptions::new();
    #[cfg(unix)]
    options
        .mode(0o600)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    #[cfg(windows)]
    options.custom_flags(FILE_FLAG_OPEN_REPARSE_POINT);
    let file = options.read(true).write(create).create(create).open(path)?;
    let metadata = file.metadata()?;
    #[cfg(unix)]
    let regular = metadata.nlink() == 1;
    #[cfg(windows)]
    let regular = {
        let value = info(&file)?;
        value.nNumberOfLinks == 1 && value.dwFileAttributes & FILE_ATTRIBUTE_REPARSE_POINT == 0
    };
    if !regular || !metadata.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "unexpected recording file type",
        ));
    }
    Ok(file)
}
#[cfg(unix)]
pub(super) fn same_file(file: &File, path: &Path) -> io::Result<bool> {
    let open = file.metadata()?;
    let current = path.symlink_metadata()?;
    Ok(open.dev() == current.dev() && open.ino() == current.ino())
}
#[cfg(windows)]
pub(super) fn same_file(file: &File, path: &Path) -> io::Result<bool> {
    let a = info(file)?;
    // Publication creates a second hard link before discarding the part.
    // At cleanup we compare handle identities, without reading through links.
    let current = OpenOptions::new()
        .read(true)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)?;
    let b = info(&current)?;
    Ok(a.dwVolumeSerialNumber == b.dwVolumeSerialNumber
        && a.nFileIndexHigh == b.nFileIndexHigh
        && a.nFileIndexLow == b.nFileIndexLow)
}
/// Some Windows filesystems reject MoveFileEx when the viewer still has
/// the previous recording open. ReplaceFile can move the old version aside
/// and leave its existing handle readable. Never truncate the old recording.
#[cfg(windows)]
pub(super) fn replace_viewed(part: &Path, path: &Path) -> io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    fn wide(path: &Path) -> Vec<u16> {
        path.as_os_str().encode_wide().chain([0]).collect()
    }
    if !path.symlink_metadata()?.is_file() {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    // Create a private backup name without ever replacing a prior backup.
    let scratch = part.with_added_extension("replace");
    fs::create_dir(&scratch)?;
    let backup = scratch.join("previous.lct");
    // SAFETY: NUL-terminated paths live through the call. The replacement
    // was synced and closed by the writer. The last two fields are reserved.
    let result = unsafe {
        ReplaceFileW(
            wide(path).as_ptr(),
            wide(part).as_ptr(),
            wide(&backup).as_ptr(),
            0,
            std::ptr::null(),
            std::ptr::null(),
        )
    };
    if result == 0 {
        let err = io::Error::last_os_error();
        // A partial replacement can leave the prior file under its backup
        // name. Relink it only if no one has published a new file there.
        if fs::hard_link(&backup, path).is_ok() {
            let _ = fs::remove_file(&backup);
        }
        let _ = fs::remove_dir(&scratch);
        return Err(err);
    }
    let _ = fs::remove_file(backup);
    let _ = fs::remove_dir(scratch);
    Ok(())
}

pub(super) fn sync_dir(dir: &Path) -> io::Result<()> {
    // The file was flushed before rename. Only Unix allows an additional
    // fsync on a directory opened for reading.
    #[cfg(unix)]
    File::open(dir)?.sync_all()?;
    #[cfg(windows)]
    let _ = dir;
    Ok(())
}

#[cfg(windows)]
pub(super) trait JournalIo {
    fn write_all_at(&self, bytes: &[u8], at: u64) -> io::Result<()>;
    fn read_exact_at(&self, bytes: &mut [u8], at: u64) -> io::Result<()>;
}
#[cfg(windows)]
impl JournalIo for File {
    // Only the owner of the file lock reads or writes the two fixed slots.
    fn write_all_at(&self, bytes: &[u8], at: u64) -> io::Result<()> {
        use std::io::{Seek, SeekFrom, Write};
        let mut file = self;
        file.seek(SeekFrom::Start(at))?;
        file.write_all(bytes)
    }
    fn read_exact_at(&self, bytes: &mut [u8], at: u64) -> io::Result<()> {
        use std::io::{Read, Seek, SeekFrom};
        let mut file = self;
        file.seek(SeekFrom::Start(at))?;
        file.read_exact(bytes)
    }
}
