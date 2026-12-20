//! Whole-file commits for the campaign, profiles and lobby libraries.
//! A published file is always a fully encoded, closed snapshot. A failed
//! rename must never remove the previous one, including on a full volume.
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

fn temporary(parent: &Path, index: u64) -> PathBuf {
    parent.join(format!(".lich-write-{}-{index}.tmp", std::process::id()))
}

fn store(path: &Path, write: impl FnOnce(&mut File) -> io::Result<()>) -> io::Result<()> {
    let parent = path.parent().ok_or(io::ErrorKind::InvalidInput)?;
    let parent = if parent.as_os_str().is_empty() {
        Path::new(".")
    } else {
        parent
    };
    fs::create_dir_all(parent)?;
    // Reserve a sibling without truncating the scratch file of another
    // instance, a concurrent write, or an interrupted run with a reused PID.
    let (tmp, mut file) = loop {
        let tmp = temporary(parent, NEXT.fetch_add(1, Ordering::Relaxed));
        if tmp.file_name() == path.file_name() {
            continue;
        }
        match File::create_new(&tmp) {
            Ok(file) => break (tmp, file),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    };
    let result = write(&mut file).and_then(|()| file.sync_all());
    drop(file);
    if let Err(e) = result.and_then(|()| fs::rename(&tmp, path)) {
        let _ = fs::remove_file(&tmp);
        return Err(e);
    }
    // A rename has already published the file. Some volume types do not
    // support syncing directories. Never roll back the in-memory copy here.
    #[cfg(unix)]
    if let Err(e) = File::open(parent).and_then(|dir| dir.sync_all()) {
        eprintln!("Could not sync save directory {} ({e})", parent.display());
    }
    Ok(())
}

/// Publish bytes in one rename. The caller updates its in-memory state only
/// once this succeeds.
pub fn replace(path: &Path, bytes: &[u8]) -> io::Result<()> {
    store(path, |file| file.write_all(bytes))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Barrier};
    struct Directory(PathBuf);
    impl Directory {
        fn new() -> Self {
            let path = std::env::temp_dir().join(format!(
                "lich-publish-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir(&path).unwrap();
            Self(path)
        }
    }
    impl Drop for Directory {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn failed_write_and_failed_publish_preserve_old_data() {
        let dir = Directory::new();
        let path = dir.0.join("archive");
        replace(&path, b"old").unwrap();
        let result = store(&path, |file| {
            file.write_all(b"partial")?;
            assert_eq!(fs::read(&path)?, b"old");
            Err(io::Error::other("simulated short write"))
        });
        assert!(result.is_err());
        assert_eq!(fs::read(&path).unwrap(), b"old");
        let blocked = dir.0.join("existing");
        fs::create_dir(&blocked).unwrap();
        fs::write(blocked.join("record"), b"keep").unwrap();
        assert!(replace(&blocked, b"new").is_err());
        assert_eq!(fs::read(blocked.join("record")).unwrap(), b"keep");
        assert_eq!(fs::read_dir(&dir.0).unwrap().count(), 2);
    }

    #[test]
    fn overlapping_writes_only_publish_whole_snapshots() {
        let dir = Directory::new();
        let path = dir.0.join("same");
        let marker = temporary(&dir.0, NEXT.load(Ordering::Relaxed));
        fs::write(&marker, b"interrupted").unwrap();
        replace(&path, b"before").unwrap();
        assert_eq!(fs::read(&marker).unwrap(), b"interrupted");
        let barrier = Arc::new(Barrier::new(4));
        std::thread::scope(|s| {
            for value in 0..4 {
                let barrier = barrier.clone();
                let path = &path;
                s.spawn(move || {
                    store(path, |out| {
                        out.write_all(&[value; 8192])?;
                        barrier.wait();
                        out.write_all(&[value; 8192])
                    })
                    .unwrap();
                    let read = fs::read(path).unwrap();
                    assert_eq!(read.len(), 16384);
                    assert!(read.iter().all(|&b| b == read[0]));
                });
            }
        });
        assert_eq!(fs::read_dir(dir.0.as_path()).unwrap().count(), 2);
    }
}
