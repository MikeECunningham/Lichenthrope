//! Logging/consolehandler from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: consolehandler.cpp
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

use super::loghandler::Entry;
use std::io::{self, IsTerminal, Write};
use std::sync::LazyLock;

// Classic Windows consoles print escape sequences literally. Leave the
// console mode owned by the launcher and keep redirected logs uncolored.
static COLOR: LazyLock<bool> = LazyLock::new(|| {
    io::stdout().is_terminal()
        && std::env::var_os("NO_COLOR").is_none()
        && (!cfg!(windows)
            || std::env::var_os("WT_SESSION").is_some()
            || std::env::var_os("ANSICON").is_some())
});

pub(super) fn record(entry: &Entry<'_>) {
    let mut out = io::stdout().lock();
    let color: &[u8] = match entry.severity {
        1 => b"\x1b[0m",
        4 => b"\x1b[32m",
        8 => b"\x1b[33m",
        16 | 32 => b"\x1b[31m",
        _ => b"",
    };
    // If a parent closes a pipe the game must still deliver warnings to
    // the log file and to the in-game console.
    let colored = *COLOR && !color.is_empty();
    if colored {
        let _ = out.write_all(color);
    }
    let _ = out.write_all(entry.prefix);
    let _ = out.write_all(entry.message);
    if colored {
        let _ = out.write_all(b"\x1b[0m");
    }
}

pub(super) fn flush() {
    let _ = io::stdout().flush();
    let _ = io::stderr().flush();
}
