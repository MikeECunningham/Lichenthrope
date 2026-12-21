// SPDX-License-Identifier: Apache-2.0
//! The loading worker can report a line while the display thread draws.
//! Copy a fixed-size snapshot before entering any renderer or script code.
#![forbid(unsafe_code)]
use std::{ffi::CStr, sync::Mutex};

const LINES: usize = 20;
const WIDTH: usize = 256;
#[derive(Clone)]
pub(crate) struct History {
    rows: [[u8; WIDTH]; LINES],
    head: usize,
    len: usize,
}

impl History {
    const fn new() -> Self {
        Self {
            rows: [[0; WIDTH]; LINES],
            head: 0,
            len: 0,
        }
    }
    fn push(&mut self, message: &[u8]) {
        self.head = (self.head + LINES - 1) % LINES;
        self.len = LINES.min(self.len + 1);
        let dst = &mut self.rows[self.head];
        let bytes = message.split(|&c| c == 0).next().unwrap_or_default();
        let mut len = bytes.len().min(WIDTH - 1);
        if len < bytes.len()
            && let Ok(text) = std::str::from_utf8(bytes)
        {
            len = text.floor_char_boundary(len);
        }
        dst[..len].copy_from_slice(&bytes[..len]);
        dst[len] = 0;
    }
    pub(crate) fn lines(&self) -> impl Iterator<Item = &CStr> {
        (0..self.len)
            .map(|i| CStr::from_bytes_until_nul(&self.rows[(self.head + i) % LINES]).unwrap())
    }
}

static LOADING: Mutex<History> = Mutex::new(History::new());
pub(super) fn push(line: &[u8]) {
    LOADING.lock().unwrap().push(line);
}
pub(crate) fn clear() {
    LOADING.lock().unwrap().len = 0;
}
pub(crate) fn snapshot() -> History {
    LOADING.lock().unwrap().clone()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapshots_keep_the_newest_twenty_and_release_the_lock() {
        clear();
        for i in 0..70 {
            push(format!("line {i}").as_bytes());
        }
        let old = snapshot();
        std::thread::spawn(|| {
            clear();
            push(b"next\0ignored");
        })
        .join()
        .unwrap();
        assert_eq!(old.lines().count(), 20);
        assert_eq!(old.lines().next(), Some(c"line 69"));
        assert_eq!(old.lines().last(), Some(c"line 50"));
        assert_eq!(snapshot().lines().collect::<Vec<_>>(), [c"next"]);
        clear();
    }
    #[test]
    fn long_messages_fit_without_splitting_a_character() {
        let mut h = History::new();
        h.push("ä".repeat(WIDTH).as_bytes());
        h.push(&[b'a'; WIDTH]);
        let mut it = h.lines();
        assert_eq!(it.next().unwrap().to_bytes().len(), WIDTH - 1);
        assert_eq!(it.next().unwrap().to_str().unwrap().len(), WIDTH - 2);
    }
}
