//! Altered Rust implementation of AngelScript 2.32 as_tokenizer.cpp.
//! Copyright Andreas Jonsson. See ../LICENSE for the original notice.
//!
//! The language scans byte offsets rather than UTF-8 character positions.
//! A section can be an explicit slice of a larger script. Never search for a
//! terminator outside that range, even for an unfinished comment or heredoc.
use super::{NULL, Ptr, as_memory};
use std::{ffi::CStr, ptr, slice};

mod words;
use words::WORDS;

#[repr(C)]
struct Word {
    text: *const u8,
    len: usize,
    kind: u32,
}
// SAFETY: only immutable, static C strings are used to construct the table.
unsafe impl Sync for Word {}
impl Word {
    const fn new(text: &'static CStr, kind: u32) -> Self {
        Self {
            text: text.as_ptr().cast(),
            len: text.count_bytes(),
            kind,
        }
    }
    fn bytes(&self) -> &'static [u8] {
        unsafe { slice::from_raw_parts(self.text, self.len) }
    }
}
const _: () = assert!(size_of::<Word>() == 24);

// A bucket has a null sentinel. Preserve the SDK's allocation order (first
// occurrence of the initial byte), and prefer longer operators such as >>>=.
const SLOTS: usize = 32;
const _: () = {
    let mut count = [0usize; 256];
    let mut i = 0;
    while i < WORDS.len() {
        let first = unsafe { *WORDS[i].text } as usize;
        count[first] += 1;
        assert!(count[first] < SLOTS);
        i += 1;
    }
};
#[repr(C)]
struct Scanner {
    engine: Ptr,
    table: [*mut *const Word; 256],
}
const UNICODE: usize = 5592 + 51;
const _: () = assert!(size_of::<Scanner>() == 2056);

#[unsafe(export_name = "_ZN12asCTokenizerC1Ev")]
pub(crate) unsafe extern "C" fn init(this: Ptr) {
    unsafe {
        let scanner = this.cast::<Scanner>();
        scanner.write(Scanner {
            engine: NULL,
            table: [ptr::null_mut(); 256],
        });
        for word in WORDS {
            let first = word.bytes()[0] as usize;
            let mut bucket = (*scanner).table[first];
            if bucket.is_null() {
                bucket = as_memory::allocate((SLOTS * size_of::<*const Word>()) as u64).cast();
                if bucket.is_null() {
                    continue;
                }
                bucket.write_bytes(0, SLOTS);
                (*scanner).table[first] = bucket;
            }
            let mut i = 0;
            while !bucket.add(i).read().is_null() {
                i += 1;
            }
            while i > 0 && (*bucket.add(i - 1).read()).len < word.len {
                bucket.add(i).write(bucket.add(i - 1).read());
                i -= 1;
            }
            bucket.add(i).write(word);
        }
    }
}
#[unsafe(export_name = "_ZN12asCTokenizerC2Ev")]
unsafe extern "C" fn base(this: Ptr) {
    unsafe { init(this) }
}
#[unsafe(export_name = "_ZN12asCTokenizerD1Ev")]
pub(crate) unsafe extern "C" fn destroy(this: Ptr) {
    unsafe {
        for bucket in (*this.cast::<Scanner>()).table {
            if !bucket.is_null() {
                as_memory::release(bucket.cast());
            }
        }
    }
}
#[unsafe(export_name = "_ZN12asCTokenizerD2Ev")]
unsafe extern "C" fn drop_base(this: Ptr) {
    unsafe { destroy(this) }
}

#[unsafe(export_name = "_ZN12asCTokenizer13GetDefinitionEi")]
extern "C" fn definition(token: i32) -> Ptr {
    const NAMES: [&CStr; 14] = [
        c"<unrecognized token>",
        c"<end of file>",
        c"<white space>",
        c"<one line comment>",
        c"<multiple lines comment>",
        c"<identifier>",
        c"<integer constant>",
        c"<float constant>",
        c"<double constant>",
        c"<string constant>",
        c"<multiline string constant>",
        c"<heredoc string constant>",
        c"<nonterminated string constant>",
        c"<bits constant>",
    ];
    if let Some(name) = NAMES.get(token as usize) {
        return name.as_ptr().cast_mut().cast();
    }
    WORDS
        .iter()
        .find(|word| word.kind == token as u32)
        .map_or(NULL, |word| word.text.cast_mut())
}

fn digit(byte: u8, base: i32) -> bool {
    let value = match byte.to_ascii_lowercase() {
        c @ b'0'..=b'9' => c - b'0',
        c @ b'a'..=b'z' => c - b'a' + 10,
        _ => return false,
    };
    i32::from(value) < base
}
#[unsafe(export_name = "_ZNK12asCTokenizer14IsDigitInRadixEci")]
extern "C" fn is_digit(_: Ptr, ch: i8, radix: i32) -> bool {
    digit(ch as u8, radix)
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
struct Token(u32, usize);
impl Token {
    fn class(self) -> u32 {
        match self.0 {
            0 | 1 => 0,
            2 => 5,
            3 | 4 => 4,
            5 => 3,
            6..=13 => 2,
            _ => 1,
        }
    }
}
fn whitespace(src: &[u8]) -> Option<Token> {
    if src.starts_with(b"\xef\xbb\xbf") {
        return Some(Token(2, 3));
    }
    let count = src
        .iter()
        .take_while(|&&c| matches!(c, b' ' | b'\t' | b'\r' | b'\n'))
        .count();
    (count != 0).then_some(Token(2, count))
}
fn comment(src: &[u8]) -> Option<Token> {
    if let Some(body) = src.strip_prefix(b"//") {
        let len = body
            .iter()
            .position(|&b| b == b'\n')
            .map_or(src.len(), |i| i + 3);
        return Some(Token(3, len));
    }
    let body = src.strip_prefix(b"/*")?;
    let len = body
        .windows(2)
        .position(|end| end == b"*/")
        .map_or(src.len(), |i| i + 4);
    Some(Token(4, len))
}

fn number(src: &[u8]) -> Token {
    if src[0] == b'0' && src.len() > 1 {
        let base = match src[1].to_ascii_lowercase() {
            b'b' => 2,
            b'o' => 8,
            b'd' => 10,
            b'x' => 16,
            _ => 0,
        };
        if base != 0 {
            return Token(
                13,
                2 + src[2..].iter().take_while(|&&c| digit(c, base)).count(),
            );
        }
    }
    let mut n = src.iter().take_while(|c| c.is_ascii_digit()).count();
    if !matches!(src.get(n), Some(b'.' | b'e' | b'E')) {
        return Token(6, n);
    }
    if src.get(n) == Some(&b'.') {
        n += 1;
        n += src[n..].iter().take_while(|c| c.is_ascii_digit()).count();
    }
    if matches!(src.get(n), Some(b'e' | b'E')) {
        n += 1;
        if matches!(src.get(n), Some(b'+' | b'-')) {
            n += 1;
        }
        n += src[n..].iter().take_while(|c| c.is_ascii_digit()).count();
    }
    if matches!(src.get(n), Some(b'f' | b'F')) {
        Token(7, n + 1)
    } else {
        Token(8, n)
    }
}

fn constant(src: &[u8]) -> Option<Token> {
    let first = *src.first()?;
    if first.is_ascii_digit() || first == b'.' && src.get(1).is_some_and(u8::is_ascii_digit) {
        return Some(number(src));
    }
    if !matches!(first, b'\'' | b'"') {
        return None;
    }
    if src.len() >= 6 && src.starts_with(b"\"\"\"") {
        let len = src[3..]
            .windows(3)
            .position(|c| c == b"\"\"\"")
            .map_or(src.len(), |i| i + 6);
        return Some(Token(11, len));
    }
    let mut kind = 9;
    let mut escaped = false;
    for (i, &byte) in src.iter().enumerate().skip(1) {
        if byte == b'\n' {
            kind = 10;
        }
        if byte == first && !escaped {
            return Some(Token(kind, i + 1));
        }
        escaped = byte == b'\\' && !escaped;
    }
    Some(Token(12, src.len()))
}

impl Scanner {
    fn keyword(&self, src: &[u8]) -> Option<Token> {
        let mut bucket = self.table[*src.first()? as usize];
        if bucket.is_null() {
            return None;
        }
        // SAFETY: every nonempty bucket was filled from the static table
        // during construction. It remains immutable until destruction.
        unsafe {
            while let Some(word) = bucket.read().as_ref() {
                bucket = bucket.add(1);
                let n = word.len;
                if !src.starts_with(word.bytes()) {
                    continue;
                }
                if n < src.len()
                    && src[n - 1].is_ascii_alphanumeric()
                    && (src[n].is_ascii_alphanumeric() || src[n] == b'_')
                {
                    continue;
                }
                return Some(Token(word.kind, n));
            }
        }
        None
    }
    fn name(&self, src: &[u8]) -> Option<Token> {
        let can_start = |byte: u8| {
            byte.is_ascii_alphabetic()
                || byte == b'_'
                || (!byte.is_ascii()
                    && !self.engine.is_null()
                    && unsafe { self.engine.add(UNICODE).read() != 0 })
        };
        if !can_start(*src.first()?) {
            return None;
        }
        let n = src
            .iter()
            .take_while(|&&c| can_start(c) || c.is_ascii_digit())
            .count();
        Some(self.keyword(&src[..n]).unwrap_or(Token(5, n)))
    }
    fn parse(&self, src: &[u8]) -> Token {
        whitespace(src)
            .or_else(|| comment(src))
            .or_else(|| constant(src))
            .or_else(|| self.name(src))
            .or_else(|| self.keyword(src))
            .unwrap_or(Token(0, usize::from(!src.is_empty())))
    }
}

unsafe fn source<'a>(bytes: Ptr, n: u64) -> &'a [u8] {
    if n == 0 || bytes.is_null() {
        &[]
    } else {
        unsafe { slice::from_raw_parts(bytes, n as usize) }
    }
}
unsafe fn output(token: Option<Token>, n: Ptr, kind: Ptr) -> bool {
    if let Some(Token(t, len)) = token {
        unsafe {
            n.cast::<usize>().write(len);
            kind.cast::<u32>().write(t);
        }
        true
    } else {
        false
    }
}

pub(super) unsafe fn read(this: Ptr, bytes: Ptr, len: u64, used: Ptr) -> u32 {
    unsafe { get(this, bytes, len, used, NULL) }
}
#[unsafe(export_name = "_ZNK12asCTokenizer8GetTokenEPKcmPmP13asETokenClass")]
pub(crate) unsafe extern "C" fn get(this: Ptr, bytes: Ptr, len: u64, used: Ptr, class: Ptr) -> u32 {
    unsafe {
        let token = (*this.cast::<Scanner>()).parse(source(bytes, len));
        if !used.is_null() {
            used.cast::<usize>().write(token.1);
        }
        if !class.is_null() {
            class.cast::<u32>().write(token.class());
        }
        token.0
    }
}
#[unsafe(export_name = "_ZNK12asCTokenizer10ParseTokenEPKcmRmR10eTokenType")]
unsafe extern "C" fn parse(this: Ptr, bytes: Ptr, len: u64, used: Ptr, kind: Ptr) -> u32 {
    unsafe {
        let token = (*this.cast::<Scanner>()).parse(source(bytes, len));
        output(Some(token), used, kind);
        token.class()
    }
}
#[unsafe(export_name = "_ZNK12asCTokenizer12IsWhiteSpaceEPKcmRmR10eTokenType")]
unsafe extern "C" fn is_space(_: Ptr, bytes: Ptr, len: u64, n: Ptr, t: Ptr) -> bool {
    unsafe { output(whitespace(source(bytes, len)), n, t) }
}
#[unsafe(export_name = "_ZNK12asCTokenizer9IsCommentEPKcmRmR10eTokenType")]
unsafe extern "C" fn is_comment(_: Ptr, bytes: Ptr, len: u64, n: Ptr, t: Ptr) -> bool {
    unsafe { output(comment(source(bytes, len)), n, t) }
}
#[unsafe(export_name = "_ZNK12asCTokenizer10IsConstantEPKcmRmR10eTokenType")]
unsafe extern "C" fn is_constant(_: Ptr, bytes: Ptr, len: u64, n: Ptr, t: Ptr) -> bool {
    unsafe { output(constant(source(bytes, len)), n, t) }
}
#[unsafe(export_name = "_ZNK12asCTokenizer12IsIdentifierEPKcmRmR10eTokenType")]
unsafe extern "C" fn is_name(this: Ptr, bytes: Ptr, len: u64, n: Ptr, t: Ptr) -> bool {
    unsafe {
        let token = (*this.cast::<Scanner>()).name(source(bytes, len));
        output(token, n, t) && matches!(token, Some(Token(5, _)))
    }
}
#[unsafe(export_name = "_ZNK12asCTokenizer9IsKeyWordEPKcmRmR10eTokenType")]
unsafe extern "C" fn is_keyword(this: Ptr, bytes: Ptr, len: u64, n: Ptr, t: Ptr) -> bool {
    unsafe { output((*this.cast::<Scanner>()).keyword(source(bytes, len)), n, t) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_read_or_token_past_section_end() {
        assert_eq!(comment(b"/*"), Some(Token(4, 2)));
        assert_eq!(constant(b"\"\"\"abc"), Some(Token(11, 6)));
        let mut object = std::mem::MaybeUninit::<Scanner>::uninit();
        let ptr = object.as_mut_ptr().cast();
        unsafe {
            init(ptr);
            let scanner = object.assume_init_ref();
            for input in [
                b"/*unfinished".as_slice(),
                b"\"\"\"a string",
                b"123.45E-8F",
                b"//abc\n",
                b"0xA9;",
            ] {
                for n in 1..=input.len() {
                    assert!((1..=n).contains(&scanner.parse(&input[..n]).1));
                }
            }
            assert_eq!(scanner.parse(b""), Token(0, 0));
            assert_eq!(scanner.parse(b"int_value"), Token(5, 9));
            for word in WORDS {
                assert_eq!(scanner.parse(word.bytes()), Token(word.kind, word.len));
            }
            destroy(ptr);
        }
    }
}
