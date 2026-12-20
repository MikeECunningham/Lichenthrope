// Copyright 2022 Wolfire Games LLC
// SPDX-License-Identifier: Apache-2.0
//! Narrow owner boundary between editor fields and the save format.
//! The vector allocator owns lengths and attachment string lifetimes.
//! No destination is resized until all records in a field are valid.
use super::connection_records::{Attachment, Layout};
use crate::{
    Ptr,
    text::EngineText,
    view::{self, records::connections::DATA, vector::Ops},
};
const PAYLOAD: usize = 8;

#[repr(C)]
struct Item {
    id: i32,
    kind: i32,
    name: EngineText,
    mirrored: i32,
}

unsafe fn read_plain<const N: usize>(field: Ptr, out: Ptr, layout: Layout) {
    unsafe {
        let bytes = view::elements::<1>(field.add(PAYLOAD)).read_slice();
        let Some((count, data)) = layout.records(bytes) else {
            return;
        };
        Ops::plain(N).resize(out, count as u64);
        let dest = view::elements::<N>(out).write_slice::<[u8; N]>();
        dest.as_flattened_mut().copy_from_slice(data);
    }
}

unsafe fn append(field: Ptr, count: usize, data: &[u8]) {
    let Ok(count) = i32::try_from(count) else {
        return;
    };
    unsafe {
        let v = field.add(PAYLOAD);
        let old = view::elements::<1>(v).len() as usize;
        let Some(len) = old
            .checked_add(4)
            .and_then(|n| n.checked_add(data.len()))
            .filter(|&n| n <= i32::MAX as usize)
        else {
            return;
        };
        Ops::plain(1).resize(v, len as u64);
        let tail = &mut view::elements::<1>(v).write_slice::<u8>()[old..];
        tail[..4].copy_from_slice(&count.to_le_bytes());
        tail[4..].copy_from_slice(data);
    }
}

unsafe fn write_plain<const N: usize>(field: Ptr, input: Ptr) {
    unsafe {
        let data = view::elements::<N>(input).read_slice::<[u8; N]>();
        append(field, data.len(), data.as_flattened());
    }
}

pub(crate) unsafe fn read_ids(field: Ptr, out: Ptr) {
    unsafe { read_plain::<4>(field, out, Layout::Ids) }
}
pub(crate) unsafe fn write_ids(field: Ptr, input: Ptr) {
    unsafe { write_plain::<4>(field, input) }
}
pub(crate) unsafe fn read_nav(field: Ptr, out: Ptr) {
    unsafe { read_plain::<12>(field, out, Layout::Nav) }
}
pub(crate) unsafe fn write_nav(field: Ptr, input: Ptr) {
    unsafe { write_plain::<12>(field, input) }
}
pub(crate) unsafe fn read_items(field: Ptr, out: Ptr) {
    unsafe {
        let bytes = view::elements::<1>(field.add(PAYLOAD)).read_slice();
        let Some((count, mut data)) = Layout::Items.records(bytes) else {
            return;
        };
        DATA.resize(out, count as u64);
        for dst in view::elements::<48>(out).write_slice::<Item>() {
            let (item, rest) = Attachment::read(data).unwrap();
            dst.id = item.id;
            dst.mirrored = item.mirrored;
            dst.kind = item.kind;
            dst.name.set(item.name);
            data = rest;
        }
    }
}
pub(crate) unsafe fn write_items(field: Ptr, input: Ptr) {
    unsafe {
        let items = view::elements::<48>(input).read_slice::<Item>();
        let mut bytes = Vec::with_capacity(items.len() * 16);
        for item in items {
            Attachment {
                id: item.id,
                kind: item.kind,
                mirrored: item.mirrored,
                name: item.name.bytes(),
            }
            .write(&mut bytes);
        }
        append(field, items.len(), &bytes);
    }
}

#[test]
fn item_fields_keep_owned_names_when_buffer_is_replaced() {
    use crate::NULL;
    let mut data = [NULL; 4];
    let mut source = [NULL; 3];
    let mut destination = [NULL; 3];
    let field = data.as_mut_ptr().cast::<u8>();
    let src = source.as_mut_ptr().cast();
    let dst = destination.as_mut_ptr().cast();
    unsafe {
        DATA.resize(src, 2);
        let names = [b"Left\0arm".as_slice(), b"a much longer attachment name"];
        for (i, item) in view::elements::<48>(src)
            .write_slice::<Item>()
            .iter_mut()
            .enumerate()
        {
            item.id = 100 + i as i32;
            item.kind = 4;
            item.mirrored = i as i32;
            item.name.set(names[i]);
        }
        write_items(field, src);
        DATA.free(src);
        read_items(field, dst);
        Ops::plain(1).resize(field.add(PAYLOAD), 9);
        read_items(field, dst);
        Ops::plain(1).free(field.add(PAYLOAD));
        let items = view::elements::<48>(dst).read_slice::<Item>();
        assert_eq!(items.len(), 2);
        for (i, item) in items.iter().enumerate() {
            assert_eq!(
                (item.id, item.kind, item.mirrored, item.name.bytes()),
                (100 + i as i32, 4, i as i32, names[i])
            );
        }
        DATA.free(dst);
    }
}
