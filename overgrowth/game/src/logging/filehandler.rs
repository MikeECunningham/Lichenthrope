//! Logging/filehandler from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: filehandler.cpp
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

use std::{
    fs::{self, File},
    io::{self, BufWriter, Read, Seek, SeekFrom, Write},
    path::Path,
    time::{Duration, Instant},
};

const STOP: &[u8] = b"STOPPED WRITING BECAUSE FILE REACHED MAX LIMIT\n";
const INTERVAL: Duration = Duration::from_millis(250);

/// Session boundaries are whole lines in the previous file. Only the last
/// `retain` bytes could qualify, so a large old log never needs two full passes.
fn history(path: &Path, retain: u64) -> io::Result<Vec<u8>> {
    if retain == 0 {
        return Ok(Vec::new());
    }
    let mut file = match File::open(path) {
        Ok(file) => file,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e),
    };
    let len = file.metadata()?.len();
    file.seek(SeekFrom::Start(len.saturating_sub(retain)))?;
    let mut bytes = Vec::new();
    file.take(retain).read_to_end(&mut bytes)?;
    // The old reader used the position just after the last newline.
    // Keep a short unterminated final line left by an interrupted write.
    let offset = if len < retain {
        0
    } else {
        bytes
            .windows(7)
            .position(|w| w == b"\nSTART\n")
            .map_or_else(
                || {
                    bytes
                        .iter()
                        .rposition(|&b| b == b'\n')
                        .map_or(bytes.len(), |i| i + 1)
                },
                |i| i + 1,
            )
    };
    let mut tail = Vec::with_capacity(bytes.len() - offset + 1);
    for line in bytes[offset..]
        .split(|&b| b == b'\n')
        .filter(|line| !line.is_empty())
    {
        tail.extend_from_slice(line);
        tail.push(b'\n');
    }
    Ok(tail)
}

/// Only an output device uses local wall time. No value read here goes
/// into a command, a snapshot, or the simulation clock.
fn timestamp(out: &mut impl Write) -> io::Result<()> {
    let mut tm = std::mem::MaybeUninit::uninit();
    let tm = unsafe {
        let now = libc::time(std::ptr::null_mut());
        if libc::localtime_r(&now, tm.as_mut_ptr()).is_null() {
            return out.write_all(b"0000/00/00 00:00:00 ");
        }
        tm.assume_init()
    };
    write!(
        out,
        "{:04}/{:02}/{:02} {:02}:{:02}:{:02} ",
        tm.tm_year + 1900,
        tm.tm_mon + 1,
        tm.tm_mday,
        tm.tm_hour,
        tm.tm_min,
        tm.tm_sec
    )
}

pub(super) struct Writer {
    out: Option<BufWriter<File>>,
    written: u64,
    limit: u64,
    flushed: Option<Instant>,
}

impl Writer {
    pub(super) fn start(path: &Path, retain: u64, limit: u64) -> io::Result<Self> {
        let mut retained = history(path, retain)?;
        retained.extend_from_slice(b"START\n");
        // Stage beside the log. On a full disk or a failed rename leave
        // the previous log intact. Never follow a stale .tmp symlink.
        let mut staging = path.as_os_str().to_owned();
        staging.push(format!(".{}.tmp", std::process::id()));
        let mut file = File::create_new(&staging)?;
        if let Err(e) = file
            .write_all(&retained)
            .and_then(|()| fs::rename(&staging, path))
        {
            let _ = fs::remove_file(staging);
            return Err(e);
        }
        Ok(Self {
            out: Some(BufWriter::new(file)),
            written: retained.len() as u64,
            limit,
            flushed: None,
        })
    }

    fn fail(&mut self, error: io::Error) {
        self.out = None;
        let _ = writeln!(io::stderr(), "Stopped writing the log file: {error}");
    }
    pub(super) fn flush(&mut self) {
        if let Some(out) = &mut self.out {
            if let Err(e) = out.flush() {
                self.fail(e);
            } else {
                self.flushed = Some(Instant::now());
            }
        }
    }

    pub(super) fn record(&mut self, severity: u32, prefix: &[u8], msg: &[u8]) {
        let Some(out) = &mut self.out else { return };
        if self.written > self.limit {
            let _ = out.write_all(STOP);
            self.out = None;
            let _ = writeln!(
                io::stderr(),
                "Shut down writing to log file because max file limit was reached."
            );
            return;
        }
        if let Err(e) = timestamp(out)
            .and_then(|()| out.write_all(prefix))
            .and_then(|()| out.write_all(msg))
        {
            self.fail(e);
            return;
        }
        self.written += 20 + (prefix.len() + msg.len()) as u64;
        if severity >= 8 || self.flushed.is_none_or(|t| t.elapsed() >= INTERVAL) {
            self.flush();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rotates_whole_sessions_and_flushes_warnings() {
        let path = std::env::temp_dir().join(format!("lich-log-{}.txt", std::process::id()));
        let previous = b"START\none\nSTART\n\ntwo\nSTART\nthree\n";
        File::create_new(&path)
            .unwrap()
            .write_all(previous)
            .unwrap();
        assert_eq!(history(&path, 23).unwrap(), b"START\nthree\n");
        let mut writer = Writer::start(&path, 24, 1000).unwrap();
        assert_eq!(
            fs::read(&path).unwrap(),
            b"START\ntwo\nSTART\nthree\nSTART\n"
        );
        writer.record(4, b"[i]", b"first\n");
        writer.record(4, b"[i]", b"second\n");
        writer.record(8, b"[w]", b"last\n");
        let bytes = fs::read(&path).unwrap();
        assert_eq!(bytes.len() as u64, writer.written);
        assert!(bytes.ends_with(b"[w]last\n"));
        drop(writer);
        let mut writer = Writer::start(&path, 0, 6).unwrap();
        writer.record(4, b"", b"last allowed\n");
        writer.record(4, b"", b"blocked\n");
        writer.record(8, b"", b"also blocked\n");
        assert!(
            fs::read(&path)
                .unwrap()
                .ends_with(&[b"last allowed\n".as_slice(), STOP].concat())
        );
        fs::remove_file(path).unwrap();
    }
}
