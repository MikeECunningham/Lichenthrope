// Copyright 2022 Wolfire Games LLC. SPDX-License-Identifier: Apache-2.0
//! A single scene walk defines both the collision inputs and the cache key.
//! No model borrow survives the visit or crosses a script/loader callback.
mod geometry;
use super::*;
use crate::ai::navmesh::{self, Store};
use crate::movement::affine::{IDENTITY, Matrix};
use geometry::{Fingerprint, Geometry, Model, Shape};
use std::collections::BTreeSet;

unsafe fn shapes(scene: Ptr, mut visit: impl FnMut(Shape<'_>)) {
    unsafe {
        for row in view::elements::<8>(scene.add(SCENE_GRAPH_COLLIDE_OBJECTS)).iter() {
            let obj = row.cast::<Ptr>().read();
            let (model, key, transform) = match ffi::object_get_type(obj) as u32 {
                ENV_OBJECT => {
                    if obj.add(ENV_OBJECT_NO_NAVMESH).read() != 0
                        || !obj.add(ENV_OBJECT_ATTACHED).cast::<Ptr>().read().is_null()
                        || ffi::asset_ref_get(obj.add(ENV_OBJECT_OFR))
                            .add(OBJECT_FILE_NO_COLLISION)
                            .read()
                            != 0
                    {
                        continue;
                    }
                    let id = ffi::env_object_get_collision_model_id(obj);
                    if id < 0 {
                        continue;
                    }
                    (
                        ffi::models_get_model(ffi::models_instance(), id),
                        Model::Prop(id),
                        ffi::object_get_transform(obj).cast::<Matrix>().read(),
                    )
                }
                TERRAIN_TYPE => {
                    let model = ffi::terrain_object_get_model(obj);
                    (model, Model::Terrain(model.addr()), IDENTITY)
                }
                _ => continue,
            };
            if model.is_null() {
                continue;
            }
            visit(Shape {
                model: key,
                vertices: view::elements::<4>(model.add(MODEL_VERTICES)).read_slice(),
                indices: view::elements::<4>(model.add(MODEL_FACES)).read_slice(),
                transform,
            });
        }
        for entry in view::elements::<8>(scene.add(SCENE_GRAPH_NAVMESH_HINTS)).iter() {
            let hint = entry.cast::<Ptr>().read();
            visit(Shape {
                model: Model::Hint,
                vertices: &geometry::BOX_VERTICES,
                indices: &geometry::BOX_FACES,
                transform: ffi::object_get_transform(hint).cast::<Matrix>().read(),
            });
        }
    }
}

unsafe fn bounds(scene: Ptr) -> Option<(view::Components<3>, view::Components<3>)> {
    unsafe {
        let object = view::elements::<8>(scene.add(SCENE_GRAPH_OBJECTS))
            .iter()
            .map(|entry| entry.cast::<Ptr>().read())
            .find(|&o| !o.is_null() && ffi::object_get_type(o) as u32 == NAVMESH_REGION_OBJECT)?;
        Some((
            ffi::navmesh_region_object_get_min_bounds(object),
            ffi::navmesh_region_object_get_max_bounds(object),
        ))
    }
}

unsafe fn connections(scene: Ptr, mut visit: impl FnMut(Ptr, i32, i32)) {
    unsafe {
        for slot in view::elements::<8>(scene.add(SCENE_GRAPH_NAVMESH_CONNECTIONS)).iter() {
            let object = slot.cast::<Ptr>().read();
            let from = ffi::object_get_id(object);
            for edge in
                view::elements::<12>(object.add(NAVMESH_CONNECTION_OBJECT_CONNECTIONS)).iter()
            {
                let to = edge
                    .add(NAV_MESH_CONNECTION_DATA_OTHER_OBJECT_ID)
                    .cast::<i32>()
                    .read();
                if from != to {
                    visit(object, from, to);
                }
            }
        }
    }
}

pub(crate) unsafe fn cache(scene: Ptr, terrain: bool) -> Store {
    unsafe {
        let mut key = Fingerprint::default();
        let level = scene.add(SCENE_GRAPH_LEVEL).cast::<Ptr>().read();
        // Six consecutive initialized floats. Skip the generate bit and padding.
        key.field(
            &level
                .add(LEVEL_NAV_MESH_PARAMETERS + 4)
                .cast::<[f32; 6]>()
                .read(),
        );
        if let Some((min, max)) = bounds(scene) {
            key.field(&min.0);
            key.field(&max.0);
        }
        shapes(scene, |shape| key.include(shape));
        connections(scene, |object, from, to| {
            key.field(&[from, to]);
            key.field(
                &ffi::object_get_translation(object)
                    .cast::<[f32; 3]>()
                    .read(),
            );
        });
        Store::Local {
            terrain,
            inputs: key.finish(),
        }
    }
}

fn flag(area: u32) -> u16 {
    match area {
        SAMPLE_POLYAREA_JUMP1 => SAMPLE_POLYFLAGS_JUMP1 as u16,
        SAMPLE_POLYAREA_JUMP2 => SAMPLE_POLYFLAGS_JUMP2 as u16,
        SAMPLE_POLYAREA_JUMP3 => SAMPLE_POLYFLAGS_JUMP3 as u16,
        SAMPLE_POLYAREA_JUMP4 => SAMPLE_POLYFLAGS_JUMP4 as u16,
        SAMPLE_POLYAREA_DISABLED => SAMPLE_POLYFLAGS_DISABLED as u16,
        _ => SAMPLE_POLYFLAGS_JUMP5 as u16,
    }
}

unsafe fn links(scene: Ptr, nav: Ptr) {
    unsafe {
        let mut edges = BTreeSet::new();
        for slot in view::elements::<8>(scene.add(SCENE_GRAPH_NAVMESH_CONNECTIONS)).iter() {
            ffi::navmesh_connection_object_reset_connection_off_mesh_reference(
                slot.cast::<Ptr>().read(),
            );
        }
        // The editor assigns connection IDs in descending endpoint pairs,
        // irrespective of which endpoint contributed an edge.
        connections(scene, |_, a, b| {
            edges.insert((a.max(b), a.min(b)));
        });
        let input = ffi::nav_mesh_get_input_geom(nav);
        ffi::input_geom_delete_all_off_mesh_connections(input);
        let mut id = 1000;
        for (a, b) in edges {
            let first = scene_graph_get_object_from_id(scene, a);
            let second = scene_graph_get_object_from_id(scene, b);
            if first.is_null() || second.is_null() {
                continue;
            }
            let mut area = SAMPLE_POLYAREA_DISABLED;
            for (node, target) in [(first, b), (second, a)] {
                if ffi::object_get_type(node) as u32 != NAVMESH_CONNECTION_OBJECT {
                    continue;
                }
                ffi::navmesh_connection_object_update_poly_areas(node);
                let other = ffi::navmesh_connection_object_get_connection_to(node, target);
                let end =
                    view::elements::<12>(node.add(NAVMESH_CONNECTION_OBJECT_CONNECTIONS)).last;
                if other != end {
                    other
                        .add(NAV_MESH_CONNECTION_DATA_OFFMESH_CONNECTION_ID)
                        .cast::<i32>()
                        .write(id);
                    area = other
                        .add(NAV_MESH_CONNECTION_DATA_POLY_AREA)
                        .cast::<u32>()
                        .read();
                }
            }
            ffi::input_geom_add_off_mesh_connection(
                input,
                ffi::object_get_translation(first),
                ffi::object_get_translation(second),
                1.,
                1,
                area as u8,
                flag(area),
                id,
            );
            id += 1;
        }
    }
}

pub(super) unsafe fn build(scene: Ptr, nav: Ptr) {
    unsafe {
        if let Some((min, max)) = bounds(scene) {
            ffi::nav_mesh_set_explicit_bounderies(nav, min, max);
        }
        let level = scene.add(SCENE_GRAPH_LEVEL).cast::<Ptr>().read();
        ffi::nav_mesh_set_nav_mesh_parameters(nav, level.add(LEVEL_NAV_MESH_PARAMETERS));
        let mut mesh = Geometry::default();
        shapes(scene, |shape| {
            if !mesh.append(shape) {
                eprintln!("Skipped unusable navigation collision mesh");
            }
        });
        navmesh::geometry(nav, &mesh.vertices, &mesh.faces);
        links(scene, nav);
    }
}
