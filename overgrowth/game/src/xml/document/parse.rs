//! Byte-oriented reader for the game's XML dialect. A level may have several
//! top-level elements, a legacy encoding, and attributes without quotes.
//! Report events while parsing so a syntax error retains the readable prefix.
use std::borrow::Cow;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[repr(C)]
pub(crate) struct Position {
    pub row: i32,
    pub column: i32,
}
impl Position {
    pub const ABSENT: Self = Self {
        row: -1,
        column: -1,
    };
}

pub(crate) type Error = (i32, Position);

pub(crate) enum Event<'a> {
    Element(&'a [u8]),
    Attribute(&'a [u8], Cow<'a, [u8]>),
    Close,
    Text(Cow<'a, [u8]>, bool),
    Comment(&'a [u8]),
    Other(&'a [u8]),
    Declaration([Vec<u8>; 3]),
}

struct Reader<'a> {
    data: &'a [u8],
    pos: usize,
    stamped: usize,
    location: Position,
    tab: i32,
    encoding: u32,
}

fn space(b: u8) -> bool {
    b.is_ascii_whitespace() || b == 11
}
fn initial(b: u8) -> bool {
    b.is_ascii_alphabetic() || b == b'_' || b >= 128
}

const BOM: &[u8] = b"\xef\xbb\xbf";

fn invisible(data: &[u8]) -> bool {
    data.starts_with(BOM) || data.starts_with(b"\xef\xbf\xbe") || data.starts_with(b"\xef\xbf\xbf")
}

fn decoded(raw: &[u8], condense: bool, utf: bool) -> Option<Cow<'_, [u8]>> {
    if !raw.contains(&b'&') && (!condense || !raw.iter().any(|&b| space(b))) {
        return Some(Cow::Borrowed(raw));
    }
    let mut out = Vec::with_capacity(raw.len());
    let mut rest = raw;
    let mut gap = false;
    while let Some((&b, tail)) = rest.split_first() {
        rest = tail;
        if condense && space(b) {
            gap = !out.is_empty();
            continue;
        }
        if gap {
            out.push(b' ');
            gap = false;
        }
        if b != b'&' {
            out.push(b);
            continue;
        }
        if let Some(number) = rest.strip_prefix(b"#") {
            let end = number.iter().position(|&x| x == b';')?;
            let digits = &number[..end];
            let (radix, digits) = digits
                .strip_prefix(b"x")
                .map_or((10, digits), |hex| (16, hex));
            let n = u32::from_str_radix(std::str::from_utf8(digits).ok()?, radix).ok()?;
            if !utf {
                out.push(n as u8);
            } else if let Some(ch) = char::from_u32(n) {
                out.extend_from_slice(ch.encode_utf8(&mut [0; 4]).as_bytes());
            }
            rest = &number[end + 1..];
        } else {
            for (name, byte) in [
                (b"amp;".as_slice(), b'&'),
                (b"lt;", b'<'),
                (b"gt;", b'>'),
                (b"apos;", b'\''),
                (b"quot;", b'"'),
            ] {
                if let Some(next) = rest.strip_prefix(name) {
                    out.push(byte);
                    rest = next;
                    break;
                }
            }
        }
    }
    Some(Cow::Owned(out))
}

impl<'a> Reader<'a> {
    fn rest(&self) -> &'a [u8] {
        &self.data[self.pos..]
    }
    fn eat(&mut self, prefix: &[u8]) -> bool {
        if self.rest().starts_with(prefix) {
            self.pos += prefix.len();
            true
        } else {
            false
        }
    }
    fn spaces(&mut self) {
        while let Some(&b) = self.rest().first() {
            if space(b) {
                self.pos += 1;
            } else if self.encoding == 1 && b == 0xef && invisible(self.rest()) {
                self.pos += 3;
            } else {
                break;
            }
        }
    }

    // Columns are historical TinyXML character columns. Paired CR/LF or
    // LF/CR count as one newline. A tab advances to the next tab stop.
    fn mark(&mut self) -> Position {
        if self.tab < 1 {
            return self.location;
        }
        while self.stamped < self.pos {
            let rest = &self.data[self.stamped..];
            let mut n = 1;
            match rest[0] {
                b'\n' | b'\r' => {
                    if matches!(rest, [b'\r', b'\n', ..] | [b'\n', b'\r', ..]) {
                        n = 2;
                    }
                    self.location.row += 1;
                    self.location.column = 0;
                }
                b'\t' => self.location.column = (1 + self.location.column / self.tab) * self.tab,
                0xef if self.encoding == 1 && invisible(rest) => n = 3,
                b => {
                    if self.encoding == 1 {
                        n = match b {
                            0xc2..=0xdf => 2,
                            0xe0..=0xef => 3,
                            0xf0..=0xf4 => 4,
                            _ => 1,
                        };
                    }
                    self.location.column += 1;
                }
            }
            self.stamped += n;
        }
        self.location
    }
    fn name(&mut self) -> Option<&'a [u8]> {
        let start = self.pos;
        if !initial(*self.rest().first()?) {
            return None;
        }
        while self
            .rest()
            .first()
            .is_some_and(|&b| initial(b) || b.is_ascii_digit() || b"-.:".contains(&b))
        {
            self.pos += 1;
        }
        Some(&self.data[start..self.pos])
    }
    fn until(&mut self, stop: &[u8]) -> &'a [u8] {
        let start = self.pos;
        let n = if stop.len() == 1 {
            self.rest().iter().position(|&b| b == stop[0])
        } else {
            self.rest().windows(stop.len()).position(|w| w == stop)
        };
        if let Some(n) = n {
            self.pos += n + stop.len();
            &self.data[start..start + n]
        } else {
            self.pos = self.data.len();
            &self.data[start..]
        }
    }
    fn attribute(&mut self) -> Result<(&'a [u8], Cow<'a, [u8]>), Error> {
        let start = self.mark();
        let name = self.name().ok_or((6, start))?;
        self.spaces();
        if !self.eat(b"=") {
            return Err((
                6,
                if self.rest().is_empty() {
                    start
                } else {
                    self.mark()
                },
            ));
        }
        self.spaces();
        let value = if let Some(&quote @ (b'\'' | b'"')) = self.rest().first() {
            self.pos += 1;
            let raw = self.until(&[quote]);
            if !self.data[..self.pos].ends_with(&[quote]) {
                return Err((3, start));
            }
            decoded(raw, false, self.encoding == 1).ok_or((3, start))?
        } else {
            let at = self.pos;
            while let Some(&b) = self.rest().first() {
                if space(b) || matches!(b, b'/' | b'>') {
                    break;
                }
                if matches!(b, b'\'' | b'"') {
                    return Err((6, self.mark()));
                }
                self.pos += 1;
            }
            Cow::Borrowed(&self.data[at..self.pos])
        };
        Ok((name, value))
    }
}

pub(crate) struct Parsed {
    pub end: Option<usize>,
    pub error: Option<Error>,
    pub bom: bool,
    pub position: Position,
}

// Emit events in file order. Closing tags are checked with an explicit
// stack, so nesting does not multiply the native call stack.
pub(crate) fn parse<'a>(
    input: &'a [u8],
    tab: i32,
    encoding: u32,
    already_has_children: bool,
    mut send: impl FnMut(Position, Event<'a>),
) -> Parsed {
    let input = input.split(|&b| b == 0).next().unwrap_or_default();
    let bom = encoding == 0 && input.starts_with(BOM);
    let mut p = Reader {
        data: input,
        pos: 0,
        stamped: 0,
        location: Position::default(),
        tab,
        encoding: if bom { 1 } else { encoding },
    };
    let mut ancestry: Vec<&[u8]> = vec![];
    let mut has_root = already_has_children;
    let mut keys = Vec::new();
    let result: Result<Option<usize>, Error> = (|| {
        if input.is_empty() {
            return Err((12, Position::ABSENT));
        }
        loop {
            let before = p.pos;
            p.spaces();
            if p.rest().is_empty() {
                if !ancestry.is_empty() {
                    return if before == p.pos {
                        Err((5, Position::ABSENT))
                    } else {
                        Err((8, p.mark()))
                    };
                }
                if !has_root {
                    return Err((12, Position::ABSENT));
                }
                return Ok((before != p.pos).then_some(p.pos));
            }
            let at = p.mark();
            if !p.rest().starts_with(b"<") {
                if ancestry.is_empty() {
                    if !has_root {
                        return Err((12, Position::ABSENT));
                    }
                    return Ok(Some(p.pos));
                }
                let end = p
                    .rest()
                    .iter()
                    .position(|&b| b == b'<')
                    .unwrap_or(p.rest().len());
                let raw = &p.rest()[..end];
                p.pos += end;
                let body = decoded(raw, true, p.encoding == 1).ok_or((5, at))?;
                if !body.iter().all(|&b| space(b)) {
                    send(at, Event::Text(body, false));
                }
                continue;
            }
            if !ancestry.is_empty() && p.eat(b"</") {
                let expected = ancestry.pop().unwrap();
                if !p.eat(expected) {
                    return Err((8, at));
                }
                p.spaces();
                if !p.eat(b">") {
                    return Err((8, p.mark()));
                }
                send(at, Event::Close);
                continue;
            }
            has_root = true;
            if p.eat(b"<!--") {
                send(at, Event::Comment(p.until(b"-->")));
            } else if p.eat(b"<![CDATA[") {
                let text = p.until(b"]]>");
                send(at, Event::Text(Cow::Borrowed(text), true));
            } else if p
                .rest()
                .get(..5)
                .is_some_and(|s| s.eq_ignore_ascii_case(b"<?xml"))
            {
                p.pos += 5;
                let mut fields: [Vec<u8>; 3] = Default::default();
                loop {
                    p.spaces();
                    if p.eat(b">") || p.rest().is_empty() {
                        break;
                    }
                    let wanted: [&[u8]; 3] = [b"version", b"encoding", b"standalone"];
                    if let Some(i) = wanted.iter().position(|name| {
                        p.rest()
                            .get(..name.len())
                            .is_some_and(|s| s.eq_ignore_ascii_case(name))
                    }) {
                        let (_, value) = p.attribute()?;
                        fields[i] = value.into_owned();
                    } else {
                        while p.rest().first().is_some_and(|&b| b != b'>' && !space(b)) {
                            p.pos += 1;
                        }
                    }
                }
                if p.encoding == 0 && ancestry.is_empty() {
                    let enc = &fields[1];
                    p.encoding = if enc.is_empty()
                        || enc.eq_ignore_ascii_case(b"UTF-8")
                        || enc.eq_ignore_ascii_case(b"UTF8")
                    {
                        1
                    } else {
                        2
                    };
                }
                send(at, Event::Declaration(fields));
            } else {
                p.pos += 1;
                let Some(name) = p.name() else {
                    send(at, Event::Other(p.until(b">")));
                    continue;
                };
                send(at, Event::Element(name));
                keys.clear();
                loop {
                    let start = p.mark();
                    p.spaces();
                    if p.eat(b"/") {
                        if !p.eat(b">") {
                            return Err((7, p.mark()));
                        }
                        send(at, Event::Close);
                        break;
                    }
                    if p.eat(b">") {
                        ancestry.push(name);
                        break;
                    }
                    if p.rest().is_empty() {
                        return Err((6, start));
                    }
                    let attr_at = p.mark();
                    let (key, value) = p.attribute()?;
                    if keys.contains(&key) {
                        return Err((3, attr_at));
                    }
                    keys.push(key);
                    send(attr_at, Event::Attribute(key, value));
                }
            }
        }
    })();
    Parsed {
        end: result.ok().flatten(),
        error: result.err(),
        bom,
        position: if input.is_empty() {
            Position::ABSENT
        } else {
            Position::default()
        },
    }
}

/// Apply XML file line-end rules before parsing the bytes.
pub(crate) fn normalize(bytes: &mut Vec<u8>) {
    // File loading normalizes CR and CRLF before parsing. Parsing a
    // string in memory, by contrast, preserves its original bytes.
    if let Some(mut dst) = bytes.iter().position(|b| *b == b'\r') {
        let mut src = dst;
        while src < bytes.len() {
            let b = bytes[src];
            src += 1;
            bytes[dst] = if b == b'\r' {
                if bytes.get(src) == Some(&b'\n') {
                    src += 1;
                }
                b'\n'
            } else {
                b
            };
            dst += 1;
        }
        bytes.truncate(dst);
    }
}
