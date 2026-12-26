//! Adapter for the shared PvP variant and procedural placement planner.
//! Only static collision geometry participates, so players and weapons on
//! a pedestal cannot move it between rounds.
// SPDX-License-Identifier: Apache-2.0
use super::{SCENE_GRAPH_BULLET_WORLD, competitive_spawn_perimeter, ffi, navmesh, spawn};
use crate::generated::objectives::{Point, Request, World};
use crate::internal::{filesystem, path::AssetPath};
use crate::{Ptr, Storage, view};
use lichenthrope_storage::OsStrExt;
use std::{ffi::OsStr, path::Path};

const SCENE_GRAPH_LEVEL_PATH: usize = 712;
const SCENE_GRAPH_TERRAIN_OBJECT: usize = 264;
const TERRAIN_INFO_HEIGHTMAP: usize = 8;
const ANY_PATH: i32 = 31;

struct Scene {
    graph: Ptr,
    physics: Ptr,
    mesh: Ptr,
    lobby: Ptr,
}

impl World for Scene {
    fn hazardous(&self, mut p: Point) -> bool {
        // Match respawn safety, including the standard water, kill, spikes
        // and active fall-death triggers. No player-specific checkpoint.
        unsafe {
            crate::online::online::online_ground_hazard(self.lobby, p.as_mut_ptr().cast(), -1)
        }
    }

    fn hit(&self, mut from: Point, mut to: Point) -> Option<Point> {
        let mut point = [0.; 3];
        // SAFETY: the only Scene is scoped to plan. All ray buffers are
        // stack-owned for this synchronous static-world query.
        unsafe {
            let hit = ffi::bullet_world_check_ray_collision(
                self.physics,
                from.as_mut_ptr().cast(),
                to.as_mut_ptr().cast(),
                point.as_mut_ptr().cast(),
            );
            (!hit.is_null()).then_some(point)
        }
    }

    fn reachable(&self, from: Point, to: Point) -> bool {
        // SAFETY: no level changes or script callbacks during the search.
        unsafe {
            if navmesh::loaded_tiles(self.mesh).is_none() {
                return true;
            }
            let Some(end) = navmesh::projected(self.mesh, to) else {
                return false;
            };
            if spawn::distance_sq(end, to) > 3. {
                return false;
            }
            if from == to {
                return true;
            }
            let Some(start) = navmesh::projected(self.mesh, from) else {
                return false;
            };
            navmesh::path_gap_sq(self.mesh, start, end) < 4.
                && navmesh::path_gap_sq(self.mesh, end, start) < 4.
        }
    }

    fn perimeter(&self, mut from: Point) -> (Point, Point, Vec<Point>) {
        let (mut mid, mut extent) = (from, [0f32; 3]);
        // SAFETY: the underlying vector is a range of vec3. Copy it before
        // the temporary vector's releasing guard leaves this function.
        unsafe {
            let storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_5)));
            let edge = storage.create(|dst| {
                competitive_spawn_perimeter(
                    dst,
                    self.graph,
                    from.as_mut_ptr().cast(),
                    mid.as_mut_ptr().cast(),
                    extent.as_mut_ptr().cast(),
                );
            });
            (
                mid,
                extent,
                view::elements::<12>(edge).read_slice::<Point>().to_vec(),
            )
        }
    }
}

/// The caller holds the live scene graph on the simulation thread. All
/// engine references, including the terrain name, expire before returning.
pub(crate) unsafe fn plan(
    graph: Ptr,
    entry: Point,
    occupied: &[Point],
    bases: bool,
    count: i32,
) -> Vec<Point> {
    if graph.is_null() || !(1..=32).contains(&count) {
        return vec![];
    }
    unsafe {
        let physics = graph.add(SCENE_GRAPH_BULLET_WORLD).cast::<Ptr>().read();
        if physics.is_null() {
            return vec![];
        }
        let lobby = ffi::online_instance();
        let scene = Scene {
            graph,
            physics,
            mesh: ffi::scene_graph_get_nav_mesh(graph),
            lobby,
        };
        let map = &*graph.add(SCENE_GRAPH_LEVEL_PATH).cast::<AssetPath>();
        let terrain = graph.add(SCENE_GRAPH_TERRAIN_OBJECT).cast::<Ptr>().read();
        let heightmap = if terrain.is_null() {
            ""
        } else {
            let info = crate::objects::terrainobject::terrain_object_terrain_info(terrain);
            std::str::from_utf8(crate::text::bytes(info.add(TERRAIN_INFO_HEIGHTMAP)))
                .unwrap_or_default()
        };
        let bare = !lobby.is_null() && crate::view::fields::online_lobby_layout(lobby) == 1;
        let catalog = if bare {
            String::new()
        } else {
            filesystem::resolve_file(b"Data/PvP/layouts.txt", ANY_PATH)
                .and_then(|file| std::fs::read_to_string(file).ok())
                .unwrap_or_default()
        };
        let parent = if catalog.is_empty() {
            None
        } else {
            crate::online::lobby_variants::mounted_parent(Path::new(OsStr::from_bytes(
                map.resolved(),
            )))
        };
        Request {
            level: std::str::from_utf8(map.requested()).unwrap_or_default(),
            parent: parent.as_deref().unwrap_or_default(),
            terrain: heightmap,
            catalog: &catalog,
            entry,
            occupied,
            bases,
            count: count as usize,
        }
        .plan(&scene)
    }
}
