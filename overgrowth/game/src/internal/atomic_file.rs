//! Publish a complete cache entry in one rename. A worker which fails or
//! loses a race must leave both the last good file and other writers alone.
// SPDX-License-Identifier: Apache-2.0
#![forbid(unsafe_code)]
use std::{
    fs,
    io::{self, Write},
    path::Path,
    sync::atomic::{AtomicU64, Ordering},
};

pub(crate) fn publish(
    path: &Path,
    write: impl FnOnce(&mut io::BufWriter<fs::File>) -> io::Result<()>,
) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    static SERIAL: AtomicU64 = AtomicU64::new(0);
    let (part, file) = loop {
        let mut part = path.to_owned();
        part.as_mut_os_string().push(format!(
            ".{}.{}.part",
            std::process::id(),
            SERIAL.fetch_add(1, Ordering::Relaxed)
        ));
        match fs::File::create_new(&part) {
            Ok(file) => break (part, file),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    };
    let result = (|| {
        let mut output = io::BufWriter::new(file);
        write(&mut output)?;
        output.flush()?;
        drop(output);
        fs::rename(&part, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(&part);
    }
    result
}
