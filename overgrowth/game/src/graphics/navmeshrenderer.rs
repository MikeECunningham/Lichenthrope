//! Graphics/navmeshrenderer from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: navmeshrenderer.cpp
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
#[path = "bindings/navmeshrenderer.rs"]
mod ffi;
use crate::{NULL, OnceValue, Ptr, Storage, array_element, c_text, view, zero_bytes};

const NAV_MESH_RENDERER_UPDATED_NAV_MESH: usize = 0;
const NAV_MESH_RENDERER_NAV_MESH: usize = 8;
const NAV_MESH_RENDERER_COLLISION_MESH_VERTICES: usize = 16;
const NAV_MESH_RENDERER_COLLISION_MESH_FACES: usize = 36;
const NAV_MESH_RENDERER_NAVMESH_VERTICES: usize = 56;
const NAV_MESH_RENDERER_NAVMESH_EDGES: usize = 76;
const NAV_MESH_RENDERER_NAVMESH_THICK_EDGES: usize = 96;
const NAV_MESH_RENDERER_NAV_MESH_VISIBLE: usize = 116;
const NAV_MESH_RENDERER_COLLISION_MESH_VISIBLE: usize = 117;
const DT_MESH_TILE_HEADER: usize = 8;
const DT_MESH_HEADER_OFF_MESH_CON_COUNT: usize = 52;
const DT_MESH_TILE_OFF_MESH_CONS: usize = 72;
const DT_MESH_HEADER_POLY_COUNT: usize = 24;
const DT_MESH_TILE_POLYS: usize = 16;
const DT_MESH_TILE_DETAIL_MESHES: usize = 40;
const DT_POLY_DETAIL_TRI_COUNT: usize = 9;
const DT_MESH_TILE_DETAIL_TRIS: usize = 56;
const DT_POLY_DETAIL_TRI_BASE: usize = 4;
const DT_POLY_VERT_COUNT: usize = 30;
const DT_MESH_TILE_VERTS: usize = 24;
const DT_POLY_VERTS: usize = 4;
const DT_MESH_TILE_DETAIL_VERTS: usize = 48;
const DT_POLY_DETAIL_VERT_BASE: usize = 0;
const DT_POLY_NEIS: usize = 16;
const K_VBO_DYNAMIC: u32 = 8u32;
const K_VBO_FLOAT: u32 = 2u32;
const K_VBO_ELEMENT: u32 = 1u32;
const K_GEOMETRY: u32 = 1u32;
const ERROR: u32 = 16u32;
const INFO: u32 = 4u32;
const DT_POLYTYPE_OFFMESH_CONNECTION: u32 = 1u32;

// NavMeshRenderer::NavMeshRenderer
pub(crate) unsafe extern "C" fn initialize_nav_mesh_renderer_nav_mesh_renderer(this: Ptr) {
    unsafe {
        *this.add(NAV_MESH_RENDERER_UPDATED_NAV_MESH).cast::<bool>() = false;
        *this.add(NAV_MESH_RENDERER_NAV_MESH).cast::<Ptr>() = NULL;
        ffi::init_vbo_container(this.add(NAV_MESH_RENDERER_COLLISION_MESH_VERTICES));
        ffi::init_vbo_container(this.add(NAV_MESH_RENDERER_COLLISION_MESH_FACES));
        ffi::init_vbo_container(this.add(NAV_MESH_RENDERER_NAVMESH_VERTICES));
        ffi::init_vbo_container(this.add(NAV_MESH_RENDERER_NAVMESH_EDGES));
        ffi::init_vbo_container(this.add(NAV_MESH_RENDERER_NAVMESH_THICK_EDGES));
        *this.add(NAV_MESH_RENDERER_NAV_MESH_VISIBLE).cast::<bool>() = false;
        *this
            .add(NAV_MESH_RENDERER_COLLISION_MESH_VISIBLE)
            .cast::<bool>() = false;
    }
}

// NavMeshRenderer::LoadNavMesh
pub(crate) unsafe extern "C" fn nav_mesh_renderer_load_nav_mesh(this: Ptr, nav_mesh: Ptr) {
    unsafe {
        *this.add(NAV_MESH_RENDERER_NAV_MESH).cast::<Ptr>() = nav_mesh;
        *this.add(NAV_MESH_RENDERER_UPDATED_NAV_MESH).cast::<bool>() = true;
    }
}

// NavMeshRenderer::Draw
pub(crate) unsafe extern "C" fn nav_mesh_renderer_draw(this: Ptr) {
    unsafe {
        ffi::nav_mesh_renderer_draw_collision(this);
        ffi::nav_mesh_renderer_draw_nav_mesh(this);
        *this.add(NAV_MESH_RENDERER_UPDATED_NAV_MESH).cast::<bool>() = false;
    }
}

// NavMeshRenderer::SetCollisionMeshVisible
pub(crate) unsafe extern "C" fn nav_mesh_renderer_set_collision_mesh_visible(this: Ptr, v: bool) {
    unsafe {
        *this
            .add(NAV_MESH_RENDERER_COLLISION_MESH_VISIBLE)
            .cast::<bool>() = v;
    }
}

// NavMeshRenderer::SetNavMeshVisible
pub(crate) unsafe extern "C" fn nav_mesh_renderer_set_nav_mesh_visible(this: Ptr, v: bool) {
    unsafe {
        *this.add(NAV_MESH_RENDERER_NAV_MESH_VISIBLE).cast::<bool>() = v;
    }
}

// NavMeshRenderer::IsCollisionMeshVisible
pub(crate) unsafe extern "C" fn nav_mesh_renderer_is_collision_mesh_visible(this: Ptr) -> bool {
    unsafe {
        *this
            .add(NAV_MESH_RENDERER_COLLISION_MESH_VISIBLE)
            .cast::<bool>()
    }
}

// NavMeshRenderer::IsNavMeshVisible
pub(crate) unsafe extern "C" fn nav_mesh_renderer_is_nav_mesh_visible(this: Ptr) -> bool {
    unsafe { *this.add(NAV_MESH_RENDERER_NAV_MESH_VISIBLE).cast::<bool>() }
}

// NavMeshRenderer::DrawCollision
pub(crate) unsafe extern "C" fn nav_mesh_renderer_draw_collision(this: Ptr) {
    unsafe {
        if (*this.add(NAV_MESH_RENDERER_UPDATED_NAV_MESH).cast::<bool>()
            && !(*this.add(NAV_MESH_RENDERER_NAV_MESH).cast::<Ptr>()).is_null())
            && !(ffi::nav_mesh_get_collision_mesh(
                *this.add(NAV_MESH_RENDERER_NAV_MESH).cast::<Ptr>(),
            ))
            .is_null()
        {
            let col_mesh: Ptr = ffi::nav_mesh_get_collision_mesh(
                *this.add(NAV_MESH_RENDERER_NAV_MESH).cast::<Ptr>(),
            );
            ffi::vbo_container_fill(
                this.add(NAV_MESH_RENDERER_COLLISION_MESH_VERTICES),
                ((K_VBO_DYNAMIC as i32) | (K_VBO_FLOAT as i32)) as i8,
                (ffi::rc_mesh_loader_obj_get_vert_count(col_mesh).wrapping_mul(3i32) as u64)
                    .wrapping_mul(4u64) as u32,
                ffi::rc_mesh_loader_obj_get_verts(col_mesh),
            );
            let faces: Ptr = ffi::og_malloc(
                (ffi::rc_mesh_loader_obj_get_tri_count(col_mesh).wrapping_mul(3i32) as u64)
                    .wrapping_mul(4u64),
                0i32 as u8,
            );
            {
                let mut i: i32 = 0i32;
                while i < ffi::rc_mesh_loader_obj_get_tri_count(col_mesh).wrapping_mul(3i32) {
                    {
                        *(array_element::<4>(faces, i as isize)).cast::<u32>() =
                            *(array_element::<4>(
                                ffi::rc_mesh_loader_obj_get_tris(col_mesh),
                                i as isize,
                            ))
                            .cast::<i32>() as u32;
                    }
                    i = i.wrapping_add(1i32);
                }
            }
            ffi::vbo_container_fill(
                this.add(NAV_MESH_RENDERER_COLLISION_MESH_FACES),
                ((K_VBO_DYNAMIC as i32) | (K_VBO_ELEMENT as i32)) as i8,
                (ffi::rc_mesh_loader_obj_get_tri_count(col_mesh).wrapping_mul(3i32) as u64)
                    .wrapping_mul(4u64) as u32,
                faces,
            );
        }
        if ffi::nav_mesh_renderer_is_collision_mesh_visible(this) {
            if ffi::vbo_container_valid(this.add(NAV_MESH_RENDERER_COLLISION_MESH_VERTICES))
                && ffi::vbo_container_valid(this.add(NAV_MESH_RENDERER_COLLISION_MESH_FACES))
            {
                let shaders: Ptr = ffi::shaders_instance();
                let cam: Ptr = ffi::active_cameras_get();
                let graphics: Ptr = ffi::graphics_instance();
                let shader_id: i32 = {
                    let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::shaders_return_program(
                        shaders,
                        tmp.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"debug_fill #NAV_COLLISION_MESH"));
                        }),
                        K_GEOMETRY,
                    )
                };
                ffi::shaders_set_program(shaders, shader_id);
                {
                    let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_3 = std::pin::pin!(Storage::<64>::new(None));
                    let tmp_4 = std::pin::pin!(Storage::<64>::new(None));
                    let tmp_5 = std::pin::pin!(Storage::<64>::new(None));
                    ffi::shaders_set_uniform_mat4(
                        shaders,
                        tmp_2.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"mvp"));
                        }),
                        ffi::mat4_as_const_float(tmp_5.create(|dst| {
                            ffi::mat4_star(
                                dst,
                                tmp_3.create(|dst| {
                                    ffi::camera_get_proj_matrix(dst, cam);
                                }),
                                tmp_4.create(|dst| {
                                    ffi::camera_get_view_matrix(dst, cam);
                                }),
                            );
                        })),
                    );
                }
                {
                    let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::shaders_set_uniform_vec3(
                        shaders,
                        tmp_6.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"camera_forward"));
                        }),
                        ffi::camera_get_facing(cam),
                    );
                }
                // Overgrowth Online (GL 4.6 stage 2.4): positions only
                static ONCE_LAYOUT: OnceValue<96> = OnceValue::new(Some(ffi::drop_vertex_layout));
                let layout = ONCE_LAYOUT.get(|dst| {
                    ffi::init_vertex_layout(dst);
                });
                if ffi::vertex_layout_count(layout) == 0i32 {
                    ffi::vertex_layout_add(layout, c_text(c"vert_attrib"), 0i32 as u32, 3i32);
                }
                let vbos_storage = std::pin::pin!(Storage::<8>::new(None));
                let vbos = vbos_storage.create(|dst| {
                    {
                        zero_bytes(dst, 8);
                        *dst.add(0).cast::<Ptr>() =
                            this.add(NAV_MESH_RENDERER_COLLISION_MESH_VERTICES);
                    };
                });
                ffi::graphics_begin_vertex_layout(
                    graphics,
                    layout,
                    shader_id,
                    vbos,
                    ffi::vbo_container_id(this.add(NAV_MESH_RENDERER_COLLISION_MESH_FACES)),
                );
                ffi::graphics_draw_elements(
                    graphics,
                    4i32 as u32,
                    (ffi::vbo_container_size(this.add(NAV_MESH_RENDERER_COLLISION_MESH_FACES))
                        as u64)
                        .wrapping_div(4u64) as u32,
                    5125i32 as u32,
                    NULL,
                );
                ffi::graphics_end_vertex_layout(graphics);
                ffi::graphics_reset_vertex_attrib_arrays(graphics);
            } else {
                {
                    crate::logging::Line::new(ERROR, b"__", b"navmeshrenderer.cpp", 121)
                        .bytes(b"Error")
                        .newline();
                }
            }
        }
    }
}

// NavMeshRenderer::DrawNavMesh
pub(crate) unsafe extern "C" fn nav_mesh_renderer_draw_nav_mesh(this: Ptr) {
    unsafe {
        // We could make this selective and only render nearby tiles instead of all global ones.
        if *this.add(NAV_MESH_RENDERER_UPDATED_NAV_MESH).cast::<bool>()
            && !(*this.add(NAV_MESH_RENDERER_NAV_MESH).cast::<Ptr>()).is_null()
        {
            let mesh: Ptr =
                ffi::nav_mesh_get_nav_mesh(*this.add(NAV_MESH_RENDERER_NAV_MESH).cast::<Ptr>());
            let data_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
            let data = data_storage.create(|dst| {
                ffi::init_vector(dst);
            });
            let edge_data_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
            let edge_data = edge_data_storage.create(|dst| {
                ffi::init_vector(dst);
            });
            let thick_edge_data_storage =
                std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
            let thick_edge_data = thick_edge_data_storage.create(|dst| {
                ffi::init_vector(dst);
            });
            {
                let mut i: i32 = 0i32;
                while i < ffi::dt_nav_mesh_get_max_tiles(mesh) {
                    'body_1: {
                        let tile: Ptr = ffi::dt_nav_mesh_get_tile(mesh, i);
                        if (*tile.add(DT_MESH_TILE_HEADER).cast::<Ptr>()).is_null() {
                            break 'body_1;
                        }
                        {
                            let mut j: i32 = 0i32;
                            while j < *((*tile.add(DT_MESH_TILE_HEADER).cast::<Ptr>())
                                .add(DT_MESH_HEADER_OFF_MESH_CON_COUNT))
                            .cast::<i32>()
                            {
                                {
                                    {
                                        crate::logging::Line::new(
                                            INFO,
                                            b"__",
                                            b"navmeshrenderer.cpp",
                                            142,
                                        )
                                        .bytes(b"There is an off mesh con in tile ")
                                        .number((i) as i32)
                                        .newline();
                                    }
                                    let off_mesh_con: Ptr = array_element::<36>(
                                        *tile.add(DT_MESH_TILE_OFF_MESH_CONS).cast::<Ptr>(),
                                        j as isize,
                                    );
                                    if !off_mesh_con.is_null() {}
                                }
                                j = j.wrapping_add(1i32);
                            }
                        }
                        {
                            let mut j_2: i32 = 0i32;
                            while j_2
                                < *((*tile.add(DT_MESH_TILE_HEADER).cast::<Ptr>())
                                    .add(DT_MESH_HEADER_POLY_COUNT))
                                .cast::<i32>()
                            {
                                {
                                    let poly: Ptr = array_element::<32>(
                                        *tile.add(DT_MESH_TILE_POLYS).cast::<Ptr>(),
                                        j_2 as isize,
                                    );
                                    let ip: u32 = (((poly as isize
                                        - *tile.add(DT_MESH_TILE_POLYS).cast::<Ptr>() as isize)
                                        / 32)
                                        as i64)
                                        as u32;
                                    if (ffi::dt_poly_get_type(poly) as i32)
                                        == (DT_POLYTYPE_OFFMESH_CONNECTION as i32)
                                    {
                                        {
                                            crate::logging::Line::new(
                                                INFO,
                                                b"__",
                                                b"navmeshrenderer.cpp",
                                                155,
                                            )
                                            .bytes(b"Offmesh connection!")
                                            .newline();
                                        }
                                    } else {
                                        let pd: Ptr = array_element::<12>(
                                            *tile.add(DT_MESH_TILE_DETAIL_MESHES).cast::<Ptr>(),
                                            ip as isize,
                                        );
                                        {
                                            let mut i_2: i32 = 0i32;
                                            while i_2
                                                < (*pd.add(DT_POLY_DETAIL_TRI_COUNT).cast::<u8>()
                                                    as i32)
                                            {
                                                {
                                                    let t: Ptr = array_element::<1>(
                                                        *tile
                                                            .add(DT_MESH_TILE_DETAIL_TRIS)
                                                            .cast::<Ptr>(),
                                                        ((*pd
                                                            .add(DT_POLY_DETAIL_TRI_BASE)
                                                            .cast::<u32>())
                                                        .wrapping_add(i_2 as u32))
                                                        .wrapping_mul(4i32 as u32)
                                                            as isize,
                                                    );
                                                    {
                                                        let mut j_3: i32 = 0i32;
                                                        while j_3 < 3i32 {
                                                            {
                                                                if (*(array_element::<1>(
                                                                    t,
                                                                    j_3 as isize,
                                                                ))
                                                                .cast::<u8>()
                                                                    as i32)
                                                                    < (*poly
                                                                        .add(DT_POLY_VERT_COUNT)
                                                                        .cast::<u8>()
                                                                        as i32)
                                                                {
                                                                    ffi::vector_push_back(
                                                                        data,
                                                                         array_element::<4>(
                                                                            *tile.add(DT_MESH_TILE_VERTS).cast::<Ptr>(),
                                                                             (*(array_element::<2>(
                                                                                poly.add(DT_POLY_VERTS),
                                                                                 *(array_element::<1>(t, j_3 as isize)).cast::<u8>() as isize
                                                                            )).cast::<u16>() as i32).wrapping_mul(3i32) as isize
                                                                        )
                                                                    );
                                                                    ffi::vector_push_back(
                                                                        data,
                                                                         array_element::<4>(
                                                                            *tile.add(DT_MESH_TILE_VERTS).cast::<Ptr>(),
                                                                             ((*(array_element::<2>(
                                                                                poly.add(DT_POLY_VERTS),
                                                                                 *(array_element::<1>(t, j_3 as isize)).cast::<u8>() as isize
                                                                            )).cast::<u16>() as i32).wrapping_mul(3i32)).wrapping_add(1i32) as isize
                                                                        )
                                                                    );
                                                                    ffi::vector_push_back(
                                                                        data,
                                                                         array_element::<4>(
                                                                            *tile.add(DT_MESH_TILE_VERTS).cast::<Ptr>(),
                                                                             ((*(array_element::<2>(
                                                                                poly.add(DT_POLY_VERTS),
                                                                                 *(array_element::<1>(t, j_3 as isize)).cast::<u8>() as isize
                                                                            )).cast::<u16>() as i32).wrapping_mul(3i32)).wrapping_add(2i32) as isize
                                                                        )
                                                                    );
                                                                } else {
                                                                    ffi::vector_push_back(
                                                                        data,
                                                                         array_element::<4>(
                                                                            *tile.add(DT_MESH_TILE_DETAIL_VERTS).cast::<Ptr>(),
                                                                             (((*pd.add(DT_POLY_DETAIL_VERT_BASE).cast::<u32>()).wrapping_add(*(array_element::<1>(t, j_3 as isize)).cast::<u8>() as u32)).wrapping_sub(*poly.add(DT_POLY_VERT_COUNT).cast::<u8>() as u32)).wrapping_mul(3i32 as u32) as isize
                                                                        )
                                                                    );
                                                                    ffi::vector_push_back(
                                                                        data,
                                                                         array_element::<4>(
                                                                            *tile.add(DT_MESH_TILE_DETAIL_VERTS).cast::<Ptr>(),
                                                                             ((((*pd.add(DT_POLY_DETAIL_VERT_BASE).cast::<u32>()).wrapping_add(*(array_element::<1>(t, j_3 as isize)).cast::<u8>() as u32)).wrapping_sub(*poly.add(DT_POLY_VERT_COUNT).cast::<u8>() as u32)).wrapping_mul(3i32 as u32)).wrapping_add(1i32 as u32) as isize
                                                                        )
                                                                    );
                                                                    ffi::vector_push_back(
                                                                        data,
                                                                         array_element::<4>(
                                                                            *tile.add(DT_MESH_TILE_DETAIL_VERTS).cast::<Ptr>(),
                                                                             ((((*pd.add(DT_POLY_DETAIL_VERT_BASE).cast::<u32>()).wrapping_add(*(array_element::<1>(t, j_3 as isize)).cast::<u8>() as u32)).wrapping_sub(*poly.add(DT_POLY_VERT_COUNT).cast::<u8>() as u32)).wrapping_mul(3i32 as u32)).wrapping_add(2i32 as u32) as isize
                                                                        )
                                                                    );
                                                                }
                                                            }
                                                            j_3 = j_3.wrapping_add(1i32);
                                                        }
                                                    }
                                                }
                                                i_2 = i_2.wrapping_add(1i32);
                                            }
                                        }
                                        {
                                            let mut i_3: i32 = 1i32;
                                            while i_3
                                                < (*poly.add(DT_POLY_VERT_COUNT).cast::<u8>()
                                                    as i32)
                                            {
                                                {
                                                    let mut dest: Ptr = NULL;
                                                    // Check if outer edge.
                                                    if (*(array_element::<2>(
                                                        poly.add(DT_POLY_NEIS),
                                                        i_3.wrapping_sub(1i32) as isize,
                                                    ))
                                                    .cast::<u16>()
                                                        as i32)
                                                        == 0i32
                                                    {
                                                        dest = thick_edge_data;
                                                    } else {
                                                        dest = edge_data;
                                                    }
                                                    ffi::vector_push_back(
                                                        dest,
                                                        array_element::<4>(
                                                            *tile
                                                                .add(DT_MESH_TILE_VERTS)
                                                                .cast::<Ptr>(),
                                                            ((*(array_element::<2>(
                                                                poly.add(DT_POLY_VERTS),
                                                                i_3.wrapping_sub(1i32) as isize,
                                                            ))
                                                            .cast::<u16>()
                                                                as i32)
                                                                .wrapping_mul(3i32))
                                                            .wrapping_add(0i32)
                                                                as isize,
                                                        ),
                                                    );
                                                    ffi::vector_push_back(
                                                        dest,
                                                        array_element::<4>(
                                                            *tile
                                                                .add(DT_MESH_TILE_VERTS)
                                                                .cast::<Ptr>(),
                                                            ((*(array_element::<2>(
                                                                poly.add(DT_POLY_VERTS),
                                                                i_3.wrapping_sub(1i32) as isize,
                                                            ))
                                                            .cast::<u16>()
                                                                as i32)
                                                                .wrapping_mul(3i32))
                                                            .wrapping_add(1i32)
                                                                as isize,
                                                        ),
                                                    );
                                                    ffi::vector_push_back(
                                                        dest,
                                                        array_element::<4>(
                                                            *tile
                                                                .add(DT_MESH_TILE_VERTS)
                                                                .cast::<Ptr>(),
                                                            ((*(array_element::<2>(
                                                                poly.add(DT_POLY_VERTS),
                                                                i_3.wrapping_sub(1i32) as isize,
                                                            ))
                                                            .cast::<u16>()
                                                                as i32)
                                                                .wrapping_mul(3i32))
                                                            .wrapping_add(2i32)
                                                                as isize,
                                                        ),
                                                    );
                                                    ffi::vector_push_back(
                                                        dest,
                                                        array_element::<4>(
                                                            *tile
                                                                .add(DT_MESH_TILE_VERTS)
                                                                .cast::<Ptr>(),
                                                            ((*(array_element::<2>(
                                                                poly.add(DT_POLY_VERTS),
                                                                i_3 as isize,
                                                            ))
                                                            .cast::<u16>()
                                                                as i32)
                                                                .wrapping_mul(3i32))
                                                            .wrapping_add(0i32)
                                                                as isize,
                                                        ),
                                                    );
                                                    ffi::vector_push_back(
                                                        dest,
                                                        array_element::<4>(
                                                            *tile
                                                                .add(DT_MESH_TILE_VERTS)
                                                                .cast::<Ptr>(),
                                                            ((*(array_element::<2>(
                                                                poly.add(DT_POLY_VERTS),
                                                                i_3 as isize,
                                                            ))
                                                            .cast::<u16>()
                                                                as i32)
                                                                .wrapping_mul(3i32))
                                                            .wrapping_add(1i32)
                                                                as isize,
                                                        ),
                                                    );
                                                    ffi::vector_push_back(
                                                        dest,
                                                        array_element::<4>(
                                                            *tile
                                                                .add(DT_MESH_TILE_VERTS)
                                                                .cast::<Ptr>(),
                                                            ((*(array_element::<2>(
                                                                poly.add(DT_POLY_VERTS),
                                                                i_3 as isize,
                                                            ))
                                                            .cast::<u16>()
                                                                as i32)
                                                                .wrapping_mul(3i32))
                                                            .wrapping_add(2i32)
                                                                as isize,
                                                        ),
                                                    );
                                                }
                                                i_3 = i_3.wrapping_add(1i32);
                                            }
                                        }
                                        if (*poly.add(DT_POLY_VERT_COUNT).cast::<u8>() as i32)
                                            > 2i32
                                        {
                                            let mut dest_2: Ptr = NULL;
                                            // Check if outer edge.
                                            if (*(array_element::<2>(
                                                poly.add(DT_POLY_NEIS),
                                                (*poly.add(DT_POLY_VERT_COUNT).cast::<u8>() as i32)
                                                    .wrapping_sub(1i32)
                                                    as isize,
                                            ))
                                            .cast::<u16>()
                                                as i32)
                                                == 0i32
                                            {
                                                dest_2 = thick_edge_data;
                                            } else {
                                                dest_2 = edge_data;
                                            }
                                            ffi::vector_push_back(
                                                dest_2,
                                                array_element::<4>(
                                                    *tile.add(DT_MESH_TILE_VERTS).cast::<Ptr>(),
                                                    ((*(array_element::<2>(
                                                        poly.add(DT_POLY_VERTS),
                                                        (*poly.add(DT_POLY_VERT_COUNT).cast::<u8>()
                                                            as i32)
                                                            .wrapping_sub(1i32)
                                                            as isize,
                                                    ))
                                                    .cast::<u16>()
                                                        as i32)
                                                        .wrapping_mul(3i32))
                                                    .wrapping_add(0i32)
                                                        as isize,
                                                ),
                                            );
                                            ffi::vector_push_back(
                                                dest_2,
                                                array_element::<4>(
                                                    *tile.add(DT_MESH_TILE_VERTS).cast::<Ptr>(),
                                                    ((*(array_element::<2>(
                                                        poly.add(DT_POLY_VERTS),
                                                        (*poly.add(DT_POLY_VERT_COUNT).cast::<u8>()
                                                            as i32)
                                                            .wrapping_sub(1i32)
                                                            as isize,
                                                    ))
                                                    .cast::<u16>()
                                                        as i32)
                                                        .wrapping_mul(3i32))
                                                    .wrapping_add(1i32)
                                                        as isize,
                                                ),
                                            );
                                            ffi::vector_push_back(
                                                dest_2,
                                                array_element::<4>(
                                                    *tile.add(DT_MESH_TILE_VERTS).cast::<Ptr>(),
                                                    ((*(array_element::<2>(
                                                        poly.add(DT_POLY_VERTS),
                                                        (*poly.add(DT_POLY_VERT_COUNT).cast::<u8>()
                                                            as i32)
                                                            .wrapping_sub(1i32)
                                                            as isize,
                                                    ))
                                                    .cast::<u16>()
                                                        as i32)
                                                        .wrapping_mul(3i32))
                                                    .wrapping_add(2i32)
                                                        as isize,
                                                ),
                                            );
                                            ffi::vector_push_back(
                                                dest_2,
                                                array_element::<4>(
                                                    *tile.add(DT_MESH_TILE_VERTS).cast::<Ptr>(),
                                                    ((*poly.add(DT_POLY_VERTS).cast::<u16>()
                                                        as i32)
                                                        .wrapping_mul(3i32))
                                                    .wrapping_add(0i32)
                                                        as isize,
                                                ),
                                            );
                                            ffi::vector_push_back(
                                                dest_2,
                                                array_element::<4>(
                                                    *tile.add(DT_MESH_TILE_VERTS).cast::<Ptr>(),
                                                    ((*poly.add(DT_POLY_VERTS).cast::<u16>()
                                                        as i32)
                                                        .wrapping_mul(3i32))
                                                    .wrapping_add(1i32)
                                                        as isize,
                                                ),
                                            );
                                            ffi::vector_push_back(
                                                dest_2,
                                                array_element::<4>(
                                                    *tile.add(DT_MESH_TILE_VERTS).cast::<Ptr>(),
                                                    ((*poly.add(DT_POLY_VERTS).cast::<u16>()
                                                        as i32)
                                                        .wrapping_mul(3i32))
                                                    .wrapping_add(2i32)
                                                        as isize,
                                                ),
                                            );
                                        }
                                    }
                                }
                                j_2 = j_2.wrapping_add(1i32);
                            }
                        }
                    }
                    i = i.wrapping_add(1i32);
                }
            }
            if !(view::elements::<4>(data).is_empty()) {
                ffi::vbo_container_fill(
                    this.add(NAV_MESH_RENDERER_NAVMESH_VERTICES),
                    ((K_VBO_DYNAMIC as i32) | (K_VBO_FLOAT as i32)) as i8,
                    (view::elements::<4>(data).len()).wrapping_mul(4u64) as u32,
                    view::elements::<4>(data).get(0i32 as u64),
                );
            }
            if !(view::elements::<4>(edge_data).is_empty()) {
                ffi::vbo_container_fill(
                    this.add(NAV_MESH_RENDERER_NAVMESH_EDGES),
                    ((K_VBO_DYNAMIC as i32) | (K_VBO_FLOAT as i32)) as i8,
                    (view::elements::<4>(edge_data).len()).wrapping_mul(4u64) as u32,
                    view::elements::<4>(edge_data).get(0i32 as u64),
                );
            }
            if !(view::elements::<4>(thick_edge_data).is_empty()) {
                ffi::vbo_container_fill(
                    this.add(NAV_MESH_RENDERER_NAVMESH_THICK_EDGES),
                    ((K_VBO_DYNAMIC as i32) | (K_VBO_FLOAT as i32)) as i8,
                    (view::elements::<4>(thick_edge_data).len()).wrapping_mul(4u64) as u32,
                    view::elements::<4>(thick_edge_data).get(0i32 as u64),
                );
            }
        }
        if ffi::nav_mesh_renderer_is_nav_mesh_visible(this) {
            if ffi::vbo_container_valid(this.add(NAV_MESH_RENDERER_NAVMESH_VERTICES)) {
                let shaders: Ptr = ffi::shaders_instance();
                let cam: Ptr = ffi::active_cameras_get();
                let graphics: Ptr = ffi::graphics_instance();
                let shader_id: i32 = {
                    let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::shaders_return_program_2(
                        shaders,
                        tmp_3.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"debug_fill #STIPPLING"));
                        }),
                    )
                };
                ffi::shaders_set_program(shaders, shader_id);
                {
                    let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_5 = std::pin::pin!(Storage::<64>::new(None));
                    let tmp_6 = std::pin::pin!(Storage::<64>::new(None));
                    let tmp_7 = std::pin::pin!(Storage::<64>::new(None));
                    ffi::shaders_set_uniform_mat4(
                        shaders,
                        tmp_4.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"mvp"));
                        }),
                        ffi::mat4_as_const_float(tmp_7.create(|dst| {
                            ffi::mat4_star(
                                dst,
                                tmp_5.create(|dst| {
                                    ffi::camera_get_proj_matrix(dst, cam);
                                }),
                                tmp_6.create(|dst| {
                                    ffi::camera_get_view_matrix(dst, cam);
                                }),
                            );
                        })),
                    );
                }
                {
                    let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_9 = std::pin::pin!(Storage::<12>::new(None));
                    ffi::shaders_set_uniform_vec3(
                        shaders,
                        tmp_8.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"close_stipple_color"));
                        }),
                        tmp_9.create(|dst| {
                            (view::Components::<3>([0.1_f32, 0.8_f32, 1.0f32])).store(dst);
                        }),
                    );
                }
                {
                    let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_11 = std::pin::pin!(Storage::<12>::new(None));
                    ffi::shaders_set_uniform_vec3(
                        shaders,
                        tmp_10.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"far_stipple_color"));
                        }),
                        tmp_11.create(|dst| {
                            (view::Components::<3>([0.25f32, 0.29_f32, 0.3_f32])).store(dst);
                        }),
                    );
                }
                {
                    let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::shaders_set_uniform_vec3(
                        shaders,
                        tmp_12.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"camera_forward"));
                        }),
                        ffi::camera_get_facing(cam),
                    );
                }
                {
                    let tmp_13 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_14 = std::pin::pin!(Storage::<12>::new(None));
                    ffi::shaders_set_uniform_vec3(
                        shaders,
                        tmp_13.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"camera_position"));
                        }),
                        tmp_14.create(|dst| {
                            ffi::camera_get_pos(cam).store(dst);
                        }),
                    );
                }
                // Overgrowth Online (GL 4.6 stage 2.4): positions only
                static ONCE_LAYOUT: OnceValue<96> = OnceValue::new(Some(ffi::drop_vertex_layout));
                let layout = ONCE_LAYOUT.get(|dst| {
                    ffi::init_vertex_layout(dst);
                });
                if ffi::vertex_layout_count(layout) == 0i32 {
                    ffi::vertex_layout_add(layout, c_text(c"vert_attrib"), 0i32 as u32, 3i32);
                }
                let vbos_storage = std::pin::pin!(Storage::<8>::new(None));
                let vbos = vbos_storage.create(|dst| {
                    {
                        zero_bytes(dst, 8);
                        *dst.add(0).cast::<Ptr>() = this.add(NAV_MESH_RENDERER_NAVMESH_VERTICES);
                    };
                });
                ffi::graphics_begin_vertex_layout(graphics, layout, shader_id, vbos, 0i32 as u32);
                ffi::graphics_draw_arrays(
                    graphics,
                    4i32 as u32,
                    0i32,
                    (ffi::vbo_container_size(this.add(NAV_MESH_RENDERER_NAVMESH_VERTICES)) as u64)
                        .wrapping_div(4u64.wrapping_mul(3i32 as u64)) as u32,
                );
                ffi::graphics_end_vertex_layout(graphics);
                ffi::graphics_reset_vertex_attrib_arrays(graphics);
            } else {
                {
                    crate::logging::Line::new(ERROR, b"__", b"navmeshrenderer.cpp", 254)
                        .bytes(b"Error")
                        .newline();
                }
            }
            if ffi::vbo_container_valid(this.add(NAV_MESH_RENDERER_NAVMESH_EDGES))
                || ffi::vbo_container_valid(this.add(NAV_MESH_RENDERER_NAVMESH_THICK_EDGES))
            {
                let shaders_2: Ptr = ffi::shaders_instance();
                let graphics_2: Ptr = ffi::graphics_instance();
                let cam_2: Ptr = ffi::active_cameras_get();
                let shader_id_2: i32 = {
                    let tmp_16 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::shaders_return_program_2(
                        shaders_2,
                        tmp_16.create(|dst| {
                            ffi::init_basic_string(
                                dst,
                                c_text(c"3d_color #COLOR_UNIFORM #NO_VELOCITY_BUF"),
                            );
                        }),
                    )
                };
                ffi::shaders_set_program(shaders_2, shader_id_2);
                {
                    let tmp_17 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_18 = std::pin::pin!(Storage::<64>::new(None));
                    let tmp_19 = std::pin::pin!(Storage::<64>::new(None));
                    let tmp_20 = std::pin::pin!(Storage::<64>::new(None));
                    ffi::shaders_set_uniform_mat4(
                        shaders_2,
                        tmp_17.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"mvp"));
                        }),
                        ffi::mat4_as_const_float(tmp_20.create(|dst| {
                            ffi::mat4_star(
                                dst,
                                tmp_18.create(|dst| {
                                    ffi::camera_get_proj_matrix(dst, cam_2);
                                }),
                                tmp_19.create(|dst| {
                                    ffi::camera_get_view_matrix(dst, cam_2);
                                }),
                            );
                        })),
                    );
                }
                // Overgrowth Online (GL 4.6 stage 2.4): positions only, an edge buffer per draw
                static ONCE_LAYOUT_2: OnceValue<96> = OnceValue::new(Some(ffi::drop_vertex_layout));
                let layout_2 = ONCE_LAYOUT_2.get(|dst| {
                    ffi::init_vertex_layout(dst);
                });
                if ffi::vertex_layout_count(layout_2) == 0i32 {
                    ffi::vertex_layout_add(layout_2, c_text(c"vert_attrib"), 0i32 as u32, 3i32);
                }
                if ffi::vbo_container_valid(this.add(NAV_MESH_RENDERER_NAVMESH_EDGES)) {
                    {
                        let tmp_21 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_22 = std::pin::pin!(Storage::<16>::new(None));
                        ffi::shaders_set_uniform_vec4(
                            shaders_2,
                            tmp_21.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"color_uniform"));
                            }),
                            tmp_22.create(|dst| {
                                (view::Components::<4>([0.1_f32, 0.1_f32, 0.1_f32, 1.0f32]))
                                    .store(dst);
                            }),
                        );
                    }
                    let vbos_2_storage = std::pin::pin!(Storage::<8>::new(None));
                    let vbos_2 = vbos_2_storage.create(|dst| {
                        {
                            zero_bytes(dst, 8);
                            *dst.add(0).cast::<Ptr>() = this.add(NAV_MESH_RENDERER_NAVMESH_EDGES);
                        };
                    });
                    ffi::graphics_begin_vertex_layout(
                        graphics_2,
                        layout_2,
                        shader_id_2,
                        vbos_2,
                        0i32 as u32,
                    );
                    ffi::graphics_draw_arrays(
                        graphics_2,
                        1i32 as u32,
                        0i32,
                        (ffi::vbo_container_size(this.add(NAV_MESH_RENDERER_NAVMESH_EDGES)) as u64)
                            .wrapping_div(4u64.wrapping_mul(3i32 as u64))
                            as u32,
                    );
                }
                if ffi::vbo_container_valid(this.add(NAV_MESH_RENDERER_NAVMESH_THICK_EDGES)) {
                    ffi::graphics_set_line_width(graphics_2, 3i32);
                    {
                        let tmp_23 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_24 = std::pin::pin!(Storage::<16>::new(None));
                        ffi::shaders_set_uniform_vec4(
                            shaders_2,
                            tmp_23.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"color_uniform"));
                            }),
                            tmp_24.create(|dst| {
                                (view::Components::<4>([
                                    (0.0f64 as f32),
                                    (0.0f64 as f32),
                                    (0.0f64 as f32),
                                    (1.0f64 as f32),
                                ]))
                                .store(dst);
                            }),
                        );
                    }
                    let vbos_3_storage = std::pin::pin!(Storage::<8>::new(None));
                    let vbos_3 = vbos_3_storage.create(|dst| {
                        {
                            zero_bytes(dst, 8);
                            *dst.add(0).cast::<Ptr>() =
                                this.add(NAV_MESH_RENDERER_NAVMESH_THICK_EDGES);
                        };
                    });
                    ffi::graphics_begin_vertex_layout(
                        graphics_2,
                        layout_2,
                        shader_id_2,
                        vbos_3,
                        0i32 as u32,
                    );
                    ffi::graphics_draw_arrays(
                        graphics_2,
                        1i32 as u32,
                        0i32,
                        (ffi::vbo_container_size(this.add(NAV_MESH_RENDERER_NAVMESH_THICK_EDGES))
                            as u64)
                            .wrapping_div(4u64.wrapping_mul(3i32 as u64))
                            as u32,
                    );
                }
                ffi::graphics_end_vertex_layout(graphics_2);
                ffi::graphics_reset_vertex_attrib_arrays(graphics_2);
            }
        }
    }
}

pub(crate) unsafe extern "C" fn release_1(p: crate::Ptr) {
    unsafe {
        for slot in [
            NAV_MESH_RENDERER_NAVMESH_THICK_EDGES,
            NAV_MESH_RENDERER_NAVMESH_EDGES,
            NAV_MESH_RENDERER_NAVMESH_VERTICES,
            NAV_MESH_RENDERER_COLLISION_MESH_FACES,
            NAV_MESH_RENDERER_COLLISION_MESH_VERTICES,
        ] {
            super::vbocontainer::destroy_vbo_container_vbo_container(p.add(slot));
        }
    }
}
