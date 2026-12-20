//! Graphics/textureatlas from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: textureatlas.cpp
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
#[path = "bindings/textureatlas.rs"]
mod ffi;
use crate::{Ptr, Storage, c_text, copy_bytes, view};

const TEXTURE_ATLAS_DIM: usize = 88;
const ATLAS_NODE_DIM: usize = 56;
const TEXTURE_ATLAS_ATLAS_TEXTURE: usize = 84;
const GRAPHICS_CONFIG: usize = 100;
const TEXTURE_ATLAS_REF_SOURCE: usize = 32;
const TEXTURE_ATLAS_REF_POS: usize = 0;
const ATLAS_NODE_REF_NODE: usize = 8;
const ATLAS_NODE_POS: usize = 48;
const TEXTURE_ATLAS_DIRTY_NODES: usize = 0;
const TEXTURE_ATLAS_REF_DIM: usize = 8;
const TEXTURE_ATLAS_REF_UV_START: usize = 16;
const TEXTURE_ATLAS_REF_UV_SIZE: usize = 24;
const PAIR_FIRST: usize = 0;
const PAIR_SECOND: usize = 32;
const INFO: u32 = 4u32;
const S_RGB: u32 = 1u32;
const ERROR: u32 = 16u32;

// TextureAtlas::TextureAtlas
pub(crate) unsafe fn initialize_texture_atlas_texture_atlas(
    this: Ptr,
    atlas_node_tree: Ptr,
    color_space: u32,
) {
    unsafe {
        crate::view::records::containers::ATLAS_KEY.deque_init(this.add(TEXTURE_ATLAS_DIRTY_NODES));
        crate::graphics::textureref::initialize_texture_ref_texture_ref(
            this.add(TEXTURE_ATLAS_ATLAS_TEXTURE),
        );
        ffi::ivec2_assign(
            this.add(TEXTURE_ATLAS_DIM),
            ffi::atlas_node_tree_get_node_root(atlas_node_tree).add(ATLAS_NODE_DIM),
        );
        {
            crate::logging::Line::new(INFO, b"__", b"textureatlas.cpp", 40)
                .bytes(b"Creating a decal texture atlas with dimensions ")
                .ivec2((this.add(TEXTURE_ATLAS_DIM)).cast::<[i32; 2]>().read())
                .newline();
        }
        let mut format: u32 = 33779i32 as u32;
        if (color_space as i32) == (S_RGB as i32) {
            format = 35919i32 as u32;
        }
        let textures: Ptr = ffi::textures_instance();
        {
            let tmp_2 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
            ffi::texture_ref_assign(
                this.add(TEXTURE_ATLAS_ATLAS_TEXTURE),
                tmp_2.create(|dst| {
                    ffi::textures_make_texture(
                        dst,
                        textures,
                        *(ffi::ivec2_at(this.add(TEXTURE_ATLAS_DIM), 0i32)).cast::<i32>(),
                        *(ffi::ivec2_at(this.add(TEXTURE_ATLAS_DIM), 1i32)).cast::<i32>(),
                        format as i32,
                        format as i32,
                        true,
                    );
                }),
            );
        }
        ffi::textures_set_texture_name(
            textures,
            this.add(TEXTURE_ATLAS_ATLAS_TEXTURE),
            c_text(c"Atlas Texture"),
        );
    }
}

// TextureAtlas::SetTextureToNode
pub(crate) unsafe extern "C" fn texture_atlas_set_texture_to_node(
    output: Ptr,
    this: Ptr,
    rel_path: Ptr,
    mut ref_value: crate::view::AtlasNodeRef,
) -> Ptr {
    let ref_value = (&raw mut ref_value).cast::<u8>();
    unsafe {
        let tex_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
        let tex = tex_storage.create(|dst| {
            ffi::asset_manager_load_sync(
                dst,
                ffi::engine_get_asset_manager(ffi::engine_instance()),
                rel_path,
            );
        });
        let reduction_factor: i32 = ffi::graphics_config_texture_reduction_factor(
            ffi::graphics_instance().add(GRAPHICS_CONFIG),
        );
        let texdim_storage = std::pin::pin!(Storage::<8>::new(None));
        let texdim = {
            let tmp = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
            let tmp_2 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            texdim_storage.create(|dst| {
                ffi::div(
                    dst,
                    tmp_3.create(|dst| {
                        ffi::init_ivec2(
                            dst,
                            ffi::textures_get_width(
                                ffi::textures_instance(),
                                tmp.create(|dst| {
                                    ffi::texture_asset_get_texture_ref(
                                        dst,
                                        ffi::asset_ref_get(tex),
                                    );
                                }),
                            ),
                            ffi::textures_get_height(
                                ffi::textures_instance(),
                                tmp_2.create(|dst| {
                                    ffi::texture_asset_get_texture_ref(
                                        dst,
                                        ffi::asset_ref_get(tex),
                                    );
                                }),
                            ),
                        );
                    }),
                    reduction_factor,
                );
            })
        };
        let ret_storage_2 = std::pin::pin!(Storage::<40>::new(None));
        let ret = ret_storage_2.create(|dst| {
            ffi::init_texture_atlas_ref(dst);
        });
        *ret.add(TEXTURE_ATLAS_REF_SOURCE).cast::<Ptr>() = this;
        ffi::ivec2_assign(
            ret.add(TEXTURE_ATLAS_REF_POS),
            (*ref_value.add(ATLAS_NODE_REF_NODE).cast::<Ptr>()).add(ATLAS_NODE_POS),
        );
        // I supect that in fact the node dimensions are used when rendering, so the size has to be the same for
        // textures to render correctly
        let node = ref_value.add(ATLAS_NODE_REF_NODE).cast::<Ptr>().read();
        if texdim.cast::<[i32; 2]>().read() == node.add(ATLAS_NODE_DIM).cast::<[i32; 2]>().read()
            || ((*ffi::ivec2_at(texdim, 0i32).cast::<i32>()
                <= *(ffi::ivec2_at(
                    (*ref_value.add(ATLAS_NODE_REF_NODE).cast::<Ptr>()).add(ATLAS_NODE_DIM),
                    0i32,
                ))
                .cast::<i32>())
                && (*ffi::ivec2_at(texdim, 1i32).cast::<i32>()
                    <= *(ffi::ivec2_at(
                        (*ref_value.add(ATLAS_NODE_REF_NODE).cast::<Ptr>()).add(ATLAS_NODE_DIM),
                        1i32,
                    ))
                    .cast::<i32>()))
        {
            {
                let tmp_4 = std::pin::pin!(Storage::<40>::new(Some(ffi::drop_pair)));
                ffi::queue_push(
                    this.add(TEXTURE_ATLAS_DIRTY_NODES),
                    tmp_4.create(|dst| {
                        ffi::init_pair(dst, rel_path, ref_value.add(ATLAS_NODE_REF_NODE));
                    }),
                );
            }
            ffi::ivec2_assign(ret.add(TEXTURE_ATLAS_REF_DIM), texdim);
        } else {
            {
                crate::logging::Line::new(ERROR, b"__", b"textureatlas.cpp", 74)
                    .bytes(b"Texture is bigger than node, this prevents us from rendering the texture to the node because the node size is used as the texture size when rendering. Either make the texture bigger, or make the texture atlas have smaller minimum size.")
                    .newline();
            }
            {
                crate::logging::Line::new(ERROR, b"__", b"textureatlas.cpp", 75)
                    .bytes(b"What will be rendered is unset memory as this node will be allocated but not written to.")
                    .newline();
            }
            {
                crate::logging::Line::new(ERROR, b"__", b"textureatlas.cpp", 76)
                    .bytes(b"Texture: ")
                    .text(rel_path)
                    .newline();
            }
            {
                crate::logging::Line::new(ERROR, b"__", b"textureatlas.cpp", 77)
                    .bytes(b"texdim: ")
                    .ivec2((texdim).cast::<[i32; 2]>().read())
                    .bytes(b" ref.node->dim: ")
                    .ivec2(
                        ((*ref_value.add(ATLAS_NODE_REF_NODE).cast::<Ptr>()).add(ATLAS_NODE_DIM))
                            .cast::<[i32; 2]>()
                            .read(),
                    )
                    .newline();
            }
            ffi::ivec2_assign(
                ret.add(TEXTURE_ATLAS_REF_DIM),
                (*ref_value.add(ATLAS_NODE_REF_NODE).cast::<Ptr>()).add(ATLAS_NODE_DIM),
            );
        }
        let texel_size_storage = std::pin::pin!(Storage::<8>::new(None));
        let texel_size = texel_size_storage.create(|dst| {
            (view::Components::<2>([
                (1.0f32
                    / (*(ffi::ivec2_at(this.add(TEXTURE_ATLAS_DIM), 0i32)).cast::<i32>() as f32)),
                (1.0f32
                    / (*(ffi::ivec2_at(this.add(TEXTURE_ATLAS_DIM), 1i32)).cast::<i32>() as f32)),
            ]))
            .store(dst);
        });
        {
            let tmp_9 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_10 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_11 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_12 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_13 = std::pin::pin!(Storage::<8>::new(None));
            view::Components::<2>::load(tmp_13.create(|dst| {
                ffi::vec2_add(
                    dst,
                    tmp_11.create(|dst| {
                        ffi::vec2_div(
                            dst,
                            tmp_9.create(|dst| {
                                ffi::init_vec2(dst, ret.add(TEXTURE_ATLAS_REF_POS));
                            }),
                            tmp_10.create(|dst| {
                                ffi::init_vec2(dst, this.add(TEXTURE_ATLAS_DIM));
                            }),
                        );
                    }),
                    tmp_12.create(|dst| {
                        (view::Components::<2>([
                            (*(texel_size.wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                .cast::<f32>()
                                * 0.5f32),
                            (*(texel_size.wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                .cast::<f32>()
                                * 0.5f32),
                        ]))
                        .store(dst);
                    }),
                );
            }))
            .store(ret.add(TEXTURE_ATLAS_REF_UV_START));
        }
        {
            let tmp_14 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_15 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_16 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_17 = std::pin::pin!(Storage::<8>::new(None));
            view::Components::<2>::load(tmp_17.create(|dst| {
                ffi::vec2_sub(
                    dst,
                    tmp_16.create(|dst| {
                        ffi::vec2_div(
                            dst,
                            tmp_14.create(|dst| {
                                ffi::init_vec2(dst, ret.add(TEXTURE_ATLAS_REF_DIM));
                            }),
                            tmp_15.create(|dst| {
                                ffi::init_vec2(dst, this.add(TEXTURE_ATLAS_DIM));
                            }),
                        );
                    }),
                    texel_size,
                );
            }))
            .store(ret.add(TEXTURE_ATLAS_REF_UV_SIZE));
        }
        copy_bytes(ret, output, 40);
        output
    }
}

// TextureAtlas::DrawToAtlasNode
pub(crate) unsafe extern "C" fn texture_atlas_draw_to_atlas_node(
    this: Ptr,
    rel_path: Ptr,
    node: Ptr,
) {
    unsafe {
        let tex_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
        let tex = tex_storage.create(|dst| {
            ffi::asset_manager_load_sync(
                dst,
                ffi::engine_get_asset_manager(ffi::engine_instance()),
                rel_path,
            );
        });
        if !view::characters(rel_path).is_empty() {
            {
                let tmp = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                ffi::textures_sub_image(
                    ffi::textures_instance(),
                    this.add(TEXTURE_ATLAS_ATLAS_TEXTURE),
                    tmp.create(|dst| {
                        ffi::texture_asset_get_texture_ref(dst, ffi::asset_ref_get(tex));
                    }),
                    *(ffi::ivec2_at_2(node.add(ATLAS_NODE_POS), 0i32)).cast::<i32>(),
                    *(ffi::ivec2_at_2(node.add(ATLAS_NODE_POS), 1i32)).cast::<i32>(),
                );
            }
        }
    }
}

// TextureAtlas::Draw
pub(crate) unsafe extern "C" fn texture_atlas_draw(this: Ptr) {
    unsafe {
        // Let's load one texture per frame to even out the load a little between frames.
        if (ffi::queue_empty(this.add(TEXTURE_ATLAS_DIRTY_NODES)) as i32) == (false as i32) {
            ffi::texture_atlas_draw_to_atlas_node(
                this,
                (ffi::queue_front(this.add(TEXTURE_ATLAS_DIRTY_NODES))).add(PAIR_FIRST),
                *((ffi::queue_front(this.add(TEXTURE_ATLAS_DIRTY_NODES))).add(PAIR_SECOND))
                    .cast::<Ptr>(),
            );
            ffi::queue_pop(this.add(TEXTURE_ATLAS_DIRTY_NODES));
        }
    }
}

unsafe extern "C" fn release(this: Ptr) {
    unsafe {
        crate::graphics::textureref::destroy_texture_ref_texture_ref(
            this.add(TEXTURE_ATLAS_ATLAS_TEXTURE),
        );
        crate::view::records::containers::ATLAS_KEY
            .deque_release(this.add(TEXTURE_ATLAS_DIRTY_NODES));
    }
}

pub(crate) unsafe fn delete_texture_atlas(this: Ptr) {
    if !this.is_null() {
        unsafe {
            release(this);
            crate::view::allocations::delete_scalar::<96>(this);
        }
    }
}
