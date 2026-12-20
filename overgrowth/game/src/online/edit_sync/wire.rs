// Copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0
//! Build-mode messages. Field data borrows the incoming packet until the
//! entire message has been accepted, including nested groups and lengths.
//! The outer protocol uses the original little-endian byte layout.
#![forbid(unsafe_code)]

#[derive(Debug, PartialEq, Eq)]
pub(super) struct Description<'a> {
    pub(super) fields: Vec<(u32, &'a [u8])>,
    pub(super) children: Vec<Self>,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) struct Change<'a> {
    pub(super) kind: u8,
    pub(super) id: i32,
    pub(super) bytes: &'a [u8],
}

struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn word(&mut self) -> Option<u32> {
        let (word, rest) = self.0.split_first_chunk()?;
        self.0 = rest;
        Some(u32::from_le_bytes(*word))
    }

    fn bytes(&mut self) -> Option<&'a [u8]> {
        let n = self.word()? as usize;
        self.0.split_off(..n)
    }

    fn count(&mut self, max: usize, min_size: usize) -> Option<usize> {
        let n = self.word()? as usize;
        (n <= max && n <= self.0.len() / min_size).then_some(n)
    }

    fn description(&mut self, depth: u8) -> Option<Description<'a>> {
        if depth > 16 {
            return None;
        }
        let count = self.count(4096, 8)?;
        let mut fields = Vec::with_capacity(count);
        for _ in 0..count {
            let tag = self.word()?;
            let bytes = self.bytes()?;
            if let Some(layout) = super::reference_layout(tag) {
                layout.records(bytes)?;
            }
            fields.push((tag, bytes));
        }
        let n = self.count(65_536, 8)?;
        // Grow only for complete children. Nested headers should never
        // reserve the same remaining packet's worth of storage per level.
        let mut children = Vec::new();
        for _ in 0..n {
            children.push(self.description(depth + 1)?);
        }
        Some(Description { fields, children })
    }
}

pub(super) fn description(bytes: &[u8]) -> Option<Description<'_>> {
    let mut reader = Reader(bytes);
    let desc = reader.description(0)?;
    reader.0.is_empty().then_some(desc)
}

pub(super) fn changes(bytes: &[u8]) -> Option<Vec<Change<'_>>> {
    let mut reader = Reader(bytes);
    let n = reader.count(100_000, 9)?;
    let mut changes = Vec::with_capacity(n);
    for _ in 0..n {
        let kind = *reader.0.split_off_first()?;
        if !(super::K_CHANGED..=super::K_RESTORE).contains(&kind) {
            return None;
        }
        let id = reader.word()? as i32;
        let bytes = reader.bytes()?;
        changes.push(Change { kind, id, bytes });
    }
    reader.0.is_empty().then_some(changes)
}

#[derive(Default)]
pub(super) struct Writer(pub(super) Vec<u8>);
impl Writer {
    fn count(&mut self, n: usize) {
        self.0.extend_from_slice(&(n as u32).to_le_bytes());
    }

    fn record(&mut self, tag: u32, data: &[u8]) {
        self.0.extend_from_slice(&tag.to_le_bytes());
        self.count(data.len());
        self.0.extend_from_slice(data);
    }

    /// Group traversal is preorder. Each node header is followed by its
    /// child nodes in the same order as the editor's child vector.
    pub(super) fn node<'a>(
        &mut self,
        fields: impl ExactSizeIterator<Item = (u32, &'a [u8])>,
        children: usize,
    ) {
        self.count(fields.len());
        for (tag, data) in fields {
            self.record(tag, data);
        }
        self.count(children);
    }
}

pub(super) fn pack<'a>(changes: impl ExactSizeIterator<Item = Change<'a>>) -> Vec<u8> {
    let mut writer = Writer::default();
    writer.count(changes.len());
    for change in changes {
        writer.0.push(change.kind);
        writer.record(change.id as u32, change.bytes);
    }
    writer.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn complete_group_is_required_before_restoring_any_fields() {
        let mut group = Writer::default();
        let id = super::super::EDF_ID;
        group.node([(id, 95i32.to_le_bytes().as_slice())].into_iter(), 2);
        group.node(std::iter::empty(), 0);
        group.node([(999, b"\0payload".as_slice())].into_iter(), 0);
        let desc = description(&group.0).unwrap();
        assert_eq!(desc.fields[0], (id, 95i32.to_le_bytes().as_slice()));
        assert!(desc.children[0].fields.is_empty());
        assert_eq!(desc.children[1].fields[0].1, b"\0payload");
        for n in 0..group.0.len() {
            assert!(description(&group.0[..n]).is_none());
        }
        group.0.push(0);
        assert!(description(&group.0).is_none());
    }

    #[test]
    fn size_and_depth_limits_apply_to_all_nodes() {
        let mut group = Writer::default();
        for _ in 0..16 {
            group.node(std::iter::empty(), 1);
        }
        group.node(std::iter::empty(), 0);
        assert!(description(&group.0).is_some());
        group.0[16 * 8 + 4] = 1;
        group.node(std::iter::empty(), 0);
        assert!(description(&group.0).is_none());
        for bad in [[u32::MAX, 0], [0, 65_536], [4096, 0]] {
            assert!(
                description(
                    &bad.into_iter()
                        .flat_map(u32::to_le_bytes)
                        .collect::<Vec<_>>()
                )
                .is_none()
            );
        }
        let mut bad = Writer::default();
        bad.node(
            [(super::super::EDF_ITEM_CONNECTIONS, b"\x01\0\0\0".as_slice())].into_iter(),
            0,
        );
        assert!(description(&bad.0).is_none());
    }

    #[test]
    fn batch_encoding_matches_signed_ids_binary_bytes_and_type_range() {
        let mut bytes = pack(
            [Change {
                kind: 2,
                id: -2,
                bytes: b"a\0b",
            }]
            .into_iter(),
        );
        assert_eq!(
            bytes,
            [1, 0, 0, 0, 2, 254, 255, 255, 255, 3, 0, 0, 0, 97, 0, 98]
        );
        assert_eq!(changes(&bytes).unwrap()[0].id, -2);
        for n in 0..bytes.len() {
            assert!(changes(&bytes[..n]).is_none());
        }
        for kind in 0..=u8::MAX {
            bytes[4] = kind;
            assert_eq!(changes(&bytes).is_some(), (1..=6).contains(&kind));
        }
        bytes[4] = 1;
        bytes.push(0);
        assert!(changes(&bytes).is_none());
    }
}
