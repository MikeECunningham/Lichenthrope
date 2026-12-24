// SPDX-License-Identifier: Apache-2.0
//! Lifetime of a bind pose. After outfit remapping the mesh and its bone
//! streams are immutable, except for lazy GPU uploads on the render thread.
//! Actor-specific deformations are always private, including for ray tracing.
use super::*;
use std::{
    cell::RefCell,
    collections::BTreeMap,
    rc::{Rc, Weak},
};

struct Skin {
    id: i32,
    bone_ids: Ptr,
    weights: Ptr,
}

impl Drop for Skin {
    fn drop(&mut self) {
        // All three resources are created and dropped on the model thread.
        // The index contains only weak references.
        unsafe {
            ffi::delete_vbo_ring_container(self.bone_ids);
            ffi::delete_vbo_ring_container(self.weights);
            ffi::models_delete_model(ffi::models_instance(), self.id);
        }
    }
}

type Index = BTreeMap<(i32, usize), Vec<Weak<Skin>>>;
thread_local! {
    static SKINS: RefCell<Index> = RefCell::default();
}
pub(crate) fn clear() {
    SKINS.with_borrow_mut(Index::clear);
}

#[derive(Default)]
pub(super) struct Layer {
    surface: Option<Rc<Skin>>,
    pub positions: Box<[[f32; 3]]>,
    pub uv: Box<[[f32; 2]]>,
}

// Keep the scripted / virtual object prefix unchanged. Only the Rust
// factory allocates a rig. The tail is initialized and dropped exactly once.
pub(super) type Layers = [Layer; 4];
pub(super) const PREFIX: usize = 7216;
const _: () = assert!(PREFIX.is_multiple_of(align_of::<Layers>()));

pub(super) unsafe fn layers(rig: Ptr) -> *mut Layers {
    unsafe { rig.add(PREFIX).cast() }
}

/// The caller holds a live rig stable through this draw or extraction.
pub(super) unsafe fn pose<'a>(rig: Ptr, lod: usize) -> &'a Layer {
    unsafe { &(&*layers(rig))[lod] }
}

pub(crate) unsafe fn positions<'a>(rig: Ptr, lod: usize) -> &'a [[f32; 3]] {
    unsafe { &pose(rig, lod).positions }
}

// Compare all input streams, including alternate UVs, both tangent
// channels, and the mapped bone indices. The source ID alone does not
// distinguish two skeletons or two versions of a reduced mesh.
unsafe fn identical(a: Ptr, b: Ptr) -> bool {
    unsafe {
        [248, 224, 200, 8, 32, 56, 80, 104, 128, 152, 176]
            .into_iter()
            .all(|offset| {
                let left = view::elements::<4>(a.add(offset)).read_slice::<u32>();
                let right = view::elements::<4>(b.add(offset)).read_slice::<u32>();
                left == right
            })
    }
}

unsafe fn acquire(source: i32, lod: usize, id: i32) -> Rc<Skin> {
    unsafe {
        let models = ffi::models_instance();
        let key = (source, lod);
        let fresh = ffi::models_get_model(models, id);
        let existing = SKINS.with_borrow_mut(|index| {
            let rows = index.get_mut(&key)?;
            rows.retain(|item| item.strong_count() != 0);
            rows.iter()
                .filter_map(Weak::upgrade)
                .find(|item| identical(fresh, ffi::models_get_model(models, item.id)))
        });
        if let Some(skin) = existing {
            ffi::models_delete_model(models, id);
            return skin;
        }
        let stream =
            || ffi::new_vbo_ring_container(1024 * 1024, (K_VBO_FLOAT | K_VBO_STATIC) as i8);
        let skin = Rc::new(Skin {
            id,
            bone_ids: stream(),
            weights: stream(),
        });
        SKINS.with_borrow_mut(|index| index.entry(key).or_default().push(Rc::downgrade(&skin)));
        skin
    }
}

pub(super) unsafe fn bind(rig: Ptr, source: i32) {
    let mut reused = 0;
    unsafe {
        let ids = rig.add(RIGGED_OBJECT_MODEL_ID).cast::<i32>();
        for (lod, layer) in (*layers(rig)).iter_mut().enumerate() {
            let id = ids.add(lod).read();
            if id < 0 {
                continue;
            }
            let skin = acquire(source, lod, id);
            reused += usize::from(id != skin.id);
            let mesh = ffi::models_get_model(ffi::models_instance(), skin.id);
            let n = view::elements::<4>(mesh.add(MODEL_VERTICES)).len() as usize / 3;
            ids.add(lod).write(skin.id);
            rig.add(RIGGED_OBJECT_TRANSFORM_VEC_VBO0)
                .cast::<Ptr>()
                .add(lod)
                .write(skin.bone_ids);
            rig.add(RIGGED_OBJECT_TRANSFORM_VEC_VBO1)
                .cast::<Ptr>()
                .add(lod)
                .write(skin.weights);
            *layer = Layer {
                surface: Some(skin),
                positions: vec![[0.; 3]; n].into_boxed_slice(),
                uv: vec![[0.; 2]; n].into_boxed_slice(),
            };
        }
    }
    if std::env::var_os("LICH_TRACE_SPAWN").is_some() {
        eprintln!("Spawn shared body levels {reused}");
    }
}

// Failed/partial loads may have IDs whose ownership has not transferred.
pub(super) unsafe fn release(rig: Ptr) {
    unsafe {
        let ids = rig.add(RIGGED_OBJECT_MODEL_ID).cast::<[i32; 4]>().read();
        for (layer, id) in (*layers(rig)).iter().zip(ids) {
            if layer.surface.is_none() && id >= 0 {
                ffi::models_delete_model(ffi::models_instance(), id);
            }
        }
        layers(rig).drop_in_place();
    }
}
