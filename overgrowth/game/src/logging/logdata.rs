//! Logging/logdata from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: logdata.cpp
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

use super::value::Message;
use crate::Ptr;
use std::sync::atomic::AtomicU32;
static LOG_MASK: AtomicU32 = AtomicU32::new(0);

const SPAM: u32 = 1u32;
const DEBUG: u32 = 2u32;
pub(crate) const INFO: u32 = 4u32;
pub(crate) const WARNING: u32 = 8u32;
const ERROR: u32 = 16u32;
const FATAL: u32 = 32u32;

use super::filehandler::Writer;
use lichenthrope_storage::OsStrExt;
use std::{
    collections::BTreeSet,
    ffi::OsStr,
    io::Write,
    path::Path,
    sync::{Mutex, MutexGuard, atomic::Ordering},
};

use super::{
    consolehandler,
    loghandler::{Entry, Handler},
    ramhandler::{Recent, Row},
};

struct Registry {
    console: u32,
    recent: Option<Handler<Recent>>,
    file: Option<Handler<Writer>>,
    muted: BTreeSet<Vec<u8>>,
}
impl Registry {
    const fn new() -> Self {
        Self {
            console: 0,
            recent: None,
            file: None,
            muted: BTreeSet::new(),
        }
    }
    fn mask(&self) -> u32 {
        self.console
            | self.recent.as_ref().map_or(0, |h| h.mask)
            | self.file.as_ref().map_or(0, |h| h.mask)
    }
    fn record(&mut self, entry: Entry<'_>) {
        if self.console & entry.severity != 0 {
            consolehandler::record(&entry);
        }
        if let Some(recent) = self.recent.as_mut().filter(|h| h.accepts(entry.severity)) {
            recent.target.push(&entry);
        }
        if let Some(file) = self.file.as_mut().filter(|h| h.accepts(entry.severity)) {
            file.target
                .record(entry.severity, entry.prefix, entry.message);
        }
    }

    fn mute(&mut self, category: &[u8], mute: bool) {
        if mute {
            self.muted.insert(category.to_vec());
        } else {
            self.muted.remove(category);
        }
    }
}

fn registry() -> MutexGuard<'static, Registry> {
    static STATE: Mutex<Registry> = Mutex::new(Registry::new());
    STATE.lock().unwrap_or_else(|err| err.into_inner())
}

fn update(change: impl FnOnce(&mut Registry)) {
    let mut handlers = registry();
    change(&mut handlers);
    LOG_MASK.store(handlers.mask(), Ordering::Relaxed);
}

/// Do not hold the registry mutex across ImGui, SDL, or an editor callback.
pub(crate) fn snapshot(visible: u32) -> Vec<std::sync::Arc<Row>> {
    registry()
        .recent
        .as_ref()
        .map_or_else(Vec::new, |h| h.target.snapshot(visible))
}

pub(crate) fn configure(mask: u32, in_game: bool) {
    update(|handlers| {
        handlers.console = mask;
        handlers.recent = in_game.then(|| Handler {
            mask,
            target: Recent::default(),
        });
    })
}
pub(crate) fn register_file(mask: u32, path: &[u8], retain: u64, limit: u64) {
    let path = Path::new(OsStr::from_bytes(path));
    match Writer::start(path, retain, limit) {
        Ok(file) => update(|h| h.file = Some(Handler { mask, target: file })),
        Err(e) => {
            let _ = writeln!(
                std::io::stderr(),
                "Cannot open log file {}: {e}",
                path.display()
            );
        }
    }
}
pub(crate) fn unregister_file() {
    update(|h| h.file = None);
}

fn prefix(severity: u32, channel: &[u8], filename: &[u8], line: i32) -> Vec<u8> {
    let code = match severity {
        SPAM => b's',
        DEBUG => b'd',
        INFO => b'i',
        WARNING => b'w',
        ERROR => b'e',
        FATAL => b'f',
        _ => b'u',
    };
    let mut bytes = Vec::with_capacity(96);
    bytes.extend_from_slice(&[b'[', code, b']', b'[']);
    bytes.resize(4 + 2usize.saturating_sub(channel.len()), b' ');
    bytes.extend_from_slice(channel);
    bytes.extend_from_slice(b"]:");
    if !filename.is_empty() {
        bytes.resize(bytes.len() + 15usize.saturating_sub(filename.len()), b' ');
        bytes.extend_from_slice(filename);
        bytes.push(b':');
    }
    if line > 0 {
        let _ = write!(bytes, "{line:>4}: ");
    }
    bytes.push(0);
    bytes
}

// A mode change can be followed by a long, quiet interval. Publish the
// completed transition after its Line has dropped, even if the usual
// timed flush will not run until the next message.
pub(crate) unsafe fn flush_transition() {
    unsafe { log_system_flush() }
}

// LogSystem::Flush
pub(crate) unsafe extern "C" fn log_system_flush() {
    let mut handlers = registry();
    if handlers.console != 0 {
        consolehandler::flush();
    }
    if let Some(file) = handlers.file.as_mut() {
        file.target.flush();
    }
}

/// A diagnostic is published once, when its expression or scope ends.
/// The channel and file are borrowed for that scope. No pinned stack
/// storage, saved pointer to the message, or global formatting lock.
pub(crate) struct Line<'a> {
    severity: u32,
    channel: &'a [u8],
    filename: &'a [u8],
    line: i32,
    message: Message,
}
impl<'a> Line<'a> {
    pub(crate) fn new(severity: u32, channel: &'a [u8], file: &'a [u8], line: i32) -> Self {
        let filename = file.rsplit(|&b| b == b'/').next().unwrap_or_default();
        Self {
            severity,
            channel: &channel[..channel.len().min(2)],
            filename: &filename[..filename.len().min(63)],
            line,
            message: Message::new(LOG_MASK.load(Ordering::Relaxed) & severity != 0),
        }
    }
}
impl std::ops::Deref for Line<'_> {
    type Target = Message;
    fn deref(&self) -> &Message {
        &self.message
    }
}
impl std::ops::DerefMut for Line<'_> {
    fn deref_mut(&mut self) -> &mut Message {
        &mut self.message
    }
}
impl Drop for Line<'_> {
    fn drop(&mut self) {
        record(
            self.severity,
            self.channel,
            self.filename,
            self.line,
            self.message.finish(),
        );
    }
}

/// Submit a complete, already formatted line. Do all formatting outside
/// the registry lock so formatting a value may itself issue a diagnostic.
pub(crate) fn record(severity: u32, channel: &[u8], filename: &[u8], line: i32, message: &[u8]) {
    if message.is_empty() || LOG_MASK.load(Ordering::Relaxed) & severity == 0 {
        return;
    }
    let mut handlers = registry();
    if handlers.muted.contains(channel) {
        return;
    }
    let label = prefix(severity, channel, filename, line);
    handlers.record(Entry {
        severity,
        line,
        file: filename,
        prefix: &label[..label.len() - 1],
        message,
    });
}

// Stopwatch output uses the shared information channel and its filters.
#[unsafe(no_mangle)]
unsafe extern "C" fn lich_host_timer(elapsed: u64, label: Ptr) {
    unsafe {
        Line::new(INFO, b"__", b"logdata.rs", line!() as i32)
            .number(elapsed)
            .bytes(b" ")
            .text(label)
            .newline();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn filters_remain_separate() {
        let mut registry = Registry::new();
        for channel in [b"UI", b"AS", b"GL", b"AS"] {
            registry.mute(channel, true);
        }
        registry.mute(b"AS", false);
        assert_eq!(
            registry.muted.into_iter().collect::<Vec<_>>(),
            [b"GL", b"UI"]
        );
    }
    #[test]
    fn reconfiguring_console_preserves_other_masks() {
        let mut registry = Registry::new();

        registry.console = 7;
        registry.recent = Some(Handler {
            mask: 8,
            target: Recent::default(),
        });
        assert_eq!(registry.mask(), 15);
        registry.console = 4;
        assert_eq!(registry.mask(), 12);
        registry.recent = None;
        assert_eq!(registry.mask(), 4);
        registry.console = 0;
        assert_eq!(registry.mask(), 0);
    }
    #[test]
    fn prefix_matches_logdata_fields() {
        assert_eq!(
            prefix(INFO, b"__", b"main.cpp", 3),
            b"[i][__]:       main.cpp:   3: \0"
        );
        assert_eq!(prefix(WARNING, b"a", b"", -1), b"[w][ a]:\0");
        assert_eq!(
            prefix(0, b"\xFF", b"0123456789012345", 65535),
            b"[u][ \xFF]:0123456789012345:65535: \0"
        );
    }
}
