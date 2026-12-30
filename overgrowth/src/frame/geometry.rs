// SPDX-License-Identifier: Apache-2.0
//! Pre-draw callbacks can move objects. Refresh their bounds before the
//! first shadow, water or color pass. No renderer handle enters a task pool.
#![forbid(unsafe_code)]
use bevy_ecs::prelude::*;
use lichenthrope_game::{MeshInput, MeshPage, RenderFrame};
use std::sync::Arc;

#[derive(Resource, Default)]
pub(super) struct Geometry {
    source: MeshInput,
    pages: Vec<Entity>,
    // Keep the completed pages in material order, independent of Bevy's
    // archetype order. All cameras and passes share one reference.
    batch: Arc<Vec<MeshPage>>,
}

/// A page entity owns its work buffer only while packing. Move it in and
/// out of the batch so frequent changes reuse both vectors' capacities.
#[derive(Component)]
pub(super) struct Page {
    ordinal: usize,
    buffer: MeshPage,
}

pub(super) fn gather(
    mut frame: NonSendMut<RenderFrame>,
    mut geometry: ResMut<Geometry>,
    mut jobs: Query<&mut Page>,
    mut commands: Commands,
) {
    let Geometry {
        source,
        pages,
        batch,
    } = &mut *geometry;
    frame.prepare_scene();
    frame.extract_meshes(source);
    let count = source.pages();
    let pending = source.dirty_pages();
    if count == pages.len() && pending.is_empty() {
        return;
    }
    let work = Arc::make_mut(batch);
    work.resize_with(count, MeshPage::default);
    if count < pages.len() {
        for id in pages.drain(count..) {
            commands.entity(id).despawn();
        }
    }
    for &ordinal in pending.iter() {
        if let Some(&entity) = pages.get(ordinal) {
            jobs.get_mut(entity).unwrap().buffer = std::mem::take(&mut work[ordinal]);
        }
    }
    while pages.len() < count {
        let ordinal = pages.len();
        debug_assert!(source.page_changed(ordinal));
        pages.push(
            commands
                .spawn(Page {
                    ordinal,
                    buffer: MeshPage::default(),
                })
                .id(),
        );
    }
}

pub(super) fn pack(geometry: Res<Geometry>, mut jobs: Query<&mut Page>) {
    // In play it's common for only one attachment to have moved. Don't
    // schedule a full parallel scan just because the level is large.
    let pending = geometry.source.dirty_pages();
    if pending.len() < 8 || lichenthrope_game::job::workers() == 0 {
        for &index in pending {
            let mut job = jobs.get_mut(geometry.pages[index]).unwrap();
            geometry.source.update(index, &mut job.buffer);
        }
    } else if pending.len() == geometry.pages.len() {
        jobs.par_iter_mut().for_each(|mut job| {
            let index = job.ordinal;
            geometry.source.update(index, &mut job.buffer);
        });
    } else {
        jobs.par_iter_mut().for_each(|mut job| {
            let index = job.ordinal;
            if geometry.source.page_changed(index) {
                geometry.source.update(index, &mut job.buffer);
            }
        });
    }
}

pub(super) fn bind(
    mut frame: NonSendMut<RenderFrame>,
    mut geometry: ResMut<Geometry>,
    mut jobs: Query<&mut Page>,
) {
    let Geometry {
        pages,
        batch,
        source,
    } = &mut *geometry;
    let pending = source.dirty_pages();
    if !pending.is_empty() {
        let work = Arc::get_mut(batch).expect("batch exclusively held since gather");
        for &index in pending.iter() {
            let mut job = jobs.get_mut(pages[index]).unwrap();
            work[index] = std::mem::take(&mut job.buffer);
        }
    }
    frame.prepare_meshes(Arc::clone(batch));
}
