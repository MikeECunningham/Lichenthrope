//! Graphics/decaltextures from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: decaltextures.cpp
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
#[path = "bindings/decaltextures.rs"]
mod ffi;

// The renderer and scene loader must see the same atlas. Publication
// only protects its identity. The engine joins scene jobs before disposal.
use std::sync::atomic::{AtomicPtr, Ordering::{Acquire, AcqRel}};
static DECALS: AtomicPtr<u8> = AtomicPtr::new(NULL);

use crate::{NULL, Ptr, Storage, c_text, copy_bytes};

const DECAL_TEXTURES_INITIALIZED: usize = 32;
const DECAL_TEXTURE_COLORNODE_REF: usize = 0;
const DECAL_TEXTURES_COLORNODETREE: usize = 0;
const DECAL_TEXTURE_NORMALNODE_REF: usize = 16;
const DECAL_TEXTURES_NORMALNODETREE: usize = 8;
const DECAL_TEXTURES_COLORATLAS: usize = 16;
const DECAL_TEXTURES_NORMALATLAS: usize = 24;
const GRAPHICS_CONFIG: usize = 100;
const TEXTURE_ATLAS_ATLAS_TEXTURE: usize = 84;
const DECAL_TEXTURE_COLOR_TEXTURE_REF: usize = 32;
const DECAL_TEXTURE_NORMAL_TEXTURE_REF: usize = 72;
const S_RGB: u32 = 1u32;
const LINEAR: u32 = 0u32;
const WARNING: u32 = 8u32;
const ERROR: u32 = 16u32;

// Preserve the original double rounding before integer mip selection.
pub(crate) fn log2(n: f64) -> f64 {
    ffi::log(n) / crate::math::scalar::log(2i32)
}

// DecalTexture::~DecalTexture
pub(crate) unsafe extern "C" fn destroy_decal_texture_decal_texture(this: Ptr) {
    unsafe {
        let dt: Ptr = ffi::decal_textures_instance();
        if *dt.add(DECAL_TEXTURES_INITIALIZED).cast::<bool>() {
            if ffi::atlas_node_ref_valid(&*this.add(DECAL_TEXTURE_COLORNODE_REF).cast()) {
                ffi::atlas_node_tree_free_node(
                    &mut *(*dt.add(DECAL_TEXTURES_COLORNODETREE).cast::<Ptr>()).cast(),
                    &*this.add(DECAL_TEXTURE_COLORNODE_REF).cast(),
                );
            }
            if ffi::atlas_node_ref_valid(&*this.add(DECAL_TEXTURE_NORMALNODE_REF).cast()) {
                ffi::atlas_node_tree_free_node(
                    &mut *(*dt.add(DECAL_TEXTURES_NORMALNODETREE).cast::<Ptr>()).cast(),
                    &*this.add(DECAL_TEXTURE_NORMALNODE_REF).cast(),
                );
            }
        }
    }
}

// DecalTextures::DecalTextures
pub(crate) unsafe fn initialize_decal_textures_decal_textures(this: Ptr) {
    unsafe {
        *this.add(DECAL_TEXTURES_COLORNODETREE).cast::<Ptr>() = NULL;
        *this.add(DECAL_TEXTURES_NORMALNODETREE).cast::<Ptr>() = NULL;
        *this.add(DECAL_TEXTURES_COLORATLAS).cast::<Ptr>() = NULL;
        *this.add(DECAL_TEXTURES_NORMALATLAS).cast::<Ptr>() = NULL;
        *this.add(DECAL_TEXTURES_INITIALIZED).cast::<bool>() = false;
    }
}

// DecalTextures::~DecalTextures
pub(crate) unsafe extern "C" fn destroy_decal_textures_decal_textures(this: Ptr) {
    unsafe {
        ffi::delete_atlas_node_tree(*this.add(DECAL_TEXTURES_COLORNODETREE).cast::<Ptr>());
        *this.add(DECAL_TEXTURES_COLORNODETREE).cast::<Ptr>() = NULL;
        ffi::delete_atlas_node_tree(*this.add(DECAL_TEXTURES_NORMALNODETREE).cast::<Ptr>());
        *this.add(DECAL_TEXTURES_NORMALNODETREE).cast::<Ptr>() = NULL;
        ffi::delete_texture_atlas(*this.add(DECAL_TEXTURES_COLORATLAS).cast::<Ptr>());
        *this.add(DECAL_TEXTURES_COLORATLAS).cast::<Ptr>() = NULL;
        ffi::delete_texture_atlas(*this.add(DECAL_TEXTURES_NORMALATLAS).cast::<Ptr>());
        *this.add(DECAL_TEXTURES_NORMALATLAS).cast::<Ptr>() = NULL;
        *this.add(DECAL_TEXTURES_INITIALIZED).cast::<bool>() = false;
    }
}

static DECAL_NORMALS: crate::switch::Switch = crate::switch::Switch::new(false);

// DecalTextures::Init
pub(crate) unsafe extern "C" fn decal_textures_init(this: Ptr) {
    unsafe {
        DECAL_NORMALS.set(crate::internal::config::lookup::boolean("decal_normals"));
        let mut s: i32 = ffi::get_gl_max_texture_size();
        {
            s = crate::math::scalar::power(
                2.0f64,
                crate::math::scalar::minimum::<i32>(ffi::log2(s as f64) as i32, 13i32),
            ) as i32;
        }
        s = s.wrapping_div(ffi::graphics_config_texture_reduction_factor(
            ffi::graphics_instance().add(GRAPHICS_CONFIG),
        ));
        let dim_storage = std::pin::pin!(Storage::<8>::new(None));
        let dim = dim_storage.create(|dst| {
            ffi::init_ivec2(dst, s, s);
        });
        {
            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
            *this.add(DECAL_TEXTURES_COLORNODETREE).cast::<Ptr>() = ffi::new_atlas_node_tree(
                tmp_4.create(|dst| {
                    copy_bytes(dim, dst, 8);
                }),
                32i32 as u32,
            );
        }
        {
            let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
            *this.add(DECAL_TEXTURES_NORMALNODETREE).cast::<Ptr>() = ffi::new_atlas_node_tree(
                tmp_5.create(|dst| {
                    copy_bytes(dim, dst, 8);
                }),
                32i32 as u32,
            );
        }
        *this.add(DECAL_TEXTURES_COLORATLAS).cast::<Ptr>() =
            ffi::new_texture_atlas(*this.add(DECAL_TEXTURES_COLORNODETREE).cast::<Ptr>(), S_RGB);
        ffi::textures_set_texture_name(
            ffi::textures_instance(),
            (*this.add(DECAL_TEXTURES_COLORATLAS).cast::<Ptr>()).add(TEXTURE_ATLAS_ATLAS_TEXTURE),
            c_text(c"Decal Color Atlas"),
        );
        *this.add(DECAL_TEXTURES_NORMALATLAS).cast::<Ptr>() = ffi::new_texture_atlas(
            *this.add(DECAL_TEXTURES_NORMALNODETREE).cast::<Ptr>(),
            LINEAR,
        );
        ffi::textures_set_texture_name(
            ffi::textures_instance(),
            (*this.add(DECAL_TEXTURES_NORMALATLAS).cast::<Ptr>()).add(TEXTURE_ATLAS_ATLAS_TEXTURE),
            c_text(c"Decal Normal Atlas"),
        );
        *this.add(DECAL_TEXTURES_INITIALIZED).cast::<bool>() = true;
    }
}

// DecalTextures::Draw
pub(crate) unsafe extern "C" fn decal_textures_draw(this: Ptr) {
    unsafe {
        ffi::texture_atlas_draw(*this.add(DECAL_TEXTURES_COLORATLAS).cast::<Ptr>());
        if DECAL_NORMALS.get() {
            ffi::texture_atlas_draw(*this.add(DECAL_TEXTURES_NORMALATLAS).cast::<Ptr>());
        }
    }
}

// DecalTextures::Instance
pub(crate) unsafe extern "C" fn decal_textures_instance() -> Ptr {
    let current = DECALS.load(Acquire);
    if !current.is_null() {
        return current;
    }
    let created = unsafe { ffi::new_decal_textures() };
    match DECALS.compare_exchange(NULL, created, AcqRel, Acquire) {
        Ok(_) => created,
        Err(existing) => {
            unsafe { ffi::delete_decal_textures(created) };
            existing
        }
    }
}

// DecalTextures::Dispose
pub(crate) unsafe extern "C" fn decal_textures_dispose() {
    unsafe {
        let previous = DECALS.swap(NULL, AcqRel);
        if !previous.is_null() {
            ffi::delete_decal_textures(previous);
        }
    }
}

// DecalTextures::Clear
pub(crate) unsafe extern "C" fn decal_textures_clear(this: Ptr) {
    unsafe {
        ffi::atlas_node_tree_clear(&mut *(*this.add(DECAL_TEXTURES_COLORNODETREE).cast::<Ptr>()).cast());
        ffi::atlas_node_tree_clear(&mut *(*this.add(DECAL_TEXTURES_NORMALNODETREE).cast::<Ptr>()).cast());
    }
}

// DecalTextures::allocateTexture
pub(crate) unsafe extern "C" fn decal_textures_allocate_texture(
    output: Ptr,
    this: Ptr,
    color: Ptr,
    norm: Ptr,
) -> Ptr {
    unsafe {
        // This will, thankfully, not go straight into VRAM.
        let rc_dt_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_reference_counter)));
        let rc_dt = rc_dt_storage.create(|dst| {
            ffi::init_reference_counter(dst);
        });
        let color_tex_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
        let color_tex = color_tex_storage.create(|dst| {
            ffi::asset_manager_load_sync(
                dst,
                ffi::engine_get_asset_manager(ffi::engine_instance()),
                color,
            );
        });
        let normal_tex_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
        let normal_tex = normal_tex_storage.create(|dst| {
            ffi::asset_manager_load_sync(
                dst,
                ffi::engine_get_asset_manager(ffi::engine_instance()),
                norm,
            );
        });
        // we put these in a compressed atlas so they must be compressed
        if !(ffi::textures_is_compressed(ffi::textures_instance(), color_tex)) {
            {
                crate::logging::Line::new(WARNING, b"__", b"decaltextures.cpp", 134)
                    .bytes(b"Reloading a texture as compressed, this is unexpected")
                    .newline();
            }
            if !(ffi::textures_reload_as_compressed(ffi::textures_instance(), color_tex)) {
                {
                    crate::logging::Line::new(ERROR, b"__", b"decaltextures.cpp", 136)
                        .bytes(b"Failed to re-save color texture ")
                        .text(color)
                        .bytes(b" as compressed")
                        .newline();
                }
            }
        }
        if !(ffi::textures_is_compressed(ffi::textures_instance(), normal_tex)) {
            {
                crate::logging::Line::new(WARNING, b"__", b"decaltextures.cpp", 140)
                    .bytes(b"Reloading a texture as compressed, this is unexpected")
                    .newline();
            }
            if !(ffi::textures_reload_as_compressed(ffi::textures_instance(), normal_tex)) {
                {
                    crate::logging::Line::new(ERROR, b"__", b"decaltextures.cpp", 142)
                        .bytes(b"Failed to re-save normal texture ")
                        .text(norm)
                        .bytes(b" as compressed")
                        .newline();
                }
            }
        }
        let reduction_factor: i32 = ffi::graphics_config_texture_reduction_factor(
            ffi::graphics_instance().add(GRAPHICS_CONFIG),
        );
        let color_tex_dim_storage = std::pin::pin!(Storage::<8>::new(None));
        let color_tex_dim = {
            let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
            color_tex_dim_storage.create(|dst| {
                ffi::div(
                    dst,
                    tmp_5.create(|dst| {
                        ffi::init_ivec2(
                            dst,
                            ffi::textures_get_width(ffi::textures_instance(), color_tex),
                            ffi::textures_get_width(ffi::textures_instance(), color_tex),
                        );
                    }),
                    reduction_factor,
                );
            })
        };
        let normal_tex_dim_storage = std::pin::pin!(Storage::<8>::new(None));
        let normal_tex_dim = {
            let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
            normal_tex_dim_storage.create(|dst| {
                ffi::div(
                    dst,
                    tmp_6.create(|dst| {
                        ffi::init_ivec2(
                            dst,
                            ffi::textures_get_height(ffi::textures_instance(), normal_tex),
                            ffi::textures_get_height(ffi::textures_instance(), normal_tex),
                        );
                    }),
                    reduction_factor,
                );
            })
        };
        {
            {
                let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_8 = std::pin::pin!(Storage::<16>::new(None));
                ffi::atlas_node_ref_assign(
                    ffi::reference_counter_get(rc_dt).add(DECAL_TEXTURE_COLORNODE_REF),
                    tmp_8.create(|dst| {
                        ffi::atlas_node_tree_retrieve_node(
                            dst,
                            *this.add(DECAL_TEXTURES_COLORNODETREE).cast::<Ptr>(),
                            tmp_7.create(|dst| {
                                copy_bytes(color_tex_dim, dst, 8);
                            }),
                        );
                    }),
                );
            }
            if ffi::atlas_node_ref_valid(
                &*ffi::reference_counter_get(rc_dt).add(DECAL_TEXTURE_COLORNODE_REF).cast(),
            ) {
                {
                    let tmp_9 = std::pin::pin!(Storage::<16>::new(None));
                    let tmp_10 = std::pin::pin!(Storage::<40>::new(None));
                    ffi::texture_atlas_ref_assign(
                        ffi::reference_counter_get(rc_dt).add(DECAL_TEXTURE_COLOR_TEXTURE_REF),
                        tmp_10.create(|dst| {
                            ffi::texture_atlas_set_texture_to_node(
                                dst,
                                *this.add(DECAL_TEXTURES_COLORATLAS).cast::<Ptr>(),
                                color,
                                tmp_9.create(|dst| {
                                    copy_bytes(
                                        ffi::reference_counter_get(rc_dt)
                                            .add(DECAL_TEXTURE_COLORNODE_REF),
                                        dst,
                                        16,
                                    );
                                }),
                            );
                        }),
                    );
                }
            } else {
                {
                    crate::logging::Line::new(ERROR, b"__", b"decaltextures.cpp", 156)
                        .bytes(b"Unable to allocate atlas space for decal color.")
                        .newline();
                }
            }
        }
        {
            {
                let tmp_12 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_13 = std::pin::pin!(Storage::<16>::new(None));
                ffi::atlas_node_ref_assign(
                    ffi::reference_counter_get(rc_dt).add(DECAL_TEXTURE_NORMALNODE_REF),
                    tmp_13.create(|dst| {
                        ffi::atlas_node_tree_retrieve_node(
                            dst,
                            *this.add(DECAL_TEXTURES_NORMALNODETREE).cast::<Ptr>(),
                            tmp_12.create(|dst| {
                                copy_bytes(normal_tex_dim, dst, 8);
                            }),
                        );
                    }),
                );
            }
            if ffi::atlas_node_ref_valid(
                &*ffi::reference_counter_get(rc_dt).add(DECAL_TEXTURE_NORMALNODE_REF).cast(),
            ) {
                {
                    let tmp_14 = std::pin::pin!(Storage::<16>::new(None));
                    let tmp_15 = std::pin::pin!(Storage::<40>::new(None));
                    ffi::texture_atlas_ref_assign(
                        ffi::reference_counter_get(rc_dt).add(DECAL_TEXTURE_NORMAL_TEXTURE_REF),
                        tmp_15.create(|dst| {
                            ffi::texture_atlas_set_texture_to_node(
                                dst,
                                *this.add(DECAL_TEXTURES_NORMALATLAS).cast::<Ptr>(),
                                norm,
                                tmp_14.create(|dst| {
                                    copy_bytes(
                                        ffi::reference_counter_get(rc_dt)
                                            .add(DECAL_TEXTURE_NORMALNODE_REF),
                                        dst,
                                        16,
                                    );
                                }),
                            );
                        }),
                    );
                }
            } else {
                {
                    crate::logging::Line::new(ERROR, b"__", b"decaltextures.cpp", 166)
                        .bytes(b"Unable to allocate atlas space for decal normals.")
                        .newline();
                }
            }
        }
        ffi::init_reference_counter_2(output, rc_dt);
        output
    }
}

pub(crate) mod storage;
