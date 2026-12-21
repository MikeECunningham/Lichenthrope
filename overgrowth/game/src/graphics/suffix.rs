// SPDX-License-Identifier: Apache-2.0
//! Shader keywords are part of the program-cache key. Preserve their order,
//! the old 1024-byte formatting limit, and the final C-string terminator.
#![forbid(unsafe_code)]

use std::{cell::RefCell, rc::Rc};

const CAPACITY: usize = 1024;

#[derive(Clone)]
pub(crate) struct Defines {
    bytes: [u8; CAPACITY],
    len: usize,
}

impl Defines {
    pub(crate) fn new() -> Self {
        Self {
            bytes: [0; CAPACITY],
            len: 0,
        }
    }

    pub(crate) fn add(&mut self, word: &[u8]) {
        let available = (CAPACITY - 1).saturating_sub(self.len + 1);
        let word = &word[..word.len().min(available)];
        let word = word.split(|b| *b == 0).next().unwrap_or_default();
        if self.len == CAPACITY - 1 {
            return;
        }
        self.bytes[self.len] = b' ';
        self.len += 1;
        self.bytes[self.len..self.len + word.len()].copy_from_slice(word);
        self.len += word.len();
    }

    pub(crate) fn flag(&mut self, enabled: bool, keyword: &'static [u8]) {
        if enabled {
            self.add(keyword);
        }
    }

    pub(crate) fn batch(&mut self, multiplier: i32) {
        match multiplier {
            8 => self.add(b"#UBO_BATCH_SIZE_8X"),
            4 => self.add(b"#UBO_BATCH_SIZE_4X"),
            2 => self.add(b"#UBO_BATCH_SIZE_2X"),
            _ => {}
        }
    }

    pub(crate) fn publish(mut self) {
        let spaces = self.bytes[..self.len]
            .iter()
            .take_while(|&&b| b == b' ')
            .count();
        if spaces > 0 {
            self.bytes.copy_within(spaces..=self.len, 0);
            self.len -= spaces;
        }
        CURRENT.with_borrow_mut(|value| *Rc::make_mut(value) = self);
    }

    /// For synchronous read-only shader API calls. A snapshot holds the
    /// allocation even if a nested pass changes the active suffix.
    pub(crate) fn ptr(&self) -> crate::Ptr {
        self.bytes.as_ptr().cast_mut()
    }
}

thread_local! {
    static CURRENT: RefCell<Rc<Defines>> = RefCell::new(Rc::new(Defines::new()));
}

pub(crate) fn current() -> Rc<Defines> {
    CURRENT.with_borrow(Rc::clone)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nested_passes_keep_the_old_key_and_terminate_long_custom_defines() {
        let mut lit = Defines::new();
        lit.flag(false, b"#SIMPLE_SHADOW");
        lit.add(b"#RT_LIGHTING");
        lit.batch(4);
        lit.add(b"#CUSTOM\0garbage");
        lit.publish();
        let before = current();
        let mut next = Defines::new();
        next.add(&[b'x'; CAPACITY + 30]);
        next.add(b"#SIMPLE_FOG");
        next.publish();
        assert_eq!(
            &before.bytes[..=before.len],
            b"#RT_LIGHTING #UBO_BATCH_SIZE_4X #CUSTOM\0"
        );
        let full = current();
        assert_eq!(full.len, CAPACITY - 2);
        assert_eq!(full.bytes[full.len], 0);
        Defines::new().publish();
        assert_eq!(current().bytes[0], 0);
    }
}
