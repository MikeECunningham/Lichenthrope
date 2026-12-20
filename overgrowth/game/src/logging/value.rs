// Copyright 2022 Wolfire Games LLC
// SPDX-License-Identifier: Apache-2.0
//! Build a diagnostic lazily. Only a visible line allocates, and each
//! insertion is bounded by the original log's 8192-byte output buffer.
use crate::{Ptr, internal::path::AssetPath};
use std::{
    ffi::CStr,
    fmt::{self, Display, Write},
};

// The original reserves the final two bytes for an overflow newline and NUL.
const LIMIT: usize = 8190;

pub(crate) struct Message {
    buffer: Vec<u8>,
    open: bool,
}
impl Message {
    pub(crate) fn new(enabled: bool) -> Self {
        Self {
            buffer: Vec::new(),
            open: enabled,
        }
    }
    pub(crate) fn finish(&mut self) -> &[u8] {
        if self.buffer.len() == LIMIT {
            self.buffer.push(b'\n');
        }
        self.open = false;
        &self.buffer
    }
    pub(crate) fn bytes(&mut self, value: &[u8]) -> &mut Self {
        if self.open {
            let n = value.len().min(LIMIT - self.buffer.len());
            // Legacy log readers terminate at the first NUL, including one
            // supplied in a script string. Never expose the remainder.
            let part = &value[..n];
            if let Some(zero) = part.iter().position(|&b| b == 0) {
                self.buffer.extend_from_slice(&part[..zero]);
                self.open = false;
            } else {
                self.buffer.extend_from_slice(part);
                self.open = self.buffer.len() < LIMIT;
            }
        }
        self
    }
    pub(crate) fn newline(&mut self) -> &mut Self {
        self.bytes(b"\n")
    }
    pub(crate) fn number(&mut self, n: impl Display) -> &mut Self {
        if self.open {
            let _ = write!(self, "{n}");
        }
        self
    }
    // Keep the engine's six significant digits and %g exponent spelling.
    pub(crate) fn float(&mut self, value: f32) -> &mut Self {
        if self.open {
            use crate::internal::printing::snprintf;
            let mut tmp = [0; 32];
            // SAFETY: one promoted double, a fixed format and a bounded output.
            let n = unsafe {
                snprintf(
                    tmp.as_mut_ptr(),
                    tmp.len() as u64,
                    c"%g".as_ptr().cast_mut().cast(),
                    value as f64,
                )
            };
            if let Some(bytes) = tmp.get(..n as usize) {
                self.bytes(bytes);
            }
        }
        self
    }
    pub(crate) fn ivec2(&mut self, [x, y]: [i32; 2]) -> &mut Self {
        if self.open {
            let _ = write!(self, "ivec2({x},{y})");
        }
        self
    }
    pub(crate) fn vector<const N: usize>(
        &mut self,
        title: &[u8],
        components: [f32; N],
    ) -> &mut Self {
        self.bytes(title);
        for (index, v) in components.into_iter().enumerate() {
            if index > 0 {
                self.bytes(if N == 3 { b", " } else { b"," });
            }
            self.float(v);
        }
        self.bytes(b")")
    }
    pub(crate) fn pointer(&mut self, value: Ptr) -> &mut Self {
        if value.is_null() {
            self.bytes(b"0")
        } else {
            self.number(format_args!("{value:p}"))
        }
    }
    pub(crate) fn path(&mut self, path: &AssetPath) -> &mut Self {
        self.bytes(b"\"")
            .bytes(path.resolved())
            .bytes(if path.valid() {
                b"\" (valid)\n"
            } else {
                b"\" (invalid)\n"
            })
    }
    /// The pointed-to engine string must stay initialized for this call.
    pub(crate) unsafe fn text(&mut self, p: Ptr) -> &mut Self {
        if self.open {
            self.bytes(unsafe { (&*p.cast::<crate::EngineText>()).bytes() });
        }
        self
    }
    /// A non-null pointer must refer to a live NUL-terminated string.
    pub(crate) unsafe fn c_string(&mut self, p: Ptr) -> &mut Self {
        if !self.open {
            return self;
        }
        self.bytes(if p.is_null() {
            b"NULL"
        } else {
            unsafe { CStr::from_ptr(p.cast()) }.to_bytes()
        })
    }
    pub(crate) unsafe fn optional_string(&mut self, p: Ptr) -> &mut Self {
        if p.is_null() {
            self
        } else {
            unsafe { self.c_string(p) }
        }
    }
    /// Defer walking a borrowed engine object unless its channel is enabled.
    pub(crate) unsafe fn detail(
        &mut self,
        render: unsafe fn(&mut Self, Ptr),
        value: Ptr,
    ) -> &mut Self {
        if self.open {
            unsafe { render(self, value) }
        }
        self
    }
}

impl Write for Message {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.bytes(s.as_bytes());
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn overflow_and_embedded_nul_end_the_line() {
        let mut line = Message::new(true);
        line.bytes(b"abc\0def").number(3).newline();
        assert_eq!(line.finish(), b"abc");
        let mut long = Message::new(true);
        long.bytes(&vec![b'x'; LIMIT - 1]).bytes(b"ab").bytes(b"cd");
        assert_eq!(&long.finish()[LIMIT - 1..], b"a\n");
        assert_eq!(long.finish().len(), LIMIT + 1);
    }
    #[test]
    fn filtered_messages_skip_formatting_and_allocations() {
        struct Unexpected;
        impl Display for Unexpected {
            fn fmt(&self, _: &mut fmt::Formatter<'_>) -> fmt::Result {
                panic!("formatted filtered message")
            }
        }
        let mut line = Message::new(false);
        line.bytes(b"skip").number(Unexpected).float(0.25).newline();
        assert_eq!(line.buffer.capacity(), 0);
        assert!(line.finish().is_empty());
    }
    #[test]
    fn non_utf8_bytes_and_number_spelling_survive() {
        let mut line = Message::new(true);
        line.bytes(b"\xff ")
            .float(9.25)
            .bytes(b" ")
            .number(-2)
            .newline();
        assert_eq!(line.finish(), b"\xff 9.25 -2\n");
    }
}
