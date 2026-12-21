// SPDX-License-Identifier: Apache-2.0
//! FZX v1. Labels have byte lengths, so a float following a label need
//! not be aligned. Validate the complete file before publishing its objects.
#![forbid(unsafe_code)]

const HEADER: &[u8; 8] = b"\xd3FZX\r\n \n";
const FOOTER: &[u8; 3] = b"FZX";
const MIN_RECORD: usize = 4 + 10 * 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub(super) enum Error {
    Read = 1,
    Short,
    Header,
    Version,
    Footer,
    Size,
    Label,
}

#[derive(Debug)]
pub(super) struct Part<'a> {
    pub label: &'a [u8],
    pub rotation: [f32; 4],
    pub location: [f32; 3],
    pub scale: [f32; 3],
}

fn word(bytes: &mut &[u8]) -> Result<[u8; 4], Error> {
    let (word, rest) = bytes.split_first_chunk().ok_or(Error::Size)?;
    *bytes = rest;
    Ok(*word)
}

fn vector<const N: usize>(bytes: &mut &[u8]) -> Result<[f32; N], Error> {
    let mut v = [0.; N];
    for n in &mut v {
        *n = f32::from_le_bytes(word(bytes)?);
    }
    Ok(v)
}

pub(super) fn parse(data: &[u8]) -> Result<Vec<Part<'_>>, Error> {
    if data.len() < HEADER.len() {
        return Err(Error::Short);
    }
    if !data.starts_with(HEADER) {
        return Err(Error::Header);
    }
    let mut bytes = &data[HEADER.len()..];
    if i32::from_le_bytes(word(&mut bytes)?) != 1 {
        return Err(Error::Version);
    }
    bytes = bytes.strip_suffix(FOOTER).ok_or(Error::Footer)?;
    let (payload, size) = bytes.split_last_chunk().ok_or(Error::Size)?;
    bytes = payload;
    if u32::from_le_bytes(*size) as usize != data.len() - 7 {
        return Err(Error::Size);
    }
    let count = u32::from_le_bytes(word(&mut bytes)?) as usize;
    if count > bytes.len() / MIN_RECORD {
        return Err(Error::Size);
    }
    let mut parts = Vec::with_capacity(count);
    for _ in 0..count {
        let len = u32::from_le_bytes(word(&mut bytes)?) as usize;
        if len > 255 {
            return Err(Error::Label);
        }
        let label = bytes.split_off(..len).ok_or(Error::Size)?;
        parts.push(Part {
            label: label.split(|&b| b == 0).next().unwrap_or_default(),
            rotation: vector(&mut bytes)?,
            location: vector(&mut bytes)?,
            scale: vector(&mut bytes)?,
        });
    }
    // The original loader ignores unused bytes before the length trailer.
    Ok(parts)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn example() -> Vec<u8> {
        let mut data = HEADER.to_vec();
        for n in [1u32, 1, 3] {
            data.extend(n.to_le_bytes());
        }
        data.extend(b"paw");
        for x in 1..=10 {
            data.extend((x as f32).to_le_bytes())
        }
        data.extend((data.len() as u32).to_le_bytes());
        data.extend(FOOTER);
        data
    }

    #[test]
    fn unaligned_transform_and_every_truncation() {
        let data = example();
        let parts = parse(&data).unwrap();
        assert_eq!(parts[0].label, b"paw");
        assert_eq!(parts[0].rotation, [1., 2., 3., 4.]);
        assert_eq!(parts[0].location, [5., 6., 7.]);
        assert_eq!(parts[0].scale, [8., 9., 10.]);
        for len in 0..data.len() {
            assert!(parse(&data[..len]).is_err(), "{len}");
        }
    }
    #[test]
    fn bad_counts_and_label_lengths_are_rejected_before_resize() {
        for (at, value, err) in [
            (12, u32::MAX, Error::Size),
            (16, 256, Error::Label),
            (16, 4, Error::Size),
            (8, 2, Error::Version),
        ] {
            let mut data = example();
            data[at..at + 4].copy_from_slice(&value.to_le_bytes());
            assert_eq!(parse(&data).unwrap_err(), err);
        }
    }
}
