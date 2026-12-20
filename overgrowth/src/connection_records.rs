// Copyright 2022 Wolfire Games LLC
// SPDX-License-Identifier: Apache-2.0
//! Editor and save records. All integers are little endian and have no
//! alignment padding on the wire. Attachment names may contain zero bytes.
#![forbid(unsafe_code)]

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Layout {
    One,
    Ids,
    Nav,
    Items,
}

fn int(bytes: &[u8]) -> Option<i32> {
    Some(i32::from_le_bytes(bytes.first_chunk().copied()?))
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Attachment<'a> {
    pub id: i32,
    pub mirrored: i32,
    pub kind: i32,
    pub name: &'a [u8],
}

impl<'a> Attachment<'a> {
    pub fn read(bytes: &'a [u8]) -> Option<(Self, &'a [u8])> {
        let (header, bytes) = bytes.split_first_chunk::<16>()?;
        let length = usize::try_from(int(&header[12..])?).ok()?;
        let (name, rest) = bytes.split_at_checked(length)?;
        Some((
            Self {
                id: int(header)?,
                mirrored: int(&header[4..])?,
                kind: int(&header[8..])?,
                name,
            },
            rest,
        ))
    }

    pub fn write(&self, out: &mut Vec<u8>) {
        for word in [self.id, self.mirrored, self.kind, self.name.len() as i32] {
            out.extend_from_slice(&word.to_le_bytes());
        }
        out.extend_from_slice(self.name);
    }
}

impl Layout {
    /// Validate the *entire* field before allocating a vector, translating IDs
    /// or changing any existing connections. Writer appends are allowed, so
    /// a prefix can be consumed without rewriting any following fields.
    pub fn records(self, bytes: &[u8]) -> Option<(usize, &[u8])> {
        if self == Self::One {
            return Some((1, bytes.get(..4)?));
        }
        let count = usize::try_from(int(bytes)?).ok()?;
        let data = &bytes[4..];
        let len = match self {
            Self::One => unreachable!(),
            Self::Ids => count.checked_mul(4)?,
            Self::Nav => count.checked_mul(12)?,
            Self::Items => {
                if count > data.len() / 16 {
                    return None;
                }
                let mut rest = data;
                for _ in 0..count {
                    rest = Attachment::read(rest)?.1;
                }
                data.len() - rest.len()
            }
        };
        Some((count, data.get(..len)?))
    }

    /// Only the leading word names an object. Never translate attachment
    /// names, mirrored flags, connection types or path costs that look like IDs.
    pub fn remap(self, data: &mut [u8], map: impl Fn(i32) -> i32) -> bool {
        let Some((count, _)) = self.records(data) else {
            return false;
        };
        let mut at = if self == Self::One { 0 } else { 4 };
        for _ in 0..count {
            let record = &mut data[at..];
            let id = int(record).unwrap();
            record[..4].copy_from_slice(&map(id).to_le_bytes());
            at += match self {
                Self::One | Self::Ids => 4,
                Self::Nav => 12,
                Self::Items => 16 + int(&record[12..]).unwrap() as usize,
            };
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ints(words: &[i32]) -> Vec<u8> {
        words.iter().flat_map(|n| n.to_le_bytes()).collect()
    }

    #[test]
    fn map_references_without_changing_flags_or_trailing_fields() {
        for (layout, before, after) in [
            (Layout::One, &[11, 11][..], &[12, 11][..]),
            (Layout::Ids, &[2, 11, -1, 11], &[2, 12, 0, 11]),
            (
                Layout::Nav,
                &[2, 11, 11, 11, 5, 6, 7],
                &[2, 12, 11, 11, 6, 6, 7],
            ),
        ] {
            let mut bytes = ints(before);
            assert!(layout.remap(&mut bytes, |n| n + 1));
            assert_eq!(bytes, ints(after));
        }
    }

    #[test]
    fn items_promote_only_ids_and_preserve_binary_names() {
        let mut bytes = ints(&[2]);
        let mut item = Attachment {
            id: 9,
            mirrored: 1,
            kind: 9,
            name: b"b\0elt",
        };
        item.write(&mut bytes);
        item.name = b"";
        item.write(&mut bytes);
        for n in 0..bytes.len() {
            let mut short = bytes[..n].to_owned();
            assert!(!Layout::Items.remap(&mut short, |_| panic!("partially read a group")));
            assert_eq!(short, bytes[..n]);
        }
        assert!(Layout::Items.remap(&mut bytes, |v| v * 2));
        item.id = 18;
        let (first, rest) = Attachment::read(&bytes[4..]).unwrap();
        assert_eq!(
            first,
            Attachment {
                name: b"b\0elt",
                ..item
            }
        );
        assert_eq!(Attachment::read(rest), Some((item, &[][..])));
    }

    #[test]
    fn reject_negative_oversize_and_truncated_arrays_before_modification() {
        for layout in [Layout::Ids, Layout::Nav, Layout::Items] {
            for count in [-1, i32::MAX, 1] {
                assert!(layout.records(&ints(&[count])).is_none());
                let mut bytes = ints(&[1, 5, 0, 1, count]);
                assert!(!Layout::Items.remap(&mut bytes, |_| panic!("bad name length")));
            }
            assert_eq!(layout.records(&ints(&[0])), Some((0, &[][..])));
        }
    }
}
