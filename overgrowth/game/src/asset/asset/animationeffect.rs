//! Asset/Asset/animationeffect from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: animationeffect.cpp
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
#[path = "bindings/animationeffect.rs"]
mod ffi;
use crate::{Ptr, Storage, c_text, view};

const ANIMATION_EFFECT_SUB_ERROR: usize = 116;
const ANIMATION_EFFECT_VIDEO_PATH: usize = 56;
const ANIMATION_EFFECT_FRAME_RATE: usize = 112;
const ANIMATION_EFFECT_FRAMES: usize = 88;
const ANIMATION_EFFECT_READER_USE_THEORA: usize = 24;
const ANIMATION_EFFECT_READER_TIME: usize = 0;
const ANIMATION_EFFECT_READER_AE_REF: usize = 8;
const ANIMATION_EFFECT_READER_CLIP_TEX: usize = 28;
const K_DATA_PATHS: u32 = 1u32;
const K_MOD_PATHS: u32 = 4u32;
const TIXML_SUCCESS: u32 = 0u32;
const PX_SRGB: u32 = 1u32;

// AnimationEffect::Load
pub(crate) unsafe extern "C" fn animation_effect_load(
    this: Ptr,
    path: Ptr,
    _load_flags: u32,
) -> i32 {
    unsafe {
        *this.add(ANIMATION_EFFECT_SUB_ERROR).cast::<i32>() = 0i32;
        ffi::animation_effect_clear(this);
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::basic_string_assign(
                this.add(ANIMATION_EFFECT_VIDEO_PATH),
                tmp_2.create(|dst| {
                    ffi::std_add(
                        dst,
                        tmp.create(|dst| {
                            ffi::basic_string_substr(
                                dst,
                                path,
                                0i32 as u64,
                                view::characters(path).len().wrapping_sub(4i32 as u64),
                            );
                        }),
                        c_text(c".ogv"),
                    );
                }),
            );
        }
        // I guess this is some kind of fallback onto pure .ogv file if it exists, rather than xml loaded?
        if !(ffi::file_exists(
            view::characters(this.add(ANIMATION_EFFECT_VIDEO_PATH)).first,
            (K_DATA_PATHS as i32) | (K_MOD_PATHS as i32),
        )) {
            ffi::basic_string_clear(this.add(ANIMATION_EFFECT_VIDEO_PATH));
            let doc_storage = std::pin::pin!(Storage::<160>::new(Some(ffi::drop_ti_xml_document)));
            let doc = doc_storage.create(|dst| {
                ffi::init_ti_xml_document(dst);
            });
            if {
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::load_xml_retryable(
                    doc,
                    path,
                    tmp_3.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"Animation Effect"));
                    }),
                )
            } {
                let h_doc_storage = std::pin::pin!(Storage::<8>::new(None));
                let h_doc = h_doc_storage.create(|dst| {
                    ffi::init_ti_xml_handle(dst, doc);
                });
                let h_root_storage = std::pin::pin!(Storage::<8>::new(None));
                let h_root = h_root_storage.create(|dst| {
                    ffi::ti_xml_handle_first_child_element(dst, h_doc);
                });
                let root: Ptr = ffi::ti_xml_handle_to_element(h_root);
                let mut num_frames: i32 = 0i32;
                if ffi::ti_xml_element_query_int_attribute(
                    root,
                    c_text(c"frames"),
                    (&raw mut num_frames).cast::<u8>(),
                ) != (TIXML_SUCCESS as i32)
                {
                    num_frames = 0i32;
                }
                if ffi::ti_xml_element_query_int_attribute(
                    root,
                    c_text(c"framerate"),
                    this.add(ANIMATION_EFFECT_FRAME_RATE),
                ) != (TIXML_SUCCESS as i32)
                {
                    *this.add(ANIMATION_EFFECT_FRAME_RATE).cast::<i32>() = 30i32;
                }
                let num_digits: i32 =
                    ((ffi::logf(num_frames as f32) / ffi::logf(10_f32)) as i32).wrapping_add(1i32);
                let format_buf_size: i32 = 256i32;
                let format_storage = std::pin::pin!(Storage::<256>::new(None));
                let format = format_storage.zeroed();
                let new_path_storage =
                    std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let new_path = new_path_storage.create(|dst| {
                    ffi::basic_string_substr(
                        dst,
                        path,
                        0i32 as u64,
                        view::characters(path).len().wrapping_sub(4i32 as u64),
                    );
                });
                ffi::format_string(
                    format,
                    format_buf_size,
                    c_text(c"%s%%0%dd.tga"),
                    view::characters(new_path).first,
                    num_digits,
                );
                let tex_path_buf_size: i32 = 256i32;
                let tex_path_storage = std::pin::pin!(Storage::<256>::new(None));
                let tex_path = tex_path_storage.zeroed();
                ffi::vector_resize(this.add(ANIMATION_EFFECT_FRAMES), num_frames as u64);
                {
                    let mut i: i32 = 0i32;
                    while i < num_frames {
                        {
                            ffi::format_string_2(tex_path, tex_path_buf_size, format, i);
                            {
                                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_5 =
                                    std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
                                ffi::asset_ref_assign(
                                    view::elements::<16>(this.add(ANIMATION_EFFECT_FRAMES))
                                        .get(i as u64),
                                    tmp_5.create(|dst| {
                                        ffi::asset_manager_load_sync(
                                            dst,
                                            ffi::engine_get_asset_manager(ffi::engine_instance()),
                                            tmp_4.create(|dst| {
                                                ffi::init_basic_string(dst, tex_path);
                                            }),
                                            PX_SRGB,
                                            0i32 as u32,
                                        );
                                    }),
                                );
                            }
                        }
                        i = i.wrapping_add(1i32);
                    }
                }
            } else {
                return 2i32;
            }
        }
        0i32
    }
}

// AnimationEffect::GetLoadErrorString
pub(crate) unsafe extern "C" fn animation_effect_get_load_error_string(_this: Ptr) -> Ptr {
    c_text(c"")
}

// AnimationEffect::Unload
pub(crate) unsafe extern "C" fn animation_effect_unload(_this: Ptr) {
    {}
}

// AnimationEffect::ReportLoad
pub(crate) unsafe extern "C" fn animation_effect_report_load(_this: Ptr) {
    {}
}

// AnimationEffect::clear
pub(crate) unsafe extern "C" fn animation_effect_clear(this: Ptr) {
    unsafe {
        ffi::vector_clear(this.add(ANIMATION_EFFECT_FRAMES));
    }
}

// AnimationEffect::~AnimationEffect
pub(crate) unsafe extern "C" fn destroy_animation_effect_animation_effect(this: Ptr) {
    unsafe {
        ffi::animation_effect_clear(this);
    }
}

// AnimationEffect::AnimationEffect
pub(crate) unsafe extern "C" fn initialize_animation_effect_animation_effect(
    this: Ptr,
    _owner: Ptr,
    _asset_id: u32,
) {
    unsafe {
        *this.add(ANIMATION_EFFECT_SUB_ERROR).cast::<i32>() = 0i32;
    }
}

// AnimationEffect::NewLoader
pub(crate) unsafe extern "C" fn animation_effect_new_loader(_this: Ptr) -> Ptr {
    unsafe { crate::asset::assetloaderbase::animationeffect() }
}

// AnimationEffectReader::Update
pub(crate) unsafe extern "C" fn animation_effect_reader_update(this: Ptr, timestep: f32) {
    unsafe {
        if !(*this.add(ANIMATION_EFFECT_READER_USE_THEORA).cast::<bool>()) {
            {
                let place = this.add(ANIMATION_EFFECT_READER_TIME);
                *place.cast::<f32>() = *place.cast::<f32>() + timestep;
            };
            let frame: i32 = (*this.add(ANIMATION_EFFECT_READER_TIME).cast::<f32>()
                * (*((ffi::asset_ref_get(this.add(ANIMATION_EFFECT_READER_AE_REF)))
                    .add(ANIMATION_EFFECT_FRAME_RATE))
                .cast::<i32>() as f32)) as i32;
            if frame
                >= (view::elements::<16>(
                    (ffi::asset_ref_get(this.add(ANIMATION_EFFECT_READER_AE_REF)))
                        .add(ANIMATION_EFFECT_FRAMES),
                )
                .len() as i32)
            {
                ffi::asset_ref_clear(this.add(ANIMATION_EFFECT_READER_AE_REF));
            }
        }
    }
}

// AnimationEffectReader::valid
pub(crate) unsafe extern "C" fn animation_effect_reader_valid(this: Ptr) -> bool {
    unsafe { ffi::asset_ref_valid(this.add(ANIMATION_EFFECT_READER_AE_REF)) }
}

// AnimationEffectReader::AttachTo
pub(crate) unsafe extern "C" fn animation_effect_reader_attach_to(this: Ptr, ae_ref: Ptr) {
    unsafe {
        ffi::asset_ref_assign_2(this.add(ANIMATION_EFFECT_READER_AE_REF), ae_ref);
        *this.add(ANIMATION_EFFECT_READER_TIME).cast::<f32>() = 0.0f32;
        *this.add(ANIMATION_EFFECT_READER_USE_THEORA).cast::<bool>() = !(view::characters(
            (ffi::asset_ref_get(this.add(ANIMATION_EFFECT_READER_AE_REF)))
                .add(ANIMATION_EFFECT_VIDEO_PATH),
        )
        .is_empty());
    }
}

// AnimationEffectReader::GetTextureAssetRef
pub(crate) unsafe extern "C" fn animation_effect_reader_get_texture_asset_ref(this: Ptr) -> Ptr {
    unsafe { this.add(ANIMATION_EFFECT_READER_CLIP_TEX) }
}

// AnimationEffectReader::~AnimationEffectReader
pub(crate) unsafe extern "C" fn destroy_animation_effect_reader_animation_effect_reader(this: Ptr) {
    unsafe {
        ffi::animation_effect_reader_dispose(this);
        crate::graphics::textureref::destroy_texture_ref_texture_ref(
            this.add(ANIMATION_EFFECT_READER_CLIP_TEX),
        );
        ffi::drop_asset_ref(this.add(ANIMATION_EFFECT_READER_AE_REF));
    }
}

// AnimationEffectReader::AnimationEffectReader
pub(crate) unsafe extern "C" fn initialize_animation_effect_reader_animation_effect_reader(
    this: Ptr,
) {
    unsafe {
        ffi::init_asset_ref(this.add(ANIMATION_EFFECT_READER_AE_REF));
        *this.add(ANIMATION_EFFECT_READER_USE_THEORA).cast::<bool>() = false;
        ffi::init_texture_ref(this.add(ANIMATION_EFFECT_READER_CLIP_TEX));
    }
}

// AnimationEffectReader::Dispose
pub(crate) unsafe extern "C" fn animation_effect_reader_dispose(this: Ptr) {
    unsafe { if *this.add(ANIMATION_EFFECT_READER_USE_THEORA).cast::<bool>() {} }
}

// AnimationEffectReader::Done
pub(crate) unsafe extern "C" fn animation_effect_reader_done(_this: Ptr) -> bool {
    false
}

crate::asset::lifetime::asset!(
    "15AnimationEffect", "5Asset", 120;
    super::animation_effect_report_load, super::animation_effect_new_loader;
    members {
        56 => crate::view::nodes::Text,
        88 => crate::view::nodes::Entries<crate::asset::assetref::Texture>,
    }
    initialize super::initialize_animation_effect_animation_effect;
    finish super::destroy_animation_effect_animation_effect;
);
