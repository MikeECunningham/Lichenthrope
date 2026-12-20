// Copyright 2022 Wolfire Games LLC
// SPDX-License-Identifier: Apache-2.0
//! Unix paths preserve their byte representation. Script strings may have
//! embedded zeroes, while the paths passed to the filesystem are terminated.
#![forbid(unsafe_code)]
use lichenthrope_storage::OsStrExt;
use std::{
    ffi::OsStr,
    fs,
    io::{self, Write},
    path::Path,
};

pub(crate) fn terminated(bytes: &[u8]) -> &[u8] {
    bytes.split(|c| *c == 0).next().unwrap_or_default()
}

fn suffix<'a>(abs: &'a [u8], requested: &[u8]) -> &'a [u8] {
    let n = requested.iter().filter(|&&c| c == b'/').count();
    abs.iter()
        .enumerate()
        .rev()
        .filter(|(_, x)| **x == b'/')
        .nth(n)
        .map_or(abs, |(i, _)| &abs[i + 1..])
}

pub(crate) fn correct(bytes: &[u8]) -> Vec<u8> {
    #[cfg(unix)]
    let requested = terminated(bytes);
    // Windows opens mixed-case paths directly. Canonicalization would
    // introduce a verbatim drive prefix into game-relative asset names.
    #[cfg(windows)]
    return bytes.to_vec();
    #[cfg(unix)]
    fs::canonicalize(OsStr::from_bytes(requested)).map_or_else(
        |_| bytes.to_vec(),
        |abs| suffix(abs.as_os_str().as_bytes(), requested).to_vec(),
    )
}

pub(crate) fn modified(path: &[u8]) -> io::Result<i64> {
    // The asset watchers use Unix seconds, including for symlink targets.
    let stamp = fs::metadata(OsStr::from_bytes(path))?.modified()?;
    Ok(match stamp.duration_since(std::time::UNIX_EPOCH) {
        Ok(dt) => dt.as_secs() as i64,
        Err(dt) => -(dt.duration().as_secs() as i64) - i64::from(dt.duration().subsec_nanos() != 0),
    })
}

pub(crate) fn read(name: &[u8]) -> io::Result<Vec<u8>> {
    let mut data = fs::read(OsStr::from_bytes(terminated(name)))?;
    // The original reader preserves a file consisting solely of zeroes.
    if let Some(end) = data.iter().rposition(|&x| x != 0) {
        data.truncate(end + 1);
    }
    Ok(data)
}

pub(crate) fn write(name: &[u8], data: &[u8]) -> io::Result<()> {
    let path = Path::new(OsStr::from_bytes(terminated(name)));
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, data)
}

/// The script FloatString function has a sign column, six decimal
/// places and a maximum output length. Negative widths keep all digits.
pub(crate) fn float_text(buf: &mut [u8; 64], value: f32, width: i32) -> &[u8] {
    // Even f32::MAX needs only 39 digits before the decimal point.
    let len = buf.len();
    let mut dst = &mut buf[..];
    if value >= 0.0 {
        dst.write_all(b" ").unwrap();
    }
    if value.is_nan() {
        if value.is_sign_negative() {
            dst.write_all(b"-").unwrap();
        }
        dst.write_all(b"nan").unwrap();
    } else {
        write!(dst, "{value:.6}").unwrap();
    }
    let size = (len - dst.len()).min(width as usize);
    &buf[..size]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn paths_keep_the_requested_depth() {
        assert_eq!(
            suffix(b"/home/dev/assets/A.bmp", b"assets/A.bmp"),
            b"assets/A.bmp"
        );
        assert_eq!(suffix(b"/root/path", b"/root/path"), b"/root/path");
        assert_eq!(terminated(b"a\0b"), b"a");
    }
    #[cfg(unix)]
    #[test]
    fn file_roundtrip_preserves_invalid_utf8_and_embedded_zeroes() {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let base = std::env::temp_dir().join(format!("lich-text-{}-{nonce}", std::process::id()));
        fs::create_dir(&base).unwrap();
        let path = base.join(OsStr::from_bytes(b"sub/\xff.data"));
        let name = path.as_os_str().as_bytes();
        write(name, b"foo\0bar\0\0").unwrap();
        assert_eq!(read(name).unwrap(), b"foo\0bar");
        assert!(modified(name).is_ok());
        write(name, b"\0\0").unwrap();
        assert_eq!(read(name).unwrap(), b"\0\0");
        fs::remove_file(path).unwrap();
        fs::remove_dir(base.join("sub")).unwrap();
        fs::remove_dir(base).unwrap();
    }
    #[test]
    fn script_float_text_truncates_after_fixed_point_formatting() {
        let mut b = [0; 64];
        assert_eq!(float_text(&mut b, -0., -1), b" -0.000000");
        assert_eq!(float_text(&mut b, -1.2345, 4), b"-1.2");
        assert_eq!(float_text(&mut b, 1.9999999, 4), b" 2.0");
        assert_eq!(float_text(&mut b, f32::MAX, -1).len(), 47);
        assert_eq!(float_text(&mut b, f32::NAN, 99), b"nan");
        assert_eq!(float_text(&mut b, f32::INFINITY, 2), b" i");
    }
}
