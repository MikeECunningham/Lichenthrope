//! The Binn subset used by Overdone's transport. The receive boundary checks
//! the full, sized packet before dispatch. Descendants borrow from that packet.
//! No host byte order, C bitfields, locale or alignment assumptions.

#![forbid(unsafe_code)]

use std::ffi::CStr;

const LIST: u8 = 0xe0;
const OBJECT: u8 = 0xe2;
// The enclosing packet uses at most ten bytes in addition to the
// object's nine-byte header. Both can be filled without moving the body.
const HEADER: usize = 10 + 9;
pub(crate) const MAX_BYTES: usize = 4 << 20;

fn take<'a>(input: &mut &'a [u8], n: usize) -> Option<&'a [u8]> {
    let (item, rest) = input.split_at_checked(n)?;
    *input = rest;
    Some(item)
}

fn byte(input: &mut &[u8]) -> Option<u8> {
    Some(take(input, 1)?[0])
}

fn length(input: &mut &[u8]) -> Option<usize> {
    let first = *input.first()?;
    if first < 128 {
        return Some(byte(input)? as usize);
    }
    Some((u32::from_be_bytes(take(input, 4)?.try_into().ok()?) & 0x7fff_ffff) as usize)
}

fn put_length(v: &mut Vec<u8>, n: usize) {
    if n < 128 {
        v.push(n as u8);
    } else {
        v.extend_from_slice(&((n as u32) | 0x8000_0000).to_be_bytes());
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum Value<'a> {
    Null,
    Boolean(bool),
    Integer(i128),
    Single(f32),
    Double(f64),
    Text(&'a [u8]),
    Blob(&'a [u8]),
    Group(Group<'a>),
}

impl<'a> Value<'a> {
    fn read(input: &mut &'a [u8]) -> Option<Self> {
        if matches!(*input.first()?, LIST | OBJECT) {
            return Group::read(input).map(Self::Group);
        }
        macro_rules! read {
            ($t:ty) => {
                <$t>::from_be_bytes(take(input, size_of::<$t>())?.try_into().ok()?)
            };
        }
        Some(match byte(input)? {
            0 => Self::Null,
            flag @ (1 | 2) => Self::Boolean(flag == 1),
            0x20 => Self::Integer(read!(u8).into()),
            0x21 => Self::Integer(read!(i8).into()),
            0x40 => Self::Integer(read!(u16).into()),
            0x41 => Self::Integer(read!(i16).into()),
            0x60 => Self::Integer(read!(u32).into()),
            0x61 => Self::Integer(read!(i32).into()),
            0x80 => Self::Integer(read!(u64).into()),
            0x81 => Self::Integer(read!(i64).into()),
            0x62 => Self::Single(read!(f32)),
            0x82 => Self::Double(read!(f64)),
            kind @ (0xa0 | 0xc0) => {
                let n = length(input)?;
                let span = take(input, n)?;
                if kind == 0xc0 {
                    Self::Blob(span)
                } else if byte(input)? == 0 {
                    Self::Text(span)
                } else {
                    return None;
                }
            }
            _ => return None,
        })
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Group<'a> {
    pub(crate) kind: u8,
    pub(crate) bytes: &'a [u8],
    pub(crate) count: usize,
    body: &'a [u8],
}

struct Cursor<'a> {
    keyed: bool,
    remaining: usize,
    bytes: &'a [u8],
}

impl<'a> Iterator for Cursor<'a> {
    type Item = (&'a [u8], Value<'a>);
    fn next(&mut self) -> Option<Self::Item> {
        self.remaining = self.remaining.checked_sub(1)?;
        let key = if self.keyed {
            let n = byte(&mut self.bytes)?;
            take(&mut self.bytes, n as usize)?
        } else {
            &[]
        };
        Some((key, Value::read(&mut self.bytes)?))
    }
}

impl<'a> Group<'a> {
    fn read(input: &mut &'a [u8]) -> Option<Self> {
        let mut header = *input;
        let kind = byte(&mut header)?;
        if !matches!(kind, LIST | OBJECT) {
            return None;
        }
        let n = length(&mut header)?;
        let count = length(&mut header)?;
        let start = input.len() - header.len();
        let bytes = take(input, n)?;
        let body = bytes.get(start..)?;
        if count > body.len() {
            return None;
        }
        Some(Self {
            kind,
            bytes,
            count,
            body,
        })
    }

    pub(crate) fn from_bytes(mut data: &'a [u8]) -> Option<Self> {
        let doc = Self::read(&mut data)?;
        data.is_empty().then_some(doc)
    }

    fn entries(self) -> Cursor<'a> {
        Cursor {
            keyed: self.kind == OBJECT,
            remaining: self.count,
            bytes: self.body,
        }
    }

    fn valid(self, depth: usize) -> bool {
        // Game packets nest a handful of lists and objects (bones and
        // inventory records). Bound call depth independently of byte size.
        if depth > 32 {
            return false;
        }
        let mut iter = self.entries();
        for _ in 0..self.count {
            match iter.next() {
                Some((_, Value::Group(x))) if !x.valid(depth + 1) => return false,
                None => return false,
                _ => {}
            }
        }
        iter.bytes.is_empty()
    }

    pub(crate) fn field(self, key: &[u8]) -> Option<Value<'a>> {
        if self.kind != OBJECT {
            return None;
        }
        self.entries()
            .find_map(|(k, v)| k.eq_ignore_ascii_case(key).then_some(v))
    }

    #[cfg(test)]
    fn integers(self) -> impl Iterator<Item = i32> + 'a {
        self.entries().map(|(_, v)| match v {
            Value::Integer(x) => i32::try_from(x).unwrap_or_default(),
            _ => 0,
        })
    }
}

#[cfg(test)]
fn valid_packet(bytes: &[u8]) -> bool {
    bytes.len() <= MAX_BYTES && Group::from_bytes(bytes).is_some_and(|root| root.valid(0))
}

// Right-aligning the header makes the final slice available
// without moving any entries when a length grows from one to four bytes.
pub(crate) struct Builder {
    kind: u8,
    count: usize,
    offset: usize,
    data: Vec<u8>,
}

impl Builder {
    pub(crate) fn new(object: bool) -> Self {
        let mut data = Vec::with_capacity(128);
        data.resize(HEADER, 0);
        let kind = if object { OBJECT } else { LIST };
        data[HEADER - 3..].copy_from_slice(&[kind, 3, 0]);
        Self {
            kind,
            count: 0,
            offset: HEADER - 3,
            data,
        }
    }

    pub(crate) fn bytes(&self) -> &[u8] {
        &self.data[self.offset..]
    }

    fn header(&mut self) {
        let mut n = self.data.len() - HEADER + 3;
        let mut i = HEADER;
        if self.count <= 127 {
            i -= 1;
            self.data[i] = self.count as u8;
        } else {
            i -= 4;
            n += 3;
            self.data[i..i + 4].copy_from_slice(&((self.count as u32) | 0x8000_0000).to_be_bytes());
        }
        if n <= 127 {
            i -= 1;
            self.data[i] = n as u8;
        } else {
            i -= 4;
            self.data[i..i + 4].copy_from_slice(&(((n + 3) as u32) | 0x8000_0000).to_be_bytes());
        }
        self.offset = i - 1;
        self.data[self.offset] = self.kind;
    }

    pub(crate) fn append(
        &mut self,
        key: Option<&[u8]>,
        value: Value<'_>,
        preserve_signed: bool,
    ) -> bool {
        if let Some(name) = key {
            if Group::from_bytes(self.bytes()).is_some_and(|o| o.field(name).is_some()) {
                return false;
            }
        }
        self.write(key, value, preserve_signed)
    }

    // The message schema already supplies unique keys. Only arbitrary
    // builders need to search preceding fields for duplicate names.
    fn write(&mut self, key: Option<&[u8]>, value: Value<'_>, preserve_signed: bool) -> bool {
        if key.is_some() != (self.kind == OBJECT) || key.is_some_and(|k| k.len() > 255) {
            return false;
        }
        let extra = match value {
            Value::Text(s) | Value::Blob(s) => s.len(),
            Value::Group(g) => g.bytes.len(),
            _ => 0,
        };
        if self.data.len() + extra + key.map_or(0, |k| k.len() + 1) + 9 > i32::MAX as usize {
            return false;
        }
        let out = &mut self.data;
        if let Some(name) = key {
            out.push(name.len() as u8);
            out.extend_from_slice(name);
        }
        match value {
            Value::Null => out.push(0),
            Value::Boolean(b) => out.push(if b { 1 } else { 2 }),
            Value::Integer(x) if preserve_signed && x > u32::MAX as i128 => {
                out.push(0x81);
                out.extend_from_slice(&(x as i64).to_be_bytes());
            }
            Value::Integer(x) if preserve_signed => out.extend_from_slice(&[0x21, x as u8]),
            Value::Integer(x) => put_integer(out, x),
            Value::Single(x) => {
                out.push(0x62);
                out.extend_from_slice(&x.to_be_bytes());
            }
            Value::Double(x) => {
                out.push(0x82);
                out.extend_from_slice(&x.to_be_bytes());
            }
            Value::Text(s) | Value::Blob(s) => {
                let text = matches!(value, Value::Text(_));
                out.push(if text { 0xa0 } else { 0xc0 });
                put_length(out, s.len());
                out.extend_from_slice(s);
                if text {
                    out.push(0);
                }
            }
            Value::Group(g) => out.extend_from_slice(g.bytes),
        }
        self.count += 1;
        self.header();
        true
    }
}

pub(crate) trait Field: Copy + Default {
    fn encode(self) -> Value<'static>;
    fn decode(value: Value<'_>) -> Option<Self>;
}

macro_rules! numbers {
    ($($ty:ty),+) => {$(
        impl Field for $ty {
            fn encode(self) -> Value<'static> { Value::Integer(self.into()) }
            fn decode(value: Value<'_>) -> Option<Self> {
                let Value::Integer(n) = value else { return None };
                n.try_into().ok()
            }
        }
    )+};
}
numbers!(u8, u16, u32, i32);

impl Field for bool {
    fn encode(self) -> Value<'static> {
        Value::Boolean(self)
    }
    fn decode(value: Value<'_>) -> Option<Self> {
        let Value::Boolean(flag) = value else {
            return None;
        };
        Some(flag)
    }
}

impl Field for f32 {
    fn encode(self) -> Value<'static> {
        Value::Single(self)
    }
    fn decode(value: Value<'_>) -> Option<Self> {
        match value {
            Value::Single(x) => Some(x),
            Value::Double(x) => Some(x as f32),
            _ => None,
        }
    }
}

impl Field for f64 {
    fn encode(self) -> Value<'static> {
        Value::Double(self)
    }
    fn decode(value: Value<'_>) -> Option<Self> {
        match value {
            Value::Single(x) => Some(x.into()),
            Value::Double(x) => Some(x),
            _ => None,
        }
    }
}

// A Binn string has a trailing terminator. Legacy string fields end at
// the first NUL, while blobs must preserve every byte.
fn text_bytes(data: &[u8]) -> &[u8] {
    data.split(|b| *b == 0).next().unwrap_or_default()
}

impl<'a> Group<'a> {
    pub(crate) fn values(self) -> impl Iterator<Item = Value<'a>> {
        self.entries().map(|(_, value)| value)
    }
    pub(crate) fn get<T: Field>(self, key: &CStr) -> Option<T> {
        T::decode(self.field(key.to_bytes())?)
    }
    pub(crate) fn list(self, key: &CStr) -> Option<Self> {
        let Value::Group(child) = self.field(key.to_bytes())? else {
            return None;
        };
        (child.kind == LIST).then_some(child)
    }
    pub(crate) fn text(self, key: &CStr) -> Option<&'a [u8]> {
        let Value::Text(bytes) = self.field(key.to_bytes())? else {
            return None;
        };
        Some(text_bytes(bytes))
    }
    pub(crate) fn blob(self, key: &CStr) -> Option<&'a [u8]> {
        let Value::Blob(bytes) = self.field(key.to_bytes())? else {
            return None;
        };
        Some(bytes)
    }
    pub(crate) fn floats<const N: usize>(self) -> Option<[f32; N]> {
        let mut values = self.values();
        let mut out = [0.; N];
        for value in &mut out {
            *value = f32::decode(values.next()?)?;
        }
        Some(out)
    }
}

/// A finalized package cannot accept new fields after the header is fixed.
pub(crate) struct Packet(Builder);

impl Packet {
    pub(crate) fn bytes(&self) -> &[u8] {
        self.0.bytes()
    }
}

impl Builder {
    pub(crate) fn object() -> Self {
        Self::new(true)
    }
    pub(crate) fn list() -> Self {
        Self::new(false)
    }
    pub(crate) fn reader(&self) -> Group<'_> {
        Group::from_bytes(self.bytes()).expect("valid writer header")
    }
    fn put(&mut self, key: Option<&CStr>, value: Value<'_>) {
        debug_assert!(
            !key.is_some_and(|k| self.reader().field(k.to_bytes()).is_some()),
            "duplicate fixed field {key:?}"
        );
        assert!(
            self.write(key.map(CStr::to_bytes), value, false),
            "invalid wire field"
        );
    }
    pub(crate) fn set<T: Field>(&mut self, k: &CStr, x: T) {
        self.put(Some(k), x.encode())
    }
    pub(crate) fn text(&mut self, k: &CStr, value: &[u8]) {
        self.put(Some(k), Value::Text(text_bytes(value)))
    }
    pub(crate) fn blob(&mut self, k: &CStr, value: &[u8]) {
        self.put(Some(k), Value::Blob(value))
    }
    pub(crate) fn group(&mut self, k: &CStr, child: &Self) {
        self.put(Some(k), Value::Group(child.reader()))
    }
    pub(crate) fn push<T: Field>(&mut self, x: T) {
        self.put(None, x.encode())
    }
    pub(crate) fn push_text(&mut self, value: &[u8]) {
        self.put(None, Value::Text(text_bytes(value)))
    }
    pub(crate) fn push_object(&mut self, child: &Self) {
        self.put(None, Value::Group(child.reader()))
    }

    // Small fixed vectors (3, 4, 14 or 16 floats) are common in camera
    // and attachment messages. Both lengths fit in a single byte.
    pub(crate) fn floats<const N: usize>(&mut self, k: &CStr, values: &[f32; N]) {
        const {
            assert!(N * 5 + 3 <= 127);
        }
        let name = k.to_bytes();
        assert!(self.kind == OBJECT && name.len() <= 255);
        self.data.reserve(4 + name.len() + N * 5);
        self.data.push(name.len() as u8);
        self.data.extend_from_slice(name);
        self.data
            .extend_from_slice(&[LIST, (3 + 5 * N) as u8, N as u8]);
        for value in values {
            self.data.push(0x62);
            self.data.extend_from_slice(&value.to_be_bytes());
        }
        self.count += 1;
        self.header();
    }

    pub(crate) fn packet(mut self, kind: i8) -> Packet {
        assert_eq!(self.kind, OBJECT);
        let n = self.bytes().len() + 7;
        if n <= 127 {
            self.offset -= 7;
            self.data[self.offset..self.offset + 2].copy_from_slice(&[LIST, n as u8]);
        } else {
            self.offset -= 10;
            self.data[self.offset] = LIST;
            self.data[self.offset + 1..self.offset + 5]
                .copy_from_slice(&(((n + 3) as u32) | 0x8000_0000).to_be_bytes());
        }
        let i = if n <= 127 {
            self.offset + 2
        } else {
            self.offset + 5
        };
        self.data[i..i + 5].copy_from_slice(&[3, 0x21, 0, 0x21, kind as u8]);
        Packet(self)
    }
}

/// Check the exact datagram extent and the entire nested object before
/// passing a borrowed payload to any handler. Never trust an inner length.
pub(crate) fn packet(bytes: &[u8], limit: u16) -> Option<(u16, Group<'_>)> {
    if bytes.len() > MAX_BYTES {
        return None;
    }
    let root = Group::from_bytes(bytes)?;
    if root.kind != LIST || root.count != 3 {
        return None;
    }
    let mut it = root.entries();
    let (_, Value::Integer(0)) = it.next()? else {
        return None;
    };
    let (_, Value::Integer(tag)) = it.next()? else {
        return None;
    };
    let tag = u16::try_from(tag).ok()?;
    if tag >= limit || tag > 127 {
        return None;
    }
    let (_, Value::Group(body)) = it.next()? else {
        return None;
    };
    (it.bytes.is_empty() && body.kind == OBJECT && body.valid(1)).then_some((tag, body))
}

fn put_integer(out: &mut Vec<u8>, n: i128) {
    // Only negative values need a signed representation after compression.
    // One-byte source values retain the original sign tag (handled above).
    let (tag, width) = match n {
        0..=255 => (0x20, 1),
        256..=65535 => (0x40, 2),
        65536..=4294967295 => (0x60, 4),
        4294967296.. => (0x80, 8),
        -128..=-1 => (0x21, 1),
        -32768..=-129 => (0x41, 2),
        -2147483648..=-32769 => (0x61, 4),
        _ => (0x81, 8),
    };
    out.push(tag);
    out.extend_from_slice(&n.to_be_bytes()[16 - width..]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn package_lengths_cross_both_short_boundaries_in_place() {
        for size in 0..=256 {
            let mut body = Builder::object();
            let bytes = vec![77; size];
            body.blob(c"b", &bytes);
            let expected = body.bytes().len() + 7;
            let old = body.bytes().as_ptr();
            let frame = body.packet(4);
            assert_eq!(
                frame.bytes().len(),
                expected + if expected > 127 { 3 } else { 0 }
            );
            let (kind, read) = packet(frame.bytes(), 5).unwrap();
            assert_eq!(read.bytes.as_ptr(), old);
            assert_eq!(kind, 4);
            assert_eq!(read.blob(c"b"), Some(bytes.as_slice()));
            for at in 0..frame.bytes().len() {
                assert!(packet(&frame.bytes()[..at], 5).is_none())
            }
        }
    }
    #[test]
    fn header_checks_reject_malformed_bodies_tags_and_overruns() {
        for kind in [-1, 7, 127] {
            assert!(packet(Builder::object().packet(kind).bytes(), 7).is_none())
        }
        let mut writer = Builder::object();
        writer.text(c"name", b"abc\0def");
        writer.set(c"n", 256u16);
        let frame = writer.packet(0);
        let (_, r) = packet(frame.bytes(), 1).unwrap();
        assert_eq!(r.get::<u8>(c"n"), None);
        assert_eq!(r.text(c"name"), Some(b"abc".as_slice()));
        for (at, value) in [(0, OBJECT), (2, 4), (4, 1), (7, LIST), (9, 1), (10, 255)] {
            let mut bytes = frame.bytes().to_vec();
            bytes[at] = value;
            assert!(packet(&bytes, 1).is_none(), "byte {at}");
        }
    }
    #[test]
    fn long_header_counts_retain_all_positions_and_duplicate_keys_do_not_mutate() {
        let mut writer = Builder::new(false);
        for n in 0..256 {
            assert!(writer.append(None, Value::Integer(n), false));
            let doc = Group::from_bytes(writer.bytes()).unwrap();
            assert_eq!(doc.count, n as usize + 1);
            assert_eq!(
                doc.bytes.len(),
                2 * (n as usize + 1)
                    + if n >= 127 {
                        9
                    } else if n >= 62 {
                        6
                    } else {
                        3
                    }
            );
            assert!(doc.valid(0));
            assert_eq!(doc.integers().last(), Some(n as i32));
        }
        let mut object = Builder::new(true);
        assert!(object.append(
            Some(b"Pose"),
            Value::Group(Group::from_bytes(writer.bytes()).unwrap()),
            false
        ));
        let snapshot = object.bytes().to_vec();
        assert!(!object.append(Some(b"pose"), Value::Integer(32), false));
        assert_eq!(snapshot, object.bytes());
        assert!(valid_packet(&snapshot));
        assert!(
            matches!(Group::from_bytes(&snapshot).unwrap().field(b"POSE"),Some(Value::Group(x)) if x.count==256)
        );
        for end in 0..snapshot.len() {
            assert!(!valid_packet(&snapshot[..end]));
        }
    }

    #[test]
    fn lengths_and_counts_cannot_cross_parent_boundaries() {
        let a = [0xe0, 13, 2, 0xe2, 9, 1, 1, b'a', 0xa0, 1, b'X', 0, 1, 0];
        // No unused bytes may follow the top-level container.
        assert!(!valid_packet(&a));
        let mut packet = a[..13].to_vec();
        assert!(valid_packet(&packet));
        for (index, bad) in [
            (1, 12),
            (2, 1),
            (4, 7),
            (4, 10),
            (5, 0),
            (5, 3),
            (6, 10),
            (9, 3),
            (9, 128),
            (11, 2),
        ] {
            let before = packet[index];
            packet[index] = bad;
            assert!(!valid_packet(&packet), "offset {index}");
            packet[index] = before;
        }
        assert!(!valid_packet(&[LIST, 0xff, 0xff, 0xff, 0xff, 0]));
        assert!(!valid_packet(&[LIST, 6, 0xff, 0xff, 0xff, 0xff]));
    }

    #[test]
    fn stop_validation_at_a_bounded_depth() {
        let mut group = Builder::new(false);
        for n in 1..=33 {
            let mut outer = Builder::new(false);
            assert!(outer.append(
                None,
                Value::Group(Group::from_bytes(group.bytes()).unwrap()),
                false
            ));
            assert_eq!(valid_packet(outer.bytes()), n <= 32);
            group = outer;
        }
    }

    #[test]
    fn wire_float_bits_include_signed_zero_and_nan_payloads() {
        let mut group = Builder::new(false);
        for x in [0x8000_0000, 0x7fc0_0021, 1, 0xff80_0000] {
            assert!(group.append(None, Value::Single(f32::from_bits(x)), false));
        }
        let doc = Group::from_bytes(group.bytes()).unwrap();
        let bits: Vec<_> = doc
            .entries()
            .map(|(_, v)| {
                if let Value::Single(x) = v {
                    x.to_bits()
                } else {
                    panic!()
                }
            })
            .collect();
        assert_eq!(bits, [0x8000_0000, 0x7fc0_0021, 1, 0xff80_0000]);
    }
}
