// SPDX-License-Identifier: Apache-2.0
//! Fur is stitched to seams of the undeformed body mesh. Reuse that stitching
//! across spawn and costume changes. Always gather weights, texture coordinates
//! and tangent frames from this character, even for a cached layout.
use super::*;
use crate::{graphics::topology::Cache, view::element::Ops};
use std::sync::Mutex;

static LAYOUTS: Mutex<Cache<5, Layout>> = Mutex::new(Cache::new());
struct Layout {
    geometry: [Box<[u32]>; 3],
    attachments: Box<[u32]>,
}
const MESH: [usize; 3] = [MODEL_VERTICES, MODEL_FACES, MODEL_TEX_COORDS2];

unsafe fn words<'a>(model: Ptr, field: usize) -> &'a [u32] {
    unsafe { view::elements::<4>(model.add(field)).read_slice() }
}

unsafe fn replace(dst: Ptr, data: &[u32]) {
    unsafe {
        Ops::plain(4).resize(dst, data.len() as u64);
        view::elements::<4>(dst)
            .write_slice::<u32>()
            .copy_from_slice(data);
    }
}

unsafe fn inputs<'a>(body: Ptr, coat: Ptr) -> [&'a [u32]; 5] {
    unsafe {
        [
            words(body, MODEL_VERTICES),
            words(body, MODEL_FACES),
            std::slice::from_raw_parts(body.add(MODEL_OLD_CENTER).cast(), 3),
            words(coat, MODEL_VERTICES),
            words(coat, MODEL_FACES),
        ]
    }
}

// The caller owns the freshly allocated target. Neither of the source
// models aliases it. The cache only owns copies of plain CPU arrays.
pub(super) unsafe fn recover(rig: Ptr, body: Ptr, coat: Ptr) -> bool {
    unsafe {
        let mut known = LAYOUTS.lock().unwrap();
        let Some(layout) = known.get(inputs(body, coat)) else {
            return false;
        };
        for (field, data) in MESH.into_iter().zip(&layout.geometry) {
            replace(rig.add(RIGGED_OBJECT_FUR_MODEL).add(field), data);
        }
        bind(rig, body, &layout.attachments);
        true
    }
}

pub(super) unsafe fn prepare(model: i32, fur: i32) {
    unsafe {
        let body = ffi::models_get_model(ffi::models_instance(), model);
        let coat = ffi::models_get_model(ffi::models_instance(), fur);
        if LAYOUTS.lock().unwrap().get(inputs(body, coat)).is_some() {
            return;
        }
        let positions = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
        let faces = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
        let coordinates = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
        stitch_fur(
            None,
            body,
            coat,
            [positions.zeroed(), faces.zeroed(), coordinates.zeroed()],
        );
    }
}

pub(super) unsafe fn finish(rig: Option<Ptr>, body: Ptr, coat: Ptr, channels: [Ptr; 3], ids: Ptr) {
    unsafe {
        let attachments = view::elements::<4>(ids).read_slice::<u32>();
        let geometry = channels.map(|v| view::elements::<4>(v).read_slice::<u32>());
        let bytes =
            size_of_val(attachments) + geometry.iter().map(|v| size_of_val(*v)).sum::<usize>();
        LAYOUTS
            .lock()
            .unwrap()
            .insert(inputs(body, coat), bytes, || Layout {
                geometry: geometry.map(Box::from),
                attachments: attachments.into(),
            });
        if let Some(rig) = rig {
            bind(rig, body, attachments);
        }
    }
}

fn gather<const N: usize>(src: &[[u32; N]], ids: &[u32], dst: &mut [[u32; N]]) {
    for (row, &id) in dst.iter_mut().zip(ids) {
        *row = src[id as usize];
    }
}

unsafe fn bind(rig: Ptr, body: Ptr, ids: &[u32]) {
    unsafe {
        let mesh = rig.add(RIGGED_OBJECT_FUR_MODEL);
        replace(rig.add(RIGGED_OBJECT_FUR_BASE_VERTEX_IDS), ids);
        for field in [
            MODEL_NORMALS,
            MODEL_TANGENTS,
            MODEL_BITANGENTS,
            MODEL_TEX_COORDS,
        ] {
            let src = words(body, field);
            let dst = mesh.add(field);
            let width = if field == MODEL_TEX_COORDS { 2 } else { 3 };
            Ops::plain(4).resize(
                dst,
                if src.is_empty() {
                    0
                } else {
                    (width * ids.len()) as u64
                },
            );
            if src.is_empty() {
                continue;
            }
            let out = view::elements::<4>(dst).write_slice::<u32>();
            if width == 2 {
                gather(src.as_chunks::<2>().0, ids, out.as_chunks_mut().0);
            } else {
                gather(src.as_chunks::<3>().0, ids, out.as_chunks_mut().0);
            }
        }
        for field in [MODEL_BONE_WEIGHTS, MODEL_BONE_IDS] {
            let dst = mesh.add(field);
            ffi::vector_resize_14(dst, ids.len() as u64);
            gather::<4>(
                view::elements::<16>(body.add(field)).read_slice(),
                ids,
                view::elements::<16>(dst).write_slice(),
            );
        }
        Ops::plain(8).resize(mesh.add(MODEL_TEX_TRANSFORM_VEC), ids.len() as u64);
        Ops::plain(12).resize(mesh.add(MODEL_MORPH_TRANSFORM_VEC), ids.len() as u64);
    }
}

#[test]
fn same_stitches_pick_up_different_skinning() {
    let ids = [1, 0, 1];
    let mut dst = [[0; 2]; 3];
    for a in [5, 23] {
        gather(&[[a, 9], [17, 42]], &ids, &mut dst);
        assert_eq!(dst, [[17, 42], [a, 9], [17, 42]]);
    }
}
