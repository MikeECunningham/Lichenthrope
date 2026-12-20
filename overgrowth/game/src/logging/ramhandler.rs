//! Logging/ramhandler from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: ramhandler.cpp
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
use std::{collections::VecDeque, io::Write, sync::Arc};

const ROWS: usize = 256;
const BLOCKS: usize = 64;
const BLOCK_BYTES: usize = 2048;

/// The UI can display and copy a snapshot after dropping the registry lock.
/// Store the exact display string once. It may contain non-UTF8 file names.
pub(crate) struct Row {
    pub(crate) severity: u32,
    pub(crate) text: Box<[u8]>,
    blocks: usize,
}

#[derive(Default)]
pub(super) struct Recent {
    rows: VecDeque<Arc<Row>>,
    blocks: usize,
}

impl Recent {
    pub(super) fn push(&mut self, entry: &Entry<'_>) {
        // Keep the original 128 KiB, 2 KiB allocation budget. The extra
        // byte counts the terminating NUL, as in the block allocator.
        let blocks = (entry.message.len() + 1).div_ceil(BLOCK_BYTES);
        if blocks > BLOCKS {
            return;
        }
        while self.rows.len() >= ROWS || self.blocks + blocks > BLOCKS {
            let Some(expired) = self.rows.pop_front() else {
                break;
            };
            self.blocks -= expired.blocks;
        }
        let mut bytes = Vec::with_capacity(100 + entry.message.len());
        // First seven bytes are "[x][yy]".
        bytes.extend_from_slice(&entry.prefix[..7]);
        bytes.push(b'[');
        bytes.extend_from_slice(entry.file);
        bytes.resize(bytes.len() + 17usize.saturating_sub(entry.file.len()), b' ');
        let _ = write!(bytes, "]:{:<4}: ", entry.line as u32);
        bytes.extend_from_slice(entry.message);
        bytes.push(0);
        self.rows.push_back(Arc::new(Row {
            severity: entry.severity,
            text: bytes.into_boxed_slice(),
            blocks,
        }));
        self.blocks += blocks;
    }
    pub(super) fn snapshot(&self, visible: u32) -> Vec<Arc<Row>> {
        self.rows
            .iter()
            .filter(|r| r.severity & visible != 0 || r.severity > 16 || r.severity == 0)
            .cloned()
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn editor_snapshot_survives_eviction_and_preserves_last_byte() {
        let mut ram = Recent::default();
        let mut entry = Entry {
            severity: 4,
            prefix: b"[i][ A]:",
            file: b"test.cpp",
            line: 12,
            message: b"end 100%",
        };
        for _ in 0..64 {
            ram.push(&entry);
        }
        assert!(ram.snapshot(8).is_empty());
        let saved = ram.snapshot(4);
        entry.severity = 8;
        entry.message = &[b'x'; 2048];
        ram.push(&entry);
        assert_eq!(ram.snapshot(4).len(), 62);
        for _ in 0..64 {
            ram.push(&entry);
        }
        assert!(ram.snapshot(4).is_empty());
        assert_eq!(ram.snapshot(8).len(), 32);
        assert_eq!(saved.len(), 64);
        assert_eq!(
            &*saved[0].text,
            b"[i][ A][test.cpp         ]:12  : end 100%\0"
        );
    }
}
