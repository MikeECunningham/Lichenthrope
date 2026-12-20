// SPDX-License-Identifier: Apache-2.0
//! Byte streams for asset readers, script declarations and logs. File
//! reads use bounded buffering. String streams have independent read and
//! append positions, so writing never consumes the next token.
#![forbid(unsafe_code)]
use std::{
    fs::{File, OpenOptions},
    io::{self, BufRead, BufReader, BufWriter, Cursor, Seek, SeekFrom, Write},
    path::Path,
};

pub(super) enum Target {
    Text(Cursor<Vec<u8>>),
    Reader(BufReader<File>),
    Writer(BufWriter<File>),
    Stdout,
    Stderr,
    Closed,
}
impl Target {
    pub(super) fn input(path: &Path, mode: i32) -> io::Result<Self> {
        let mut f = OpenOptions::new()
            .read(true)
            .write(mode & 16 != 0)
            .open(path)?;
        if mode & 2 != 0 {
            f.seek(SeekFrom::End(0))?;
        }
        Ok(Self::Reader(BufReader::new(f)))
    }
    pub(super) fn output(path: &Path, mode: i32) -> io::Result<Self> {
        let append = mode & 1 != 0;
        let mut f = OpenOptions::new()
            .create(true)
            .write(true)
            .read(mode & 8 != 0)
            .append(append)
            .truncate(!append && (mode & 8 == 0 || mode & 32 != 0))
            .open(path)?;
        if mode & 2 != 0 {
            f.seek(SeekFrom::End(0))?;
        }
        Ok(Self::Writer(BufWriter::new(f)))
    }
    fn reader(&mut self) -> Option<&mut dyn BufRead> {
        match self {
            Self::Reader(f) => Some(f),
            Self::Text(b) => Some(b),
            _ => None,
        }
    }
    fn write(&mut self, b: &[u8]) -> io::Result<()> {
        match self {
            Self::Writer(f) => f.write_all(b),
            Self::Text(t) => {
                t.get_mut().extend_from_slice(b);
                Ok(())
            }
            Self::Stdout => io::stdout().write_all(b),
            Self::Stderr => io::stderr().write_all(b),
            _ => Err(io::ErrorKind::BrokenPipe.into()),
        }
    }
    pub(super) fn position(&mut self) -> i64 {
        match self {
            Self::Reader(f) => f.stream_position().map_or(-1, |v| v as i64),
            Self::Text(t) => t.position() as i64,
            _ => -1,
        }
    }
}

pub(super) struct Stream {
    pub target: Target,
    pub failed: bool,
    pub eof: bool,
    pub count: usize,
    pub precision: usize,
    pub width: usize,
    pub fill: u8,
    pub hex: bool,
    pub fixed: bool,
}
impl Stream {
    pub fn new(target: Target) -> Self {
        Self {
            target,
            failed: false,
            eof: false,
            count: 0,
            precision: 6,
            width: 0,
            fill: b' ',
            hex: false,
            fixed: false,
        }
    }
    pub fn open(&mut self, target: io::Result<Target>) {
        if let Ok(t) = target
            && matches!(self.target, Target::Closed)
        {
            self.target = t;
            self.failed = false;
            self.eof = false;
        } else {
            self.failed = true;
        }
    }
    pub fn flush(&mut self) {
        self.failed |= match &mut self.target {
            Target::Writer(f) => f.flush().is_err(),
            Target::Stdout => io::stdout().flush().is_err(),
            Target::Stderr => io::stderr().flush().is_err(),
            _ => false,
        }
    }
    pub fn close(&mut self) {
        self.flush();
        self.failed |= matches!(self.target, Target::Closed);
        self.target = Target::Closed;
    }
    pub fn append(&mut self, b: &[u8]) {
        if self.failed {
            return;
        }
        let mut pad = std::mem::take(&mut self.width).saturating_sub(b.len());
        if pad > 0 {
            let block = [self.fill; 128];
            while pad > 0 {
                let take = block.len().min(pad);
                if self.target.write(&block[..take]).is_err() {
                    self.failed = true;
                    return;
                }
                pad -= take;
            }
        }
        self.failed = self.target.write(b).is_err();
    }
    pub fn float(&mut self, n: f64) {
        let s = if self.fixed {
            format!("{n:.p$}", p = self.precision)
        } else {
            significant(n, self.precision)
        };
        self.append(s.as_bytes())
    }
    fn peek(&mut self) -> Option<u8> {
        if self.eof || self.failed {
            return None;
        }
        let Some(reader) = self.target.reader() else {
            self.failed = true;
            return None;
        };
        match reader.fill_buf() {
            Ok([b, ..]) => Some(*b),
            Ok([]) => {
                self.eof = true;
                None
            }
            Err(_) => {
                self.eof = true;
                self.failed = true;
                None
            }
        }
    }
    fn skip_byte(&mut self) {
        self.target.reader().unwrap().consume(1);
    }
    pub fn ignore(&mut self, limit: usize, stop: i32) {
        self.count = 0;
        while self.count < limit {
            let Some(b) = self.peek() else {
                break;
            };
            self.skip_byte();
            self.count += 1;
            if i32::from(b) == stop {
                break;
            }
        }
    }
    pub fn token(&mut self, line: bool) -> Vec<u8> {
        let mut token = vec![];
        if !line {
            while self.peek().is_some_and(|b| b.is_ascii_whitespace()) {
                self.skip_byte();
            }
        }
        while let Some(c) = self.peek() {
            if line && c == b'\n' {
                self.skip_byte();
                return token;
            }
            if !line && c.is_ascii_whitespace() {
                break;
            }
            self.skip_byte();
            token.push(c);
        }
        if token.is_empty() {
            self.failed = true;
        }
        token
    }
    pub fn number(&mut self) -> f32 {
        while self.peek().is_some_and(|b| b.is_ascii_whitespace()) {
            self.skip_byte();
        }
        let mut token = vec![];
        // The separator after a timestamp belongs to the caller, even if
        // the file uses commas rather than spaces.
        let (mut dot, mut exp) = (false, false);
        while let Some(c) = self.peek() {
            match c {
                b'0'..=b'9' => {}
                b'-' | b'+' if token.is_empty() || matches!(token.last(), Some(b'e' | b'E')) => {}
                b'e' | b'E' if !exp => exp = true,
                b'.' if !dot && !exp => dot = true,
                _ => break,
            }
            self.skip_byte();
            token.push(c);
        }
        std::str::from_utf8(&token)
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or_else(|| {
                self.failed = true;
                self.eof = true;
                0.
            })
    }
    pub fn read(&mut self, buf: &mut [u8]) {
        self.count = 0;
        if self.failed || self.eof {
            self.failed = true;
            return;
        }
        let Some(reader) = self.target.reader() else {
            self.failed = true;
            return;
        };
        while self.count < buf.len() {
            match reader.read(&mut buf[self.count..]) {
                Ok(0) => {
                    self.failed = true;
                    self.eof = true;
                    break;
                }
                Ok(n) => self.count += n,
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                Err(_) => {
                    self.failed = true;
                    self.eof = true;
                    break;
                }
            }
        }
    }
}

// The general format uses significant digits. Pick the notation *after*
// rounding to handle carries across the fixed/scientific boundary.
fn significant(n: f64, precision: usize) -> String {
    if n.is_nan() {
        return if n.is_sign_negative() { "-nan" } else { "nan" }.into();
    }
    if n.is_infinite() || n == 0. {
        return n.to_string();
    }
    let digits = precision.max(1) as i32;
    let rounded = format!("{n:.p$e}", p = (digits - 1) as usize);
    let (mantissa, power) = rounded.split_once('e').unwrap();
    let exponent = power.parse::<i32>().unwrap();
    if exponent < -4 || exponent >= digits {
        format!("{}e{exponent:+03}", fraction(mantissa))
    } else {
        let decimals = (digits - 1 - exponent) as usize;
        fraction(&format!("{n:.decimals$}")).to_owned()
    }
}
fn fraction(s: &str) -> &str {
    if s.contains('.') {
        s.trim_end_matches('0').trim_end_matches('.')
    } else {
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn numbers_and_delimiters() {
        let mut s = Stream::new(Target::Text(Cursor::new(b"  .4,-2e1,foo bar\n".to_vec())));
        assert_eq!(s.number(), 0.4);
        s.ignore(256, 44);
        assert_eq!(s.number(), -20.);
        s.ignore(256, 44);
        assert_eq!(s.token(false), b"foo");
        assert_eq!(s.token(true), b" bar");
        assert!(!s.failed && !s.eof);
        assert!(s.token(true).is_empty());
        assert!(s.failed && s.eof);
    }
    #[test]
    fn significant_digits_preserve_reference_notation() {
        for (v, p, wanted) in [
            (0., 5, "0"),
            (-0., 0, "-0"),
            (0.0001, 3, "0.0001"),
            (0.0000999999, 3, "0.0001"),
            (0.00001234567, 5, "1.2346e-05"),
            (20., 2, "20"),
            (99.99, 2, "1e+02"),
            (-24.56789, 4, "-24.57"),
            (1e100, 6, "1e+100"),
        ] {
            assert_eq!(significant(v, p), wanted);
        }
    }
}
