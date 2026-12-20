//! AI/navmesh from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: navmesh.cpp
//      Developer: Wolfire Games LLC
//    Description:
//        License: Read below
//-----------------------------------------------------------------------------
//
//
//   Copyright 2022 Wolfire Games LLC
//
//   Licensed under the Apache License, Version 2.0 (the "License");
//   you may not use this file except in compliance with the License.
//   You may obtain a copy of the License at
//
//       http://www.apache.org/licenses/LICENSE-2.0
//
//   Unless required by applicable law or agreed to in writing, software
//   distributed under the License is distributed on an "AS IS" BASIS,
//   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
//   See the License for the specific language governing permissions and
//   limitations under the License.
//
//-----------------------------------------------------------------------------

#[rustfmt::skip]
#[path = "bindings/navmesh.rs"]
mod ffi;
mod cache;
pub(crate) use cache::Store;

/// The slices are borrowed from the mesh only for this call. Building the
/// acceleration structure must never resize the source vertex/index vectors.
unsafe fn with_geometry<T>(mesh: Ptr, f: impl FnOnce(&[f32], &[u32]) -> T) -> T {
    unsafe {
        let v = view::elements::<4>(mesh.add(NAV_MESH_VERTICES));
        let i = view::elements::<4>(mesh.add(NAV_MESH_FACES));
        f(v.read_slice(), i.read_slice())
    }
}

use crate::{NULL, Ptr, Storage, array_element, copy_bytes, view, zero_bytes};

const NAV_POINT_POS: usize = 0;
const NAV_POINT_VALID: usize = 12;
const NAV_MESH_VERTICES: usize = 59912;
const NAV_MESH_FACES: usize = 59936;
const NAV_MESH_NAV_MESH_PARAMETERS: usize = 59880;
const MOUSE_MOUSE_DOWN: usize = 180;
const NAV_MESH_GEOM: usize = 352;
const NAV_MESH_M_START: usize = 59984;
const NAV_MESH_M_END: usize = 59996;
const NAV_MESH_PATH_POINTS: usize = 60008;
const NAV_PATH_WAYPOINTS: usize = 0;
const NAV_MESH_SAMPLE_TILE_MESH: usize = 8;
const NAV_MESH_LOADED: usize = 0;
const VEC3_ENTRIES: usize = 0;
const NAV_PATH_SUCCESS: usize = 48;
const LICH_PATH_COUNT: usize = 3328;
const LICH_PATH_POINTS: usize = 0;
const NAV_PATH_FLAGS: usize = 24;
const LICH_PATH_FLAGS: usize = 3072;
const LICH_PATH_FLAG_COUNT: usize = 3332;
const LICH_PERIMETER_CENTER: usize = 0;
const LICH_PERIMETER_HALF_EXTENT: usize = 12;
const LICH_PERIMETER_COUNT: usize = 792;
const LICH_PERIMETER_POINTS: usize = 24;
const KIMF_LEVEL_EDITOR_GENERAL: u32 = 4u32;
const LEFT: u32 = 0u32;
const RIGHT: u32 = 2u32;
const SAMPLE_POLYFLAGS_ALL: u32 = 255u32;
const SAMPLE_POLYFLAGS_NONE: u32 = 0u32;
const K_WRITE_DIR: u32 = 2u32;
const K_MOD_WRITE_DIRS: u32 = 16u32;
const K_MOD_PATHS: u32 = 4u32;
const K_DATA_PATHS: u32 = 1u32;

// NavPoint stores 3 floats followed by a validity bit. The padding
// following that bit is never copied from the native stack. The SDK passes
// standalone vec3 arguments and results in registers, using SysV C layout.
use crate::movement::Vec3;

#[inline]
unsafe fn set_point(dst: Ptr, pos: Vec3, success: bool) {
    unsafe {
        dst.add(NAV_POINT_POS).cast::<Vec3>().write(pos);
        dst.add(NAV_POINT_VALID).cast::<bool>().write(success);
    }
}

pub(crate) unsafe fn assign_point(dst: Ptr, src: Ptr) -> Ptr {
    unsafe {
        let pos = src.add(NAV_POINT_POS).cast::<Vec3>().read();
        let valid = src.add(NAV_POINT_VALID).cast::<bool>().read();
        set_point(dst, pos, valid);
    }
    dst
}

pub(crate) unsafe extern "C" fn initialize_nav_point_nav_point(this: Ptr, other: Ptr) {
    unsafe {
        assign_point(this, other);
    }
}

pub(crate) unsafe fn initialize_nav_point_nav_point_2(dst: Ptr, pos: Ptr) {
    unsafe { set_point(dst, pos.cast::<Vec3>().read(), true) }
}
pub(crate) unsafe fn initialize_nav_point_nav_point_3(dst: Ptr, pos: Ptr, success: bool) {
    unsafe { set_point(dst, pos.cast::<Vec3>().read(), success) }
}

pub(crate) unsafe extern "C" fn initialize_nav_point_nav_point_4(this: Ptr) {
    unsafe {
        (view::Components::<3>::splat(0.0)).store(this.add(NAV_POINT_POS));
        *this.add(NAV_POINT_VALID).cast::<bool>() = false;
    }
}

// NavPoint::GetPoint
pub(crate) unsafe extern "C" fn position(this: Ptr) -> Vec3 {
    unsafe { this.add(NAV_POINT_POS).cast::<Vec3>().read() }
}
pub(crate) unsafe extern "C" fn nav_point_get_point(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        copy_bytes(this.add(NAV_POINT_POS), output, 12);
        output
    }
}

// NavPoint::IsSuccess
pub(crate) unsafe extern "C" fn nav_point_is_success(this: Ptr) -> bool {
    unsafe { *this.add(NAV_POINT_VALID).cast::<bool>() }
}

// The live editor also reads the unwelded source positions for its
// collision preview. Keep its arrays alive with the mesh.
pub(crate) unsafe fn geometry(nav: Ptr, vertices: &[f32], faces: &[u32]) {
    unsafe {
        view::vector::assign_copy::<4, _>(nav.add(NAV_MESH_VERTICES), vertices);
        view::vector::assign_copy::<4, _>(nav.add(NAV_MESH_FACES), faces);
    }
}

// NavMesh::SetNavMeshParameters
pub(crate) unsafe extern "C" fn nav_mesh_set_nav_mesh_parameters(this: Ptr, nmp: Ptr) {
    unsafe {
        ffi::nav_mesh_parameters_assign(this.add(NAV_MESH_NAV_MESH_PARAMETERS), nmp);
    }
}

// NavMesh::Update
pub(crate) unsafe extern "C" fn nav_mesh_update(this: Ptr) {
    unsafe {
        let mouse: Ptr = ffi::input_get_mouse(ffi::input_instance());
        let keyboard: Ptr = ffi::input_get_keyboard(ffi::input_instance());
        if ffi::keyboard_is_keycode_down(keyboard, 1000i32, KIMF_LEVEL_EDITOR_GENERAL)
            && ((*(array_element::<4>(mouse.add(MOUSE_MOUSE_DOWN), LEFT as isize)).cast::<i32>()
                == 1i32)
                || (*(array_element::<4>(mouse.add(MOUSE_MOUSE_DOWN), RIGHT as isize))
                    .cast::<i32>()
                    == 1i32))
        {
            let shift: bool = *(array_element::<4>(mouse.add(MOUSE_MOUSE_DOWN), RIGHT as isize))
                .cast::<i32>()
                == 1i32;
            let start_storage = std::pin::pin!(Storage::<12>::new(None));
            let start = start_storage.create(|dst| {
                ffi::camera_get_pos(ffi::active_cameras_get()).store(dst);
            });
            let end_storage = std::pin::pin!(Storage::<12>::new(None));
            let end = {
                let tmp = std::pin::pin!(Storage::<12>::new(None));
                end_storage.create(|dst| {
                    view::Components::<3>::load(start)
                        .add(view::Components::<3>::load(tmp.create(|dst| {
                            ffi::star(
                                dst,
                                ffi::camera_get_mouse_ray(ffi::active_cameras_get()),
                                1000.0f32,
                            );
                        })))
                        .store(dst);
                })
            };
            let rays_storage = std::pin::pin!(Storage::<12>::new(None));
            let rays = rays_storage.create(|dst| {
                {
                    zero_bytes(dst, 12);
                    *dst.add(0).cast::<f32>() =
                        *(start.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>();
                    *dst.add(4).cast::<f32>() =
                        *(start.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>();
                    *dst.add(8).cast::<f32>() =
                        *(start.wrapping_offset((2i32 as isize).wrapping_mul(4))).cast::<f32>();
                };
            });
            let raye_storage = std::pin::pin!(Storage::<12>::new(None));
            let raye = raye_storage.create(|dst| {
                {
                    zero_bytes(dst, 12);
                    *dst.add(0).cast::<f32>() =
                        *(end.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>();
                    *dst.add(4).cast::<f32>() =
                        *(end.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>();
                    *dst.add(8).cast::<f32>() =
                        *(end.wrapping_offset((2i32 as isize).wrapping_mul(4))).cast::<f32>();
                };
            });
            let mut t: f32 = 0.0f32;
            if ffi::input_geom_raycast_mesh(
                this.add(NAV_MESH_GEOM),
                rays,
                raye,
                (&raw mut t).cast::<u8>(),
            ) {
                let pos_storage = std::pin::pin!(Storage::<12>::new(None));
                let pos = pos_storage.zeroed();
                *pos.cast::<f32>() =
                    *rays.cast::<f32>() + ((*raye.cast::<f32>() - *rays.cast::<f32>()) * t);
                *pos.wrapping_add(4).cast::<f32>() = *rays.wrapping_add(4).cast::<f32>()
                    + ((*raye.wrapping_add(4).cast::<f32>() - *rays.wrapping_add(4).cast::<f32>())
                        * t);
                *pos.wrapping_add(8).cast::<f32>() = *rays.wrapping_add(8).cast::<f32>()
                    + ((*raye.wrapping_add(8).cast::<f32>() - *rays.wrapping_add(8).cast::<f32>())
                        * t);
                if !shift {
                    {
                        let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                        view::Components::<3>::load(tmp_2.create(|dst| {
                            (view::Components::<3>([
                                *pos.cast::<f32>(),
                                *pos.wrapping_add(4).cast::<f32>(),
                                *pos.wrapping_add(8).cast::<f32>(),
                            ]))
                            .store(dst);
                        }))
                        .store(this.add(NAV_MESH_M_START));
                    }
                } else {
                    {
                        let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
                        view::Components::<3>::load(tmp_3.create(|dst| {
                            (view::Components::<3>([
                                *pos.cast::<f32>(),
                                *pos.wrapping_add(4).cast::<f32>(),
                                *pos.wrapping_add(8).cast::<f32>(),
                            ]))
                            .store(dst);
                        }))
                        .store(this.add(NAV_MESH_M_END));
                    }
                }
                let path_storage = std::pin::pin!(Storage::<56>::new(Some(ffi::drop_nav_path)));
                let path = path_storage.create(|dst| {
                    ffi::nav_mesh_find_path(
                        dst,
                        this,
                        this.add(NAV_MESH_M_START),
                        this.add(NAV_MESH_M_END),
                        SAMPLE_POLYFLAGS_ALL as u16,
                        SAMPLE_POLYFLAGS_NONE as u16,
                    );
                });
                ffi::vector_assign(this.add(NAV_MESH_PATH_POINTS), path.add(NAV_PATH_WAYPOINTS));
            }
        }
    }
}

// Visual overlay only. Navigation data goes through the Recast bake.

// NavMesh::CalcNavMesh
pub(crate) unsafe extern "C" fn nav_mesh_calc_nav_mesh(this: Ptr) {
    unsafe {
        this.add(NAV_MESH_LOADED).write(0);
        let context = std::pin::pin!(Storage::<16024>::new(Some(ffi::drop_build_context)));
        let ctx = context.create(|dst| {
            ffi::init_build_context(dst);
        });
        let geom = this.add(NAV_MESH_GEOM);
        if !with_geometry(this, |v, i| {
            super::input_geom::from_geometry(geom, ctx, v, i)
        }) {
            return;
        }
        let tile = this.add(NAV_MESH_SAMPLE_TILE_MESH);
        ffi::tile_mesh_apply_settings(tile, this.add(NAV_MESH_NAV_MESH_PARAMETERS));
        ffi::tile_mesh_set_context(tile, ctx);
        ffi::tile_mesh_handle_mesh_changed(tile, geom);
        ffi::tile_mesh_handle_settings(tile);
        let ok = ffi::tile_mesh_handle_build(tile) && !ffi::tile_mesh_get_nav_mesh(tile).is_null();
        ffi::tile_mesh_set_context(tile, NULL);
        this.add(NAV_MESH_LOADED).write(ok as u8);
    }
}

pub(crate) unsafe fn save(this: Ptr, level_name: Ptr, level_path: Ptr, store: Store) {
    unsafe {
        if this.is_null() || this.add(NAV_MESH_LOADED).read() == 0 {
            return;
        }
        let Some(bytes) = super::tilemesh::serialize(this.add(NAV_MESH_SAMPLE_TILE_MESH)) else {
            return;
        };
        let level = &*level_path.cast::<crate::AssetPath>();
        if let Err(err) = with_geometry(this, |v, i| {
            cache::save(level, store, crate::text::bytes(level_name), &bytes, v, i)
        }) {
            eprintln!("Cannot write {store:?} navigation: {err}");
        }
    }
}
// NavMesh::Load

unsafe fn accept(this: Ptr, bytes: &[u8]) -> bool {
    unsafe {
        let tile = this.add(NAV_MESH_SAMPLE_TILE_MESH);
        ffi::tile_mesh_handle_mesh_changed(tile, this.add(NAV_MESH_GEOM));
        let ok = super::tilemesh::install(tile, bytes);
        this.add(NAV_MESH_LOADED).write(ok as u8);
        ok
    }
}

pub(crate) unsafe fn load(this: Ptr, path: Ptr, store: Store) -> bool {
    unsafe {
        cache::load(&*path.cast::<crate::AssetPath>(), store, |bytes| {
            accept(this, bytes)
        })
    }
}

// The query is synchronous. Keep this view local to the call so terrain
// rebuilds cannot leave a cached pointer to retired tile storage. The game
// uses Detour's default unit cost in each area.
#[repr(C)]
struct Graph {
    mesh: Ptr,
    budget: i32,
    include: u16,
    exclude: u16,
    costs: [f32; 64],
}

const _: () = assert!(size_of::<Graph>() == 272);

unsafe fn live_graph(this: Ptr, include: u16, exclude: u16) -> Graph {
    unsafe {
        let tiles = this.add(NAV_MESH_SAMPLE_TILE_MESH);
        let mesh = ffi::tile_mesh_get_nav_mesh(tiles);
        let query = ffi::tile_mesh_get_nav_mesh_query(tiles);
        let budget = ffi::lich_query_capacity(query);
        Graph {
            mesh,
            budget,
            include,
            exclude,
            costs: [1.; 64],
        }
    }
}

// (anonymous namespace)::NavVector
pub(crate) unsafe fn anonymous_namespace_nav_vector(p: Ptr) -> crate::view::Components<3> {
    unsafe {
        view::Components::<3>([
            *p.cast::<f32>(),
            *p.wrapping_add(4).cast::<f32>(),
            *p.wrapping_add(8).cast::<f32>(),
        ])
    }
}

// NavMesh::FindPath
pub(crate) unsafe extern "C" fn nav_mesh_find_path(
    output: Ptr,
    this: Ptr,
    start: Ptr,
    end: Ptr,
    include_filter: u16,
    exclude_filter: u16,
) -> Ptr {
    unsafe {
        let mut graph = live_graph(this, include_filter, exclude_filter);
        let api = (&raw mut graph).cast::<u8>();
        let result_2_storage = std::pin::pin!(Storage::<3336>::new(None));
        let result_2 = result_2_storage.create(|dst| {
            zero_bytes(dst, 3336);
        });
        let path_storage = std::pin::pin!(Storage::<56>::new(Some(ffi::drop_nav_path)));
        let path = path_storage.create(|dst| {
            ffi::init_nav_path(dst);
        });
        *path.add(NAV_PATH_SUCCESS).cast::<bool>() = ffi::anonymous_namespace_lich_nav_path(
            if *this.add(NAV_MESH_LOADED).cast::<bool>() {
                api
            } else {
                NULL
            },
            start.add(VEC3_ENTRIES),
            end.add(VEC3_ENTRIES),
            result_2,
        ) != 0i32;
        ffi::vector_reserve_3(
            path.add(NAV_PATH_WAYPOINTS),
            *result_2.add(LICH_PATH_COUNT).cast::<i32>() as u64,
        );
        {
            let mut i: i32 = 0i32;
            while i < *result_2.add(LICH_PATH_COUNT).cast::<i32>() {
                {
                    {
                        let tmp = std::pin::pin!(Storage::<12>::new(None));
                        ffi::vector_push_back_6(
                            path.add(NAV_PATH_WAYPOINTS),
                            tmp.create(|dst| {
                                ffi::anonymous_namespace_nav_vector(array_element::<12>(
                                    result_2.add(LICH_PATH_POINTS),
                                    i as isize,
                                ))
                                .store(dst);
                            }),
                        );
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
        ffi::vector_assign_2(
            path.add(NAV_PATH_FLAGS),
            result_2.add(LICH_PATH_FLAGS),
            result_2
                .add(LICH_PATH_FLAGS)
                .wrapping_offset(*result_2.add(LICH_PATH_FLAG_COUNT).cast::<i32>() as isize),
        );
        ffi::init_nav_path_2(output, path);
        output
    }
}

// NavMesh::RayCast
pub(crate) unsafe extern "C" fn nav_mesh_ray_cast(
    this: Ptr,
    start: Ptr,
    end: Ptr,
) -> crate::view::Components<3> {
    unsafe { ffi::nav_mesh_ray_cast_slide(this, start, end, 0i32) }
}

// NavMesh::RayCastSlide
pub(crate) unsafe extern "C" fn nav_mesh_ray_cast_slide(
    this: Ptr,
    start: Ptr,
    end: Ptr,
    depth: i32,
) -> crate::view::Components<3> {
    unsafe {
        let mut graph = live_graph(this, SAMPLE_POLYFLAGS_ALL as u16, 0);
        let api = (&raw mut graph).cast::<u8>();
        let result_2_storage = std::pin::pin!(Storage::<12>::new(None));
        let result_2 = result_2_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        ffi::anonymous_namespace_lich_nav_cast(
            if *this.add(NAV_MESH_LOADED).cast::<bool>() {
                api
            } else {
                NULL
            },
            start.add(VEC3_ENTRIES),
            end.add(VEC3_ENTRIES),
            depth,
            result_2.add(VEC3_ENTRIES),
        );
        crate::view::Components::<3>::load(result_2)
    }
}

// NavMesh::GetNavPoint
pub(crate) unsafe extern "C" fn nav_mesh_get_nav_point(output: Ptr, this: Ptr, point: Ptr) -> Ptr {
    unsafe {
        let mut graph = live_graph(this, SAMPLE_POLYFLAGS_ALL as u16, 0);
        let api = (&raw mut graph).cast::<u8>();
        let result_2_storage = std::pin::pin!(Storage::<12>::new(None));
        let result_2 = result_2_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        let valid: bool = ffi::anonymous_namespace_lich_nav_point(
            if *this.add(NAV_MESH_LOADED).cast::<bool>() {
                api
            } else {
                NULL
            },
            point.add(VEC3_ENTRIES),
            result_2.add(VEC3_ENTRIES),
        ) != 0i32;
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            ffi::init_nav_point(
                output,
                tmp.create(|dst| {
                    copy_bytes(result_2, dst, 12);
                }),
                valid,
            );
            output
        }
    }
}

// NavMesh::getCollisionMesh
pub(crate) unsafe extern "C" fn nav_mesh_get_collision_mesh(this: Ptr) -> Ptr {
    unsafe { ffi::input_geom_get_mesh(this.add(NAV_MESH_GEOM)) }
}

pub(crate) unsafe fn loaded_tiles(nav: Ptr) -> Option<Ptr> {
    unsafe {
        (!nav.is_null() && *nav.add(NAV_MESH_LOADED).cast::<bool>())
            .then(|| nav_mesh_get_nav_mesh(nav))
    }
}

// NavMesh::getNavMesh
pub(crate) unsafe extern "C" fn nav_mesh_get_nav_mesh(this: Ptr) -> Ptr {
    unsafe { ffi::tile_mesh_get_nav_mesh(this.add(NAV_MESH_SAMPLE_TILE_MESH)) }
}

// NavMesh::ReachablePerimeter

// Sample perimeter positions from the connected playing surface. Tile bounds
// alone include disconnected scenery and can extend well past the last polygon.
pub(crate) unsafe extern "C" fn nav_mesh_reachable_perimeter(
    output: Ptr,
    this: Ptr,
    origin: Ptr,
    area_min: Ptr,
    area_max: Ptr,
    center: Ptr,
    half_extent: Ptr,
) -> Ptr {
    unsafe {
        let mut graph = live_graph(this, u16::MAX, 0);
        let api = (&raw mut graph).cast::<u8>();
        let result_2_storage = std::pin::pin!(Storage::<796>::new(None));
        let result_2 = result_2_storage.create(|dst| {
            zero_bytes(dst, 796);
        });
        ffi::anonymous_namespace_lich_nav_perimeter(
            if *this.add(NAV_MESH_LOADED).cast::<bool>() && !graph.mesh.is_null() {
                api
            } else {
                NULL
            },
            origin.add(VEC3_ENTRIES),
            area_min.add(VEC3_ENTRIES),
            area_max.add(VEC3_ENTRIES),
            result_2,
        );
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp.create(|dst| {
                ffi::anonymous_namespace_nav_vector(result_2.add(LICH_PERIMETER_CENTER)).store(dst);
            }))
            .store(center);
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp_2.create(|dst| {
                ffi::anonymous_namespace_nav_vector(result_2.add(LICH_PERIMETER_HALF_EXTENT))
                    .store(dst);
            }))
            .store(half_extent);
        }
        let points_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_6)));
        let points = points_storage.create(|dst| {
            ffi::init_vector_6(dst);
        });
        ffi::vector_reserve_3(
            points,
            *result_2.add(LICH_PERIMETER_COUNT).cast::<i32>() as u64,
        );
        {
            let mut i: i32 = 0i32;
            while i < *result_2.add(LICH_PERIMETER_COUNT).cast::<i32>() {
                {
                    {
                        let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
                        ffi::vector_push_back_6(
                            points,
                            tmp_3.create(|dst| {
                                ffi::anonymous_namespace_nav_vector(array_element::<12>(
                                    result_2.add(LICH_PERIMETER_POINTS),
                                    i as isize,
                                ))
                                .store(dst);
                            }),
                        );
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
        ffi::init_vector_10(output, points);
        output
    }
}

// NavMesh::getInputGeom
pub(crate) unsafe extern "C" fn nav_mesh_get_input_geom(this: Ptr) -> Ptr {
    unsafe { this.add(NAV_MESH_GEOM) }
}

// NavMesh::SetExplicitBounderies
pub(crate) unsafe extern "C" fn nav_mesh_set_explicit_bounderies(
    this: Ptr,
    mut min: crate::view::Components<3>,
    mut max: crate::view::Components<3>,
) {
    let min = (&raw mut min).cast::<u8>();
    let max = (&raw mut max).cast::<u8>();
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
            ffi::tile_mesh_set_explicit_bounderies(
                this.add(NAV_MESH_SAMPLE_TILE_MESH),
                crate::view::Components::<3>::load(tmp.create(|dst| {
                    copy_bytes(min, dst, 12);
                })),
                crate::view::Components::<3>::load(tmp_2.create(|dst| {
                    copy_bytes(max, dst, 12);
                })),
            );
        }
    }
}

/// Position on the loaded navmesh. Callers use different snap tolerances
/// for map pickups, actor landing spots and objective sites.
pub(crate) unsafe fn projected(mesh: Ptr, mut position: [f32; 3]) -> Option<[f32; 3]> {
    unsafe {
        let storage = std::pin::pin!(Storage::<16>::new(None));
        let sample = storage.create(|dst| {
            nav_mesh_get_nav_point(dst, mesh, position.as_mut_ptr().cast());
        });
        nav_position(sample)
    }
}

pub(crate) unsafe fn nav_position(sample: Ptr) -> Option<[f32; 3]> {
    unsafe {
        nav_point_is_success(sample).then(|| sample.add(NAV_POINT_POS).cast::<[f32; 3]>().read())
    }
}

/// A partial route may end on another platform. Measure the gap to the
/// requested destination, and return infinity for a failed or empty path.
pub(crate) unsafe fn path_gap_sq(mesh: Ptr, mut from: [f32; 3], mut to: [f32; 3]) -> f32 {
    unsafe {
        let storage = std::pin::pin!(Storage::<56>::new(Some(ffi::drop_nav_path)));
        let route = storage.create(|dst| {
            nav_mesh_find_path(
                dst,
                mesh,
                from.as_mut_ptr().cast(),
                to.as_mut_ptr().cast(),
                u16::MAX,
                0,
            );
        });
        let points = view::elements::<12>(route.add(NAV_PATH_WAYPOINTS));
        if !*route.add(NAV_PATH_SUCCESS).cast::<bool>() || points.is_empty() {
            return f32::INFINITY;
        }
        view::Components::<3>::load(points.back())
            .sub(view::Components(to))
            .length_squared()
    }
}

// Detour packs the polygon type above the six area bits.
pub(crate) unsafe extern "C" fn polygon_type(this: Ptr) -> u8 {
    unsafe { this.add(31).read() >> 6 }
}

// A level owns its build inputs, tile cache and the current query path.
// Tear down the inputs before the tile cache, as in NavMesh's declaration.
const NAV_MESH_BYTES: usize = 60032;
pub(crate) unsafe extern "C" fn new_nav_mesh() -> Ptr {
    unsafe {
        let data = view::allocations::new_scalar::<NAV_MESH_BYTES>();
        data.write_bytes(0, NAV_MESH_BYTES);
        super::tilemesh::initialize_tile_mesh_tile_mesh(data.add(NAV_MESH_SAMPLE_TILE_MESH));
        super::input_geom::initialize_input_geom_input_geom(data.add(NAV_MESH_GEOM));
        super::navmeshparameters::initialize_nav_mesh_parameters_nav_mesh_parameters(
            data.add(NAV_MESH_NAV_MESH_PARAMETERS),
        );
        data
    }
}
pub(crate) unsafe extern "C" fn delete_nav_mesh(data: Ptr) {
    if data.is_null() {
        return;
    }
    unsafe {
        view::records::POSITION.free(data.add(NAV_MESH_PATH_POINTS));
        view::records::WORD.free(data.add(NAV_MESH_FACES));
        view::records::WORD.free(data.add(NAV_MESH_VERTICES));
        super::input_geom::destroy_input_geom_input_geom(data.add(NAV_MESH_GEOM));
        super::tilemesh::destroy_tile_mesh_tile_mesh(data.add(NAV_MESH_SAMPLE_TILE_MESH));
        view::allocations::delete_scalar::<NAV_MESH_BYTES>(data);
    }
}
