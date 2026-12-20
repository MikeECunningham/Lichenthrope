//! Graphics/lightprobecollection from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: lightprobecollection.cpp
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
#[path = "bindings/lightprobecollection.rs"]
mod ffi;
mod delaunay;
mod gpu;
#[cfg(test)]
mod maps;
pub(crate) mod mesh;
use crate::{NULL, OnceValue, Ptr, Storage, array_element, c_text, view, zero_bytes};
pub(crate) use gpu::{ensure, field};

const LIGHT_PROBE_COLLECTION_CUBE_MAP: usize = 0;
const LIGHT_PROBE_COLLECTION_AMBIENT_3D_TEX: usize = 4;
const LIGHT_PROBE_COLLECTION_LIGHT_PROBES: usize = 8;
const LIGHT_PROBE_COLLECTION_TET_MESH: usize = 32;
const LIGHT_PROBE_COLLECTION_LIGHT_PROBE_TEXTURE_BUFFER: usize = 136;
const LIGHT_PROBE_COLLECTION_GRID_TEXTURE_BUFFER: usize = 140;
const LIGHT_PROBE_COLLECTION_TO_PROCESS: usize = 144;
const LIGHT_PROBE_COLLECTION_GRID_LOOKUP: usize = 224;
const LIGHT_PROBE_COLLECTION_TET_MESH_VIZ_ENABLED: usize = 288;
const LIGHT_PROBE_COLLECTION_SHOW_PROBES: usize = 289;
const LIGHT_PROBE_COLLECTION_SHOW_PROBES_THROUGH_WALLS: usize = 290;
const LIGHT_PROBE_COLLECTION_PROBE_LIGHTING_ENABLED: usize = 291;
const LIGHT_PROBE_COLLECTION_LIGHT_VOLUME_ENABLED: usize = 292;
const LIGHT_PROBE_COLLECTION_PROBE_MODEL_ID: usize = 296;
const LIGHT_PROBE_COLLECTION_NEXT_ID: usize = 304;
const LIGHT_PROBE_COLLECTION_TET_MESH_NEEDS_UPDATE: usize = 300;
const GRID_LOOKUP_BOUNDS: usize = 0;
const GRID_LOOKUP_SUBDIVISIONS: usize = 24;
const LIGHT_PROBE_POS: usize = 4;
const LIGHT_PROBE_NEGATIVE: usize = 16;
const LIGHT_PROBE_ID: usize = 0;
const LIGHT_PROBE_UPDATE_ENTRY_ID: usize = 0;
const LIGHT_PROBE_UPDATE_ENTRY_PASS: usize = 4;
const LIGHT_PROBE_AMBIENT_CUBE_COLOR: usize = 20;
const VEC3_ENTRIES: usize = 0;
const GL_STATE_BLEND: usize = 2;
const GL_STATE_CULL_FACE: usize = 1;
const GL_STATE_DEPTH_TEST: usize = 0;
const GL_STATE_DEPTH_WRITE: usize = 3;
const MODEL_VBO_LOADED: usize = 404;
const MODEL_VBO_VERTICES: usize = 408;
const MODEL_VBO_FACES: usize = 548;
const MODEL_FACES: usize = 200;
const MIPMAPS: u32 = 0u32;
const K_LIGHT_PROBE: u32 = 1u32;

// LightProbeCollection::LightProbeCollection
pub(crate) unsafe extern "C" fn initialize_light_probe_collection_light_probe_collection(
    this: Ptr,
) {
    unsafe {
        ffi::init_texture_ref(this.add(LIGHT_PROBE_COLLECTION_CUBE_MAP));
        ffi::init_texture_ref(this.add(LIGHT_PROBE_COLLECTION_AMBIENT_3D_TEX));
        ffi::init_vector(this.add(LIGHT_PROBE_COLLECTION_LIGHT_PROBES));
        gpu::slot(this).write(gpu::Cache::default());
        ffi::init_texture_ref(this.add(LIGHT_PROBE_COLLECTION_LIGHT_PROBE_TEXTURE_BUFFER));
        ffi::init_texture_ref(this.add(LIGHT_PROBE_COLLECTION_GRID_TEXTURE_BUFFER));
        ffi::init_queue(this.add(LIGHT_PROBE_COLLECTION_TO_PROCESS));
        ffi::init_grid_lookup(this.add(LIGHT_PROBE_COLLECTION_GRID_LOOKUP));
        *this
            .add(LIGHT_PROBE_COLLECTION_TET_MESH_VIZ_ENABLED)
            .cast::<bool>() = false;
        *this.add(LIGHT_PROBE_COLLECTION_SHOW_PROBES).cast::<bool>() = false;
        *this
            .add(LIGHT_PROBE_COLLECTION_SHOW_PROBES_THROUGH_WALLS)
            .cast::<bool>() = false;
        *this
            .add(LIGHT_PROBE_COLLECTION_PROBE_LIGHTING_ENABLED)
            .cast::<bool>() = true;
        *this
            .add(LIGHT_PROBE_COLLECTION_LIGHT_VOLUME_ENABLED)
            .cast::<bool>() = true;
        *this
            .add(LIGHT_PROBE_COLLECTION_PROBE_MODEL_ID)
            .cast::<i32>() = 1i32.wrapping_neg();
        *this.add(LIGHT_PROBE_COLLECTION_NEXT_ID).cast::<i32>() = 0i32;
        *this
            .add(LIGHT_PROBE_COLLECTION_TET_MESH_NEEDS_UPDATE)
            .cast::<bool>() = false;
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp.create(|dst| {
                (view::Components::<3>([0.0f32, 0.0f32, 0.0f32])).store(dst);
            }))
            .store(
                this.add(LIGHT_PROBE_COLLECTION_GRID_LOOKUP)
                    .add(GRID_LOOKUP_BOUNDS),
            );
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp_2.create(|dst| {
                (view::Components::<3>([0.0f32, 0.0f32, 0.0f32])).store(dst);
            }))
            .store(
                this.add(LIGHT_PROBE_COLLECTION_GRID_LOOKUP)
                    .add(GRID_LOOKUP_BOUNDS)
                    .wrapping_add(12),
            );
        }
        *this
            .add(LIGHT_PROBE_COLLECTION_GRID_LOOKUP)
            .add(GRID_LOOKUP_SUBDIVISIONS)
            .cast::<i32>() = 0i32;
        *this
            .add(LIGHT_PROBE_COLLECTION_GRID_LOOKUP)
            .add(GRID_LOOKUP_SUBDIVISIONS)
            .wrapping_add(4)
            .cast::<i32>() = 0i32;
        *this
            .add(LIGHT_PROBE_COLLECTION_GRID_LOOKUP)
            .add(GRID_LOOKUP_SUBDIVISIONS)
            .wrapping_add(8)
            .cast::<i32>() = 0i32;
    }
}

// LightProbeCollection::AddProbe
pub(crate) unsafe extern "C" fn light_probe_collection_add_probe(
    this: Ptr,
    pos: Ptr,
    negative: bool,
    coeff: Ptr,
) -> i32 {
    unsafe {
        ffi::vector_resize(
            this.add(LIGHT_PROBE_COLLECTION_LIGHT_PROBES),
            (view::elements::<164>(this.add(LIGHT_PROBE_COLLECTION_LIGHT_PROBES)).len())
                .wrapping_add(1i32 as u64),
        );
        let probe: Ptr =
            view::elements::<164>(this.add(LIGHT_PROBE_COLLECTION_LIGHT_PROBES)).back();
        view::Components::<3>::load(pos).store(probe.add(LIGHT_PROBE_POS));
        *probe.add(LIGHT_PROBE_NEGATIVE).cast::<bool>() = negative;
        *probe.add(LIGHT_PROBE_ID).cast::<i32>() = {
            let place = this.add(LIGHT_PROBE_COLLECTION_NEXT_ID);
            let previous = *place.cast::<i32>();
            *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
            previous
        };
        if !negative && coeff.is_null() {
            let entry_storage = std::pin::pin!(Storage::<8>::new(None));
            let entry = entry_storage.create(|dst| {
                zero_bytes(dst, 8);
            });
            *entry.add(LIGHT_PROBE_UPDATE_ENTRY_ID).cast::<i32>() =
                *probe.add(LIGHT_PROBE_ID).cast::<i32>();
            *entry.add(LIGHT_PROBE_UPDATE_ENTRY_PASS).cast::<i32>() = 0i32;
            ffi::queue_push(this.add(LIGHT_PROBE_COLLECTION_TO_PROCESS), entry);
        } else {
            if !coeff.is_null() {
                {
                    let mut i: u32 = 0i32 as u32;
                    while i < (6i32 as u32) {
                        {
                            *((array_element::<12>(
                                probe.add(LIGHT_PROBE_AMBIENT_CUBE_COLOR),
                                i as isize,
                            ))
                            .add(VEC3_ENTRIES))
                            .cast::<f32>() = *(array_element::<4>(
                                coeff,
                                (i.wrapping_mul(3i32 as u32)).wrapping_add(0i32 as u32) as isize,
                            ))
                            .cast::<f32>();
                            *(((array_element::<12>(
                                probe.add(LIGHT_PROBE_AMBIENT_CUBE_COLOR),
                                i as isize,
                            ))
                            .add(VEC3_ENTRIES))
                            .wrapping_add(4))
                            .cast::<f32>() = *(array_element::<4>(
                                coeff,
                                (i.wrapping_mul(3i32 as u32)).wrapping_add(1i32 as u32) as isize,
                            ))
                            .cast::<f32>();
                            *(((array_element::<12>(
                                probe.add(LIGHT_PROBE_AMBIENT_CUBE_COLOR),
                                i as isize,
                            ))
                            .add(VEC3_ENTRIES))
                            .wrapping_add(8))
                            .cast::<f32>() = *(array_element::<4>(
                                coeff,
                                (i.wrapping_mul(3i32 as u32)).wrapping_add(2i32 as u32) as isize,
                            ))
                            .cast::<f32>();
                        }
                        i = i.wrapping_add(1u32);
                    }
                }
            }
        }
        *this
            .add(LIGHT_PROBE_COLLECTION_TET_MESH_NEEDS_UPDATE)
            .cast::<bool>() = true;
        *probe.add(LIGHT_PROBE_ID).cast::<i32>()
    }
}

// LightProbeCollection::MoveProbe
pub(crate) unsafe extern "C" fn light_probe_collection_move_probe(
    this: Ptr,
    id: i32,
    pos: Ptr,
) -> bool {
    unsafe {
        let probe: Ptr = ffi::light_probe_collection_get_probe_from_id(this, id);
        if !probe.is_null() {
            view::Components::<3>::load(pos).store(probe.add(LIGHT_PROBE_POS));
            let entry_storage = std::pin::pin!(Storage::<8>::new(None));
            let entry = entry_storage.create(|dst| {
                zero_bytes(dst, 8);
            });
            *entry.add(LIGHT_PROBE_UPDATE_ENTRY_ID).cast::<i32>() = id;
            *entry.add(LIGHT_PROBE_UPDATE_ENTRY_PASS).cast::<i32>() = 0i32;
            ffi::queue_push(this.add(LIGHT_PROBE_COLLECTION_TO_PROCESS), entry);
            *this
                .add(LIGHT_PROBE_COLLECTION_TET_MESH_NEEDS_UPDATE)
                .cast::<bool>() = true;
            true
        } else {
            false
        }
    }
}

// LightProbeCollection::SetNegative
pub(crate) unsafe extern "C" fn light_probe_collection_set_negative(
    this: Ptr,
    id: i32,
    negative: bool,
) -> bool {
    unsafe {
        let probe: Ptr = ffi::light_probe_collection_get_probe_from_id(this, id);
        if !probe.is_null() {
            *probe.add(LIGHT_PROBE_NEGATIVE).cast::<bool>() = negative;
            let entry_storage = std::pin::pin!(Storage::<8>::new(None));
            let entry = entry_storage.create(|dst| {
                zero_bytes(dst, 8);
            });
            *entry.add(LIGHT_PROBE_UPDATE_ENTRY_ID).cast::<i32>() = id;
            *entry.add(LIGHT_PROBE_UPDATE_ENTRY_PASS).cast::<i32>() = 0i32;
            ffi::queue_push(this.add(LIGHT_PROBE_COLLECTION_TO_PROCESS), entry);
            *this
                .add(LIGHT_PROBE_COLLECTION_TET_MESH_NEEDS_UPDATE)
                .cast::<bool>() = true;
            true
        } else {
            false
        }
    }
}

// LightProbeCollection::DeleteProbe
pub(crate) unsafe extern "C" fn light_probe_collection_delete_probe(this: Ptr, id: i32) -> bool {
    unsafe {
        {
            let mut i: i32 = 0i32;
            let len: i32 =
                view::elements::<164>(this.add(LIGHT_PROBE_COLLECTION_LIGHT_PROBES)).len() as i32;
            while i < len {
                {
                    if *((view::elements::<164>(this.add(LIGHT_PROBE_COLLECTION_LIGHT_PROBES))
                        .get(i as u64))
                    .add(LIGHT_PROBE_ID))
                    .cast::<i32>()
                        == id
                    {
                        {
                            let tmp = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                            tmp_4.create(|dst| {
                                ffi::vector_erase(
                                    dst,
                                    this.add(LIGHT_PROBE_COLLECTION_LIGHT_PROBES),
                                    tmp_3.create(|dst| {
                                        ffi::init_normal_iterator(
                                            dst,
                                            tmp_2.create(|dst| {
                                                view::set_pointer(
                                                    dst,
                                                    view::cursor(tmp.create(|dst| {
                                                        view::set_pointer(
                                                            dst,
                                                            view::elements::<164>(this.add(
                                                                LIGHT_PROBE_COLLECTION_LIGHT_PROBES,
                                                            ))
                                                            .first,
                                                        );
                                                    }))
                                                    .wrapping_offset(
                                                        ((i as i64) as isize).wrapping_mul(164),
                                                    ),
                                                );
                                            }),
                                        );
                                    }),
                                );
                            });
                        }
                        *this
                            .add(LIGHT_PROBE_COLLECTION_TET_MESH_NEEDS_UPDATE)
                            .cast::<bool>() = true;
                        return true;
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
        false
    }
}

// LightProbeCollection::Init
pub(crate) unsafe extern "C" fn light_probe_collection_init(this: Ptr) {
    unsafe {
        if !(ffi::texture_ref_valid(this.add(LIGHT_PROBE_COLLECTION_CUBE_MAP))) {
            {
                let tmp = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                ffi::texture_ref_assign(
                    this.add(LIGHT_PROBE_COLLECTION_CUBE_MAP),
                    tmp.create(|dst| {
                        ffi::textures_make_cubemap_texture(
                            dst,
                            ffi::textures_instance(),
                            128i32,
                            128i32,
                            34842i32,
                            6408i32,
                            MIPMAPS,
                        );
                    }),
                );
            }
        }
        ffi::textures_set_texture_name(
            ffi::textures_instance(),
            this.add(LIGHT_PROBE_COLLECTION_CUBE_MAP),
            c_text(c"Light Probe Collection Cubemap"),
        );
        {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *this
                .add(LIGHT_PROBE_COLLECTION_PROBE_MODEL_ID)
                .cast::<i32>() = ffi::models_load_model(
                ffi::models_instance(),
                tmp_2.create(|dst| {
                    ffi::init_basic_string(dst, crate::globals::asset_path(K_LIGHT_PROBE));
                }),
            );
        }
        if !(view::elements::<164>(this.add(LIGHT_PROBE_COLLECTION_LIGHT_PROBES)).is_empty()) {
            *this
                .add(LIGHT_PROBE_COLLECTION_TET_MESH_NEEDS_UPDATE)
                .cast::<bool>() = true;
        }
        ffi::texture_ref_clear(this.add(LIGHT_PROBE_COLLECTION_LIGHT_PROBE_TEXTURE_BUFFER));
        ffi::texture_ref_clear(this.add(LIGHT_PROBE_COLLECTION_GRID_TEXTURE_BUFFER));
    }
}

// LightProbeCollection::Dispose
pub(crate) unsafe extern "C" fn light_probe_collection_dispose(this: Ptr) {
    unsafe {
        ffi::texture_ref_clear(this.add(LIGHT_PROBE_COLLECTION_CUBE_MAP));
        ffi::texture_ref_clear(this.add(LIGHT_PROBE_COLLECTION_AMBIENT_3D_TEX));
        gpu::reset(this);
        ffi::vector_clear(this.add(LIGHT_PROBE_COLLECTION_LIGHT_PROBES));
    }
}

pub(crate) unsafe fn light_probe_collection_shader_num_light_probes(this: Ptr) -> i32 {
    unsafe { field(this).map_or(0, |(_, f)| f.probes.len() as i32) }
}
pub(crate) unsafe fn light_probe_collection_shader_num_tetrahedra(this: Ptr) -> i32 {
    unsafe { field(this).map_or(0, |(_, f)| f.len() as i32) }
}

// LightProbeCollection::GetProbeFromID
pub(crate) unsafe extern "C" fn light_probe_collection_get_probe_from_id(
    this: Ptr,
    id: i32,
) -> Ptr {
    unsafe {
        {
            let range1: Ptr = this.add(LIGHT_PROBE_COLLECTION_LIGHT_PROBES);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<164>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<164>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let light_probe: Ptr = view::cursor(begin1);
                    {
                        if *light_probe.add(LIGHT_PROBE_ID).cast::<i32>() == id {
                            return light_probe;
                        }
                    }
                }
                view::advance_cursor(begin1, 164);
            }
        }
        NULL
    }
}

pub(crate) unsafe fn light_probe_collection_update_texture_buffer(this: Ptr, _bw: Ptr) {
    unsafe { gpu::refresh(this) }
}
pub(crate) unsafe fn light_probe_collection_get_tetrahedron(
    this: Ptr,
    position: Ptr,
    color: Ptr,
    guess: i32,
) -> i32 {
    unsafe {
        let Some((_, probes)) = field(this) else {
            return -1;
        };
        let pos = position.cast::<mesh::V>().read();
        let mut result = [[0.; 3]; 6];
        let id = probes.sample(pos, &mut result, guess);
        if id >= 0 {
            color.cast::<mesh::Cube>().write(result)
        }
        id
    }
}

// LightProbeCollection::Draw
pub(crate) unsafe extern "C" fn light_probe_collection_draw(this: Ptr, _bw: Ptr) {
    unsafe {
        let _p837 = crate::graphics::frame_timers::gpu_zone(c"Draw light probe collection");
        let shaders: Ptr = ffi::shaders_instance();
        let graphics: Ptr = ffi::graphics_instance();
        if *this.add(LIGHT_PROBE_COLLECTION_SHOW_PROBES).cast::<bool>() {
            {
                let mut i: i32 = 0i32;
                while i < 2i32 {
                    'body_1: {
                        let gl_state_storage = std::pin::pin!(Storage::<20>::new(None));
                        let gl_state = gl_state_storage.create(|dst| {
                            ffi::init_gl_state(dst);
                        });
                        *gl_state.add(GL_STATE_BLEND).cast::<bool>() = false;
                        *gl_state.add(GL_STATE_CULL_FACE).cast::<bool>() = true;
                        *gl_state.add(GL_STATE_DEPTH_TEST).cast::<bool>() = true;
                        *gl_state.add(GL_STATE_DEPTH_WRITE).cast::<bool>() = true;
                        if (i == 0i32)
                            && !(*this
                                .add(LIGHT_PROBE_COLLECTION_SHOW_PROBES_THROUGH_WALLS)
                                .cast::<bool>())
                        {
                            break 'body_1;
                        }
                        if (i == 0i32)
                            && *this
                                .add(LIGHT_PROBE_COLLECTION_SHOW_PROBES_THROUGH_WALLS)
                                .cast::<bool>()
                        {
                            *gl_state.add(GL_STATE_DEPTH_TEST).cast::<bool>() = false;
                            *gl_state.add(GL_STATE_DEPTH_WRITE).cast::<bool>() = false;
                        }
                        ffi::graphics_set_gl_state(graphics, gl_state);
                        let mut shader_id: i32 = {
                            let tmp =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::shaders_return_program(
                                shaders,
                                tmp.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"lightprobe"));
                                }),
                            )
                        };
                        if (i == 0i32)
                            && *this
                                .add(LIGHT_PROBE_COLLECTION_SHOW_PROBES_THROUGH_WALLS)
                                .cast::<bool>()
                        {
                            {
                                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                shader_id = ffi::shaders_return_program(
                                    shaders,
                                    tmp_2.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"lightprobe #STIPPLE"));
                                    }),
                                );
                            }
                        }
                        ffi::shaders_set_program(shaders, shader_id);
                        // (Overgrowth Online stage 5.0: the block is std140, filled from a struct with
                        // its offsets and bound through the frame ring at UBO_LIGHT_PROBE_INFO)
                        let k_batch_size: i32 = 128i32;
                        let block: Ptr = ffi::og_malloc(14480u64, 0i32 as u8);
                        ffi::memset(block, 0i32, 14480u64);
                        let camera: Ptr = ffi::active_cameras_get();
                        let cam_storage = std::pin::pin!(Storage::<12>::new(None));
                        let cam = cam_storage.create(|dst| {
                            ffi::camera_get_pos(camera).store(dst);
                        });
                        *block.add(2176).cast::<f32>() =
                            *(cam.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>();
                        *block.add(2176).wrapping_add(4).cast::<f32>() =
                            *(cam.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>();
                        *block.add(2176).wrapping_add(8).cast::<f32>() =
                            *(cam.wrapping_offset((2i32 as isize).wrapping_mul(4))).cast::<f32>();
                        {
                            let tmp_3 = std::pin::pin!(Storage::<64>::new(None));
                            ffi::mat4_assign(
                                block.add(2048),
                                tmp_3.create(|dst| {
                                    ffi::camera_get_view_matrix(dst, camera);
                                }),
                            );
                        }
                        {
                            let tmp_4 = std::pin::pin!(Storage::<64>::new(None));
                            ffi::mat4_assign(
                                block.add(2112),
                                tmp_4.create(|dst| {
                                    ffi::camera_get_proj_matrix(dst, camera);
                                }),
                            );
                        }
                        let probe_model: Ptr = ffi::models_get_model(
                            ffi::models_instance(),
                            *this
                                .add(LIGHT_PROBE_COLLECTION_PROBE_MODEL_ID)
                                .cast::<i32>(),
                        );
                        if !(*probe_model.add(MODEL_VBO_LOADED).cast::<bool>()) {
                            ffi::model_create_vbo(probe_model);
                        }
                        // Overgrowth Online (GL 4.6 stage 2.4): the probe sphere (positions only),
                        // bound for all the batches
                        static ONCE_LAYOUT: OnceValue<96> =
                            OnceValue::new(Some(ffi::drop_vertex_layout));
                        let layout = ONCE_LAYOUT.get(|dst| {
                            ffi::init_vertex_layout(dst);
                        });
                        if ffi::vertex_layout_count(layout) == 0i32 {
                            ffi::vertex_layout_add(layout, c_text(c"vertex"), 0i32 as u32, 3i32);
                        }
                        let vbos_storage = std::pin::pin!(Storage::<8>::new(None));
                        let vbos = vbos_storage.create(|dst| {
                            {
                                zero_bytes(dst, 8);
                                *dst.add(0).cast::<Ptr>() = probe_model.add(MODEL_VBO_VERTICES);
                            };
                        });
                        ffi::graphics_begin_vertex_layout(
                            graphics,
                            layout,
                            shader_id,
                            vbos,
                            ffi::vbo_container_id(probe_model.add(MODEL_VBO_FACES)),
                        );
                        {
                            let mut i_2: i32 = 0i32;
                            let len: i32 = view::elements::<164>(
                                this.add(LIGHT_PROBE_COLLECTION_LIGHT_PROBES),
                            )
                            .len() as i32;
                            while i_2 < len {
                                {
                                    let num_to_render: i32 = {
                                        crate::math::scalar::minimum::<i32>(
                                            k_batch_size,
                                            (view::elements::<164>(
                                                this.add(LIGHT_PROBE_COLLECTION_LIGHT_PROBES),
                                            )
                                            .len()
                                                as i32)
                                                .wrapping_sub(i_2),
                                        )
                                    };
                                    {
                                        let mut j: i32 = 0i32;
                                        while j < num_to_render {
                                            {
                                                {
                                                    let tmp_6 =
                                                        std::pin::pin!(Storage::<16>::new(None));
                                                    view::Components::<4>::load(
                                                        tmp_6.create(|dst|{
                                                            ({
                                                                let v=view::Components::<3>::load(
                                                                    (view::elements::<164>(this.add(LIGHT_PROBE_COLLECTION_LIGHT_PROBES)).get(i_2.wrapping_add(j) as u64)).add(LIGHT_PROBE_POS)
                                                                ).0;
                                                                 view::Components::<4>([v[0],v[1],v[2],0.0f32])
                                                            }).store(dst);
                                                        })
                                                    ).store(array_element::<16>(block.add(0), j as isize));
                                                }
                                                if *((view::elements::<164>(
                                                    this.add(LIGHT_PROBE_COLLECTION_LIGHT_PROBES),
                                                )
                                                .get(i_2.wrapping_add(j) as u64))
                                                .add(LIGHT_PROBE_NEGATIVE))
                                                .cast::<bool>()
                                                {
                                                    {
                                                        let mut k: i32 = 0i32;
                                                        while k < 6i32 {
                                                            {
                                                                {
                                                                    let tmp_7 = std::pin::pin!(
                                                                        Storage::<12>::new(None)
                                                                    );
                                                                    ffi::vec4_assign(
                                                                        array_element::<16>(
                                                                            block.add(2192),
                                                                            j.wrapping_mul(6i32)
                                                                                .wrapping_add(k)
                                                                                as isize,
                                                                        ),
                                                                        tmp_7.create(|dst| {
                                                                            (view::Components::<3>(
                                                                                [
                                                                                    0.0f32, 0.0f32,
                                                                                    1.0f32,
                                                                                ],
                                                                            ))
                                                                            .store(dst);
                                                                        }),
                                                                    );
                                                                }
                                                            }
                                                            k = k.wrapping_add(1i32);
                                                        }
                                                    }
                                                } else {
                                                    {
                                                        let mut k_2: i32 = 0i32;
                                                        while k_2 < 6i32 {
                                                            {
                                                                ffi::vec4_assign(
                                                                    array_element::<16>(block.add(2192), j.wrapping_mul(6i32).wrapping_add(k_2) as isize),
                                                                     array_element::<12>(
                                                                        (view::elements::<164>(this.add(LIGHT_PROBE_COLLECTION_LIGHT_PROBES)).get(i_2.wrapping_add(j) as u64)).add(LIGHT_PROBE_AMBIENT_CUBE_COLOR),
                                                                         k_2 as isize
                                                                    )
                                                                );
                                                            }
                                                            k_2 = k_2.wrapping_add(1i32);
                                                        }
                                                    }
                                                }
                                            }
                                            j = j.wrapping_add(1i32);
                                        }
                                    }
                                    ffi::graphics_bind_uniform_data(
                                        graphics, 4i32, block, 14480u64,
                                    );
                                    ffi::graphics_draw_elements_instanced(
                                        graphics,
                                        4i32 as u32,
                                        view::elements::<4>(probe_model.add(MODEL_FACES)).len()
                                            as u32,
                                        5125i32 as u32,
                                        NULL,
                                        num_to_render as u32,
                                    );
                                }
                                i_2 = i_2.wrapping_add(k_batch_size);
                            }
                        }
                        ffi::graphics_end_vertex_layout(graphics);
                        ffi::og_free(block);
                        ffi::graphics_reset_vertex_attrib_arrays(graphics);
                    }
                    i = i.wrapping_add(1i32);
                }
            }
        }
        if *this
            .add(LIGHT_PROBE_COLLECTION_TET_MESH_NEEDS_UPDATE)
            .cast::<bool>()
        {
            gpu::refresh(this);
        }
    }
}

pub(crate) unsafe extern "C" fn release(p: Ptr) {
    use super::textureref::destroy_texture_ref_texture_ref as release_texture;
    use crate::view::{records::WIDE, vector::Ops};
    unsafe {
        gpu::reset(p);
        WIDE.deque_release(p.add(LIGHT_PROBE_COLLECTION_TO_PROCESS));
        release_texture(p.add(LIGHT_PROBE_COLLECTION_GRID_TEXTURE_BUFFER));
        release_texture(p.add(LIGHT_PROBE_COLLECTION_LIGHT_PROBE_TEXTURE_BUFFER));
        Ops::plain(164).free(p.add(LIGHT_PROBE_COLLECTION_LIGHT_PROBES));
        release_texture(p.add(LIGHT_PROBE_COLLECTION_AMBIENT_3D_TEX));
        release_texture(p.add(LIGHT_PROBE_COLLECTION_CUBE_MAP));
    }
}
