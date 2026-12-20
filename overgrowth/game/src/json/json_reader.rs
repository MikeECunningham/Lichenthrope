//! Byte parser for the game's two default JsonCpp readers. Peeking at a
//! trailing token, comments, integer classification and the depth limit
//! match the Overdone SDK. Parsing depth and pending comments belong to a
//! single document, including when several loading workers parse at once.
use super::*;
use crate::{Ptr, text};
use std::io::Write;

struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
    collect: bool,
    pending: Vec<u8>,
}

struct Error {
    position: usize,
    message: String,
    detail: Option<usize>,
}
type Result<T> = std::result::Result<T, Error>;
fn error(position: usize, message: impl Into<String>) -> Error {
    Error {
        position,
        message: message.into(),
        detail: None,
    }
}

impl Error {
    fn message(self, bytes: &[u8]) -> Vec<u8> {
        let location = |pos: usize| {
            let (mut row, mut col, mut cr) = (1, 1, false);
            for &b in bytes.iter().take(pos) {
                if b == b'\r' || (b == b'\n' && !cr) {
                    row += 1;
                    col = 1;
                } else if b != b'\n' {
                    col += 1;
                }
                cr = b == b'\r';
            }
            format!("Line {row}, Column {col}")
        };
        let mut msg = format!("* {}\n  {}\n", location(self.position), self.message).into_bytes();
        if let Some(pos) = self.detail {
            let _ = writeln!(msg, "See {} for detail.", location(pos));
        }
        msg
    }
}

impl Parser<'_> {
    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }
    fn eat(&mut self, c: u8) -> bool {
        if self.peek() == Some(c) {
            self.pos += 1;
            true
        } else {
            false
        }
    }
    fn word(&mut self, s: &[u8]) -> bool {
        if self.bytes[self.pos..].starts_with(s) {
            self.pos += s.len();
            true
        } else {
            false
        }
    }
    fn spaces(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.pos += 1;
        }
    }
    fn trivia(&mut self, mut previous: Option<(&mut Value, usize)>) {
        loop {
            self.spaces();
            let start = self.pos;
            let multi = if self.word(b"//") {
                while !matches!(self.peek(), None | Some(b'\n' | b'\r')) {
                    self.pos += 1;
                }
                self.eat(b'\r');
                self.eat(b'\n');
                false
            } else if self.word(b"/*") {
                let Some(n) = self.bytes[self.pos..].windows(2).position(|x| x == b"*/") else {
                    self.pos = start;
                    return;
                };
                self.pos += n + 2;
                true
            } else {
                return;
            };
            if !self.collect {
                continue;
            }
            let raw = &self.bytes[start..self.pos];
            let newline = |span: &[u8]| span.iter().any(|b| matches!(b, b'\n' | b'\r'));
            let mut normalized = Vec::with_capacity(raw.len());
            let mut cr = false;
            for &b in raw {
                if b == b'\r' {
                    normalized.push(b'\n');
                } else if b != b'\n' || !cr {
                    normalized.push(b);
                }
                cr = b == b'\r';
            }
            if let Some((value, end)) = &mut previous
                && !newline(&self.bytes[*end..start])
                && (!multi || !newline(raw))
            {
                value.note(1, &normalized);
            } else {
                self.pending.extend(normalized);
            }
        }
    }

    fn number(&mut self) -> Result<Data> {
        let start = self.pos;
        let negative = self.eat(b'-');
        let digits = self.pos;
        while matches!(self.peek(), Some(b'0'..=b'9')) {
            self.pos += 1;
        }
        let mut double = false;
        if self.eat(b'.') {
            double = true;
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.pos += 1;
            }
        }
        if self.eat(b'e') || self.eat(b'E') {
            double = true;
            if !self.eat(b'-') {
                self.eat(b'+');
            }
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.pos += 1;
            }
        }
        let token = std::str::from_utf8(&self.bytes[start..self.pos]).unwrap();
        if !double {
            if self.pos == digits {
                return Ok(Int(0));
            }
            if negative {
                if let Ok(v) = token.parse::<i64>() {
                    return Ok(Int(v));
                }
            } else if let Ok(v) = token.parse::<u64>() {
                return Ok(if v <= i32::MAX as u64 {
                    Int(v as i64)
                } else {
                    UInt(v)
                });
            }
        }
        match token.parse::<f64>() {
            Ok(v) if v.is_finite() => Ok(Real(v)),
            _ => Err(error(start, format!("'{token}' is not a number."))),
        }
    }
    fn escaped(&self, start: usize, reason: &str) -> Error {
        Error {
            position: start,
            message: reason.to_owned(),
            detail: Some(self.pos),
        }
    }
    fn hex(&mut self, start: usize, end: usize) -> Result<u32> {
        if self.pos + 4 > end {
            return Err(self.escaped(
                start,
                "Bad unicode escape sequence in string: four digits expected.",
            ));
        }
        let mut n = 0;
        for _ in 0..4 {
            let digit = self.bytes[self.pos];
            self.pos += 1;
            let Some(d) = char::from(digit).to_digit(16) else {
                return Err(self.escaped(
                    start,
                    "Bad unicode escape sequence in string: hexadecimal digit expected.",
                ));
            };
            n = n * 16 + d;
        }
        Ok(n)
    }
    fn string(&mut self) -> Result<Vec<u8>> {
        let start = self.pos;
        self.pos += 1;
        let mut end = self.pos;
        loop {
            match self.bytes.get(end) {
                None => {
                    return Err(error(
                        start,
                        "Syntax error: value, object or array expected.",
                    ));
                }
                Some(b'"') => break,
                Some(b'\\') => end += 2,
                Some(_) => end += 1,
            }
        }
        let mut out = Vec::with_capacity(end - self.pos);
        while self.pos < end {
            let c = self.bytes[self.pos];
            self.pos += 1;
            if c != b'\\' {
                out.push(c);
                continue;
            }
            let escape = self.bytes[self.pos];
            self.pos += 1;
            match escape {
                b'\\' | b'"' | b'/' => out.push(escape),
                b'r' => out.push(b'\r'),
                b'n' => out.push(b'\n'),
                b't' => out.push(b'\t'),
                b'b' => out.push(8),
                b'f' => out.push(12),
                b'u' => {
                    let mut n = self.hex(start, end)?;
                    if (0xd800..=0xdbff).contains(&n) {
                        if self.pos + 6 > end {
                            return Err(self.escaped(start,"additional six characters expected to parse unicode surrogate pair."));
                        }
                        if !self.word(b"\\u") {
                            self.pos += 1;
                            return Err(self.escaped(start,"expecting another \\u token to begin the second half of a unicode surrogate pair"));
                        }
                        n = 0x10000 + ((n & 1023) << 10) + (self.hex(start, end)? & 1023);
                    }
                    if let Some(ch) = char::from_u32(n) {
                        out.extend_from_slice(ch.encode_utf8(&mut [0; 4]).as_bytes());
                    } else {
                        // Legacy reader preserves lone low surrogates as
                        // their three UTF-8-shaped bytes.
                        out.extend([0xed, 0x80 | ((n >> 6) & 63) as u8, 0x80 | (n & 63) as u8]);
                    }
                }
                _ => return Err(self.escaped(start, "Bad escape sequence in string")),
            }
        }
        self.pos += 1;
        Ok(out)
    }

    fn read(&mut self, value: &mut Value, depth: u16) -> Result<()> {
        if depth >= 1000 {
            return Err(error(self.pos, "Exceeded stackLimit in readValue()."));
        }
        self.trivia(None);
        if !self.pending.is_empty() {
            value.note(0, &self.pending);
            self.pending.clear();
        }
        value.data = match self.peek() {
            Some(b'"') => Data::string(self.string()?),
            Some(b'0'..=b'9' | b'-') => self.number()?,
            Some(b't') if self.word(b"true") => Bool(true),
            Some(b'f') if self.word(b"false") => Bool(false),
            Some(b'n') if self.word(b"null") => Null,
            Some(b'{') => return self.collection(value, depth, true),
            Some(b'[') => return self.collection(value, depth, false),
            _ => {
                return Err(error(
                    self.pos,
                    "Syntax error: value, object or array expected.",
                ));
            }
        };
        Ok(())
    }
    fn collection(&mut self, value: &mut Value, depth: u16, object: bool) -> Result<()> {
        self.pos += 1;
        let end = if object { b'}' } else { b']' };
        value.data = if object {
            Object(Box::default())
        } else {
            Array(Box::default())
        };
        if object {
            self.trivia(None);
        } else {
            self.spaces();
        }
        if self.eat(end) {
            return Ok(());
        }
        let mut index = 0;
        loop {
            let child = if object {
                if self.peek() != Some(b'"') {
                    return Err(error(self.pos, "Missing '}' or object member name"));
                }
                let name = self.string()?;
                self.spaces();
                if !self.eat(b':') {
                    return Err(error(self.pos, "Missing ':' after object member name"));
                }
                value.member(&name)
            } else {
                value.index(index)
            };
            self.read(child, depth + 1)?;
            let last = self.pos;
            self.trivia(Some((child, last)));
            if self.eat(end) {
                return Ok(());
            }
            if !self.eat(b',') {
                return Err(error(
                    self.pos,
                    if object {
                        "Missing ',' or '}' in object declaration"
                    } else {
                        "Missing ',' or ']' in array declaration"
                    },
                ));
            }
            self.trivia(Some((child, last)));
            index += 1;
        }
    }
}

pub(crate) fn decode(
    input: &[u8],
    value: &mut Value,
    comments: bool,
) -> std::result::Result<(), Vec<u8>> {
    let mut p = Parser {
        bytes: input,
        pos: 0,
        collect: comments,
        pending: Vec::new(),
    };
    if let Err(e) = p.read(value, 0) {
        return Err(e.message(input));
    }
    let end = p.pos;
    p.trivia(Some((value, end)));
    if !p.pending.is_empty() {
        value.note(2, &p.pending);
    }
    // Both default readers ignore trailing tokens. Session validators
    // consume only the root and check their own version and content IDs.
    Ok(())
}

pub(crate) unsafe extern "C" fn parse_document(data: Ptr, root: Ptr, comments: bool) -> bool {
    unsafe { decode(text::bytes(data), &mut *root.cast::<Value>(), comments).is_ok() }
}
pub(crate) unsafe extern "C" fn parse_range(
    start: Ptr,
    end: Ptr,
    root: Ptr,
    comments: bool,
) -> bool {
    if start.is_null() || end.addr() < start.addr() {
        return false;
    }
    unsafe {
        decode(
            std::slice::from_raw_parts(start, end.addr() - start.addr()),
            &mut *root.cast::<Value>(),
            comments,
        )
        .is_ok()
    }
}

use crate::sdk::stream_count as gcount;
use crate::sdk::stream_read as read_stream;

unsafe fn read_bytes(stream: Ptr) -> Vec<u8> {
    unsafe {
        let mut bytes = Vec::new();
        let mut buffer = [0u8; 8192];
        loop {
            read_stream(stream, buffer.as_mut_ptr(), buffer.len() as i64);
            let n = gcount(stream) as usize;
            if n > buffer.len() {
                break;
            }
            bytes.extend_from_slice(&buffer[..n]);
            if n < buffer.len() {
                break;
            }
        }
        bytes
    }
}
pub(crate) unsafe extern "C" fn from_stream(stream: Ptr, root: Ptr, errors: Ptr) -> bool {
    unsafe {
        let result = decode(&read_bytes(stream), &mut *root.cast::<Value>(), true);
        if !errors.is_null() {
            let message = result.as_ref().err().map_or(&[][..], Vec::as_slice);
            text::assign_n(errors, message.as_ptr().cast_mut(), message.len() as u64);
        }
        result.is_ok()
    }
}
