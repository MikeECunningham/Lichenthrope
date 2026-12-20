//! TokenIterator for the AngelScript command and dialogue parsers.
//! Port of asfuncs.cpp, Copyright 2022 Wolfire Games LLC.
//! SPDX-License-Identifier: Apache-2.0
use super::{callable, registration};
use crate::{Ptr, Storage, c_text, text};
use std::borrow::Cow;

#[repr(C)]
#[derive(Default, Clone, Copy)]
struct Cursor {
    start: i64,
    end: i64,
    resume: i64,
}
const _: () = assert!(size_of::<Cursor>() == 24);

impl Cursor {
    fn advance(&mut self, input: &[u8]) -> bool {
        let Ok(mut i) = usize::try_from(self.resume) else {
            return false;
        };
        if matches!(input.get(i), None | Some(0)) {
            return false;
        }
        while input.get(i) == Some(&b' ') {
            i += 1;
        }
        let quoted = input.get(i) == Some(&b'"');
        i += usize::from(quoted);
        self.start = i as i64;
        // Preserve the game's scanner. Only an immediately preceding
        // backslash protects a quote. Tabs do not separate tokens.
        let mut escaped = false;
        while let Some(&ch) = input.get(i) {
            if ch == 0 || (ch == b' ' && !quoted) || (ch == b'"' && !escaped) {
                break;
            }
            escaped = ch == b'\\';
            i += 1;
        }
        self.end = i as i64;
        self.resume = self.end + i64::from(quoted && input.get(i) == Some(&b'"'));
        true
    }

    fn read(self, input: &[u8]) -> Cow<'_, [u8]> {
        // GetToken can be called with a different string after FindNextToken.
        let raw = input
            .get(self.start as usize..self.end as usize)
            .unwrap_or_default();
        let raw = raw.split(|&c| c == 0).next().unwrap_or_default();
        if !raw.contains(&b'\\') {
            return Cow::Borrowed(raw);
        }
        let mut value = Vec::with_capacity(raw.len());
        let mut chars = raw.iter().copied();
        while let Some(mut ch) = chars.next() {
            if ch == b'\\' {
                let Some(next) = chars.next() else { break };
                if next != b'\\' && next != b'"' {
                    value.push(ch);
                }
                ch = next;
            }
            value.push(ch);
        }
        Cow::Owned(value)
    }
}

// Script value types can be at a four-byte boundary on the operand stack.
unsafe extern "C" fn init(this: Ptr) {
    unsafe {
        this.cast::<Cursor>().write_unaligned(Cursor::default());
    }
}
unsafe extern "C" fn advance(this: Ptr, input: Ptr) -> bool {
    unsafe {
        let ptr = this.cast::<Cursor>();
        let mut pos = ptr.read_unaligned();
        let found = pos.advance(text::bytes(input));
        ptr.write_unaligned(pos);
        found
    }
}
unsafe extern "C" fn read(out: Ptr, this: Ptr, input: Ptr) -> Ptr {
    unsafe {
        let token = this
            .cast::<Cursor>()
            .read_unaligned()
            .read(text::bytes(input));
        text::from_bytes(out, token.as_ptr().cast_mut(), token.len() as u64);
        out
    }
}
pub(super) unsafe fn register(ctx: Ptr) {
    const VALUE_POD_CLASS: u32 = 2 | 8 | 256;
    const THIS_CALL: u32 = 3;
    let name = c_text(c"TokenIterator");
    unsafe {
        registration::object_type(ctx, name, size_of::<Cursor>() as i32, VALUE_POD_CLASS);
        for (signature, entry) in [
            (c"void Init()", init as *const ()),
            (
                c"bool FindNextToken(const string& in)",
                advance as *const (),
            ),
            (c"string GetToken(const string& in)", read as *const ()),
        ] {
            let method = std::pin::pin!(Storage::<40>::new(None));
            let callback = method.create(|dst| callable::bound(dst, entry as Ptr));
            registration::object_method(ctx, name, c_text(signature), callback, THIS_CALL);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quotes_escapes_trailing_spaces_and_c_string_end() {
        let mut pos = Cursor::default();
        let data = b"do \"a \\\" b\" \"\" c\\x\\\\y\tz end\\   \x00unreachable";
        for expected in ["do", "a \" b", "", "c\\x\\y\tz", "end", ""] {
            assert!(pos.advance(data));
            assert_eq!(&*pos.read(data), expected.as_bytes());
        }
        assert!(!pos.advance(data));
        assert_eq!(
            pos.resume as usize,
            data.iter().position(|&c| c == 0).unwrap()
        );
    }

    #[test]
    fn split_adjacent_quotes_and_bound_changed_source() {
        let mut pos = Cursor::default();
        let data = b"abc\"def ghi\"z";
        for expected in ["abc", "def ghi", "z"] {
            assert!(pos.advance(data));
            assert_eq!(&*pos.read(data), expected.as_bytes());
        }
        assert!(!pos.advance(b""));
        assert!(pos.read(b"x").is_empty());
        assert_eq!(&*pos.read(data), b"z");
    }
}
