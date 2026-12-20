// Copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0
//! Materialize validated build messages at the engine's storage boundary.
use super::{
    EDF_ENTITY_TYPE, EDF_GI_COEFFICIENTS, ENTITY_DESCRIPTION_CHILDREN as CHILDREN,
    ENTITY_DESCRIPTION_FIELD_DATA as DATA, ENTITY_DESCRIPTION_FIELDS as FIELDS, ENTRY_BYTES,
    ENTRY_ID, ENTRY_KIND, REFLECTION_CAPTURE_OBJECT, descriptions, ffi, wire,
};
use crate::{
    Ptr, Storage,
    text::{self, EngineText},
    view::{
        self,
        records::{self, online::CHANGES},
    },
};

unsafe fn encode(desc: Ptr, skip_rendered: bool) -> Vec<u8> {
    let mut writer = wire::Writer::default();
    unsafe {
        descriptions(desc, |node| {
            let fields = view::elements::<32>(node.add(FIELDS));
            let children = view::elements::<48>(node.add(CHILDREN)).len() as usize;
            let entries = || {
                fields.iter().map(|f| {
                    (
                        f.cast::<u32>().read(),
                        view::elements::<1>(f.add(DATA)).read_slice::<u8>(),
                    )
                })
            };
            // GI readback is local to each renderer. Including these
            // coefficients in object comparisons causes endless edits.
            if skip_rendered
                && entries().any(|(tag, bytes)| {
                    tag == EDF_ENTITY_TYPE
                        && bytes.starts_with(&REFLECTION_CAPTURE_OBJECT.to_le_bytes())
                })
            {
                let filtered: Vec<_> = entries()
                    .filter(|(tag, _)| *tag != EDF_GI_COEFFICIENTS)
                    .collect();
                writer.node(filtered.into_iter(), children);
            } else {
                writer.node(entries(), children);
            }
        });
    }
    writer.0
}

unsafe fn apply(node: Ptr, desc: wire::Description<'_>) {
    unsafe {
        records::FIELD.resize(node.add(FIELDS), desc.fields.len() as u64);
        for (dst, (tag, bytes)) in view::elements::<32>(node.add(FIELDS))
            .iter()
            .zip(desc.fields)
        {
            dst.cast::<u32>().write(tag);
            records::BYTE.resize(dst.add(DATA), bytes.len() as u64);
            view::elements::<1>(dst.add(DATA))
                .write_slice::<u8>()
                .copy_from_slice(bytes);
        }
        records::ENTITY.resize(node.add(CHILDREN), desc.children.len() as u64);
        for (child, source) in view::elements::<48>(node.add(CHILDREN))
            .iter()
            .zip(desc.children)
        {
            apply(child, source);
        }
    }
}

pub(crate) unsafe fn edit_sync_pack_desc(desc: Ptr, output: Ptr) {
    unsafe {
        (*output.cast::<EngineText>()).set(&encode(desc, false));
    }
}
pub(crate) unsafe fn edit_sync_unpack_desc(input: Ptr, desc: Ptr) -> bool {
    unsafe {
        let Some(data) = wire::description(text::bytes(input)) else {
            return false;
        };
        apply(desc, data);
        true
    }
}
pub(crate) unsafe fn edit_sync_pack(output: Ptr, entries: Ptr) -> Ptr {
    unsafe {
        let mut bytes =
            wire::pack(
                view::elements::<40>(entries)
                    .iter()
                    .map(|entry| wire::Change {
                        kind: entry.add(ENTRY_KIND).read(),
                        id: entry.add(ENTRY_ID).cast::<i32>().read(),
                        bytes: text::bytes(entry.add(ENTRY_BYTES)),
                    }),
            );
        text::from_bytes(output, bytes.as_mut_ptr(), bytes.len() as u64);
        output
    }
}
pub(crate) unsafe fn edit_sync_unpack(input: Ptr, entries: Ptr) -> bool {
    unsafe {
        let Some(changes) = wire::changes(text::bytes(input)) else {
            return false;
        };
        CHANGES.resize(entries, changes.len() as u64);
        for (dst, change) in view::elements::<40>(entries).iter().zip(changes) {
            dst.add(ENTRY_KIND).write(change.kind);
            dst.add(ENTRY_ID).cast::<i32>().write(change.id);
            (*dst.add(ENTRY_BYTES).cast::<EngineText>()).set(change.bytes);
        }
        true
    }
}
pub(crate) unsafe fn edit_sync_describe_one(output: Ptr, _this: Ptr, obj: Ptr) -> Ptr {
    unsafe {
        let storage = std::pin::pin!(Storage::<48>::new(Some(records::release)));
        let desc = storage.create(|dst| records::init(dst));
        ffi::object_get_desc(obj, desc);
        let mut bytes = encode(desc, true);
        text::from_bytes(output, bytes.as_mut_ptr(), bytes.len() as u64);
        output
    }
}

#[test]
fn remap_group_and_filter_only_local_lighting() {
    use super::{EDF_CONNECTIONS, EDF_ID, map_ids};
    let object = REFLECTION_CAPTURE_OBJECT.to_le_bytes();
    let id = 14i32.to_le_bytes();
    let child = 23i32.to_le_bytes();
    let mut links = 1i32.to_le_bytes().to_vec();
    links.extend_from_slice(&child);
    let fields = [
        (EDF_ID, id.as_slice()),
        (EDF_CONNECTIONS, links.as_slice()),
        (EDF_GI_COEFFICIENTS, b"keep"),
    ];
    let mut group = wire::Writer::default();
    group.node(fields.into_iter(), 1);
    group.node(
        [
            (EDF_ID, child.as_slice()),
            (EDF_ENTITY_TYPE, object.as_slice()),
            (EDF_GI_COEFFICIENTS, b"skip"),
        ]
        .into_iter(),
        0,
    );
    unsafe {
        let storage = std::pin::pin!(Storage::<48>::new(Some(records::release)));
        let desc = storage.create(|dst| records::init(dst));
        apply(desc, wire::description(&group.0).unwrap());
        assert_eq!(encode(desc, false), group.0);
        map_ids(desc, |id| id + 100);
        let encoded = encode(desc, true);
        let data = wire::description(&encoded).unwrap();
        assert_eq!(data.fields[0].1, 114i32.to_le_bytes());
        assert_eq!(&data.fields[1].1[4..], &123i32.to_le_bytes());
        assert_eq!(data.fields[2].1, b"keep");
        assert_eq!(data.children[0].fields.len(), 2);
        assert_eq!(data.children[0].fields[0].1, 123i32.to_le_bytes());
    }
}
