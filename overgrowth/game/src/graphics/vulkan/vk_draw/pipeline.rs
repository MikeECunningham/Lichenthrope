// Copyright Overgrowth Online contributors (crxhvrd)
// SPDX-License-Identifier: Apache-2.0
//! Version 2 graphics pipeline records. These describe GPU state only.
//! The shader identifier is an arbitrary byte string, as in the SDK.
use std::io::Write;

pub(super) const ATTACHMENTS: usize = 8;
pub(super) const BINDINGS: usize = 15;
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq, Hash)]
#[repr(C)]
pub(super) struct Key {
    pub program: u64,
    pub vertex: u64,
    pub color_formats: [u32; ATTACHMENTS],
    pub depth_format: u32,
    pub num_color: u32,
    pub samples: u32,
    pub topology: u32,
    pub polygon_mode: u32,
    pub blend: u32,
    pub blend_alpha_dst: u32,
    pub write_masks: u32,
    pub alpha_to_coverage: u32,
    // Key comparison and hashing include the final word.
    pub tail: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
pub(crate) struct Attribute {
    pub location: u32,
    pub binding: u32,
    pub size: i32,
    pub kind: u32,
    pub normalized: bool,
    pub offset: u32,
}
impl Attribute {
    fn fields(self) -> [u32; 6] {
        [
            self.location,
            self.binding,
            self.size as u32,
            self.kind,
            self.normalized as u32,
            self.offset,
        ]
    }
}
const _: () = {
    assert!(size_of::<Key>() == 88);
    assert!(std::mem::offset_of!(Key, depth_format) == 48);
    assert!(std::mem::offset_of!(Key, alpha_to_coverage) == 80);
    assert!(size_of::<Attribute>() == 24);
    assert!(std::mem::offset_of!(Attribute, normalized) == 16);
    assert!(std::mem::offset_of!(Attribute, offset) == 20);
};

pub(super) struct Record<'a> {
    pub name: &'a [u8],
    pub flags: u32,
    pub key: Key,
    pub attributes: Vec<Attribute>,
    pub divisors: [u32; BINDINGS],
}

/// Parse the decimal prefix like strtoul(value, nullptr, 10) followed
/// by narrowing to 32 bits, including its unsigned overflow convention.
fn number(input: &[u8]) -> u32 {
    let mut bytes = input
        .iter()
        .copied()
        .skip_while(|byte| matches!(byte, 9..=13 | 32))
        .peekable();
    let negative = bytes.peek() == Some(&b'-');
    if negative || bytes.peek() == Some(&b'+') {
        bytes.next();
    }
    let mut value = 0u64;
    for c in bytes.take_while(u8::is_ascii_digit) {
        let Some(n) = value
            .checked_mul(10)
            .and_then(|v| v.checked_add((c - b'0') as u64))
        else {
            return u32::MAX;
        };
        value = n;
    }
    if negative {
        value.wrapping_neg() as u32
    } else {
        value as u32
    }
}
fn split<const N: usize>(bytes: &[u8], sep: u8) -> Option<[&[u8]; N]> {
    let mut values = bytes.split(|&b| b == sep);
    let mut fields = [b"".as_slice(); N];
    for item in &mut fields {
        *item = values.next()?;
    }
    values.next().is_none().then_some(fields)
}
pub(super) fn decode(line: &[u8], fsaa: i32) -> Option<Record<'_>> {
    let f = split::<16>(line, b'|')?;
    if f[0] != b"2" || f[1] != if fsaa > 1 { b"M" } else { b"1" } {
        return None;
    }
    let mut key = Key::default();
    // Older records have fewer color attachments. Leave missing ones at zero.
    for (index, field) in f[4].split(|&c| c == b',').enumerate() {
        *key.color_formats.get_mut(index)? = number(field);
    }
    key.depth_format = number(f[5]);
    key.num_color = number(f[6]);
    if key.num_color > ATTACHMENTS as u32 {
        return None;
    }
    key.samples = if f[7] == b"S" {
        fsaa as u32
    } else {
        number(f[7])
    };
    key.topology = number(f[8]);
    key.polygon_mode = number(f[9]);
    key.blend = number(f[10]);
    key.blend_alpha_dst = number(f[11]);
    key.write_masks = number(f[12]);
    key.alpha_to_coverage = number(f[13]);
    let mut attributes = Vec::new();
    if !f[14].is_empty() {
        for fields in f[14].split(|&c| c == b';') {
            let [location, binding, size, kind, norm, offset] =
                split::<6>(fields, b':')?.map(number);
            attributes.push(Attribute {
                location,
                binding,
                size: size as i32,
                kind,
                normalized: norm != 0,
                offset,
            });
        }
    }
    Some(Record {
        name: f[3],
        flags: number(f[2]),
        key,
        attributes,
        divisors: split::<BINDINGS>(f[15], b',')?.map(number),
    })
}

fn sequence(bytes: &mut Vec<u8>, values: &[u32]) {
    for (i, value) in values.iter().enumerate() {
        if i != 0 {
            bytes.push(b',');
        }
        let _ = write!(bytes, "{value}");
    }
}

pub(super) fn encode(
    name: &[u8],
    flags: u32,
    key: &Key,
    attributes: impl Iterator<Item = Attribute>,
    divisors: &[u32; BINDINGS],
    fsaa: i32,
) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(name.len() + 192);
    let _ = write!(bytes, "2|{}|{flags}|", if fsaa > 1 { 'M' } else { '1' });
    bytes.extend_from_slice(name);
    bytes.push(b'|');
    sequence(&mut bytes, &key.color_formats);
    let _ = write!(bytes, "|{}|{}|", key.depth_format, key.num_color);
    if fsaa > 1 && key.samples == fsaa as u32 {
        bytes.push(b'S');
    } else {
        let _ = write!(bytes, "{}", key.samples);
    }
    let _ = write!(
        bytes,
        "|{}|{}|{}|{}|{}|{}|",
        key.topology,
        key.polygon_mode,
        key.blend,
        key.blend_alpha_dst,
        key.write_masks,
        key.alpha_to_coverage
    );
    for (i, attribute) in attributes.enumerate() {
        if i != 0 {
            bytes.push(b';');
        }
        let _ = write!(
            bytes,
            "{}:{}:{}:{}:{}:{}",
            attribute.location,
            attribute.binding,
            attribute.size,
            attribute.kind,
            attribute.normalized as u8,
            attribute.offset
        );
    }
    bytes.push(b'|');
    sequence(&mut bytes, divisors);
    bytes
}

pub(super) fn vertex_hash(
    attributes: impl Iterator<Item = Attribute>,
    divisors: &[u32; BINDINGS],
) -> u64 {
    // Never include padding beside normalized. Equal vertex formats must
    // hash identically across driver versions and compiler optimizations.
    attributes
        .flat_map(Attribute::fields)
        .chain(divisors.iter().copied())
        .flat_map(u32::to_le_bytes)
        .fold(1469598103934665603, |h, c| {
            (h ^ c as u64).wrapping_mul(1099511628211)
        })
}
