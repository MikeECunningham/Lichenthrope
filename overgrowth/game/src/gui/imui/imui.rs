//! GUI/IMUI/imui from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: imui.cpp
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
#[path = "bindings/imui.rs"]
mod ffi;
pub(crate) mod renderable;

pub(crate) unsafe extern "C" fn dimensions(this: Ptr) -> view::Components<2> {
    unsafe { view::Components::load(this.add(IMUI_TEXT_DIMENSIONS)) }
}
pub(crate) unsafe extern "C" fn bounding_box(this: Ptr) -> view::Components<2> {
    unsafe { view::Components::load(this.add(IMUI_TEXT_BOUNDING_BOX)) }
}
pub(crate) unsafe extern "C" fn render_flags(this: Ptr, flags: i32) {
    unsafe {
        *this.add(IMUI_TEXT_RENDER_FLAGS).cast::<i32>() = flags;
    }
}

use crate::{NULL, OnceValue, Ptr, Storage, array_element, c_text, copy_bytes, view, zero_bytes};

const IMUI_RENDERABLE_POS: usize = 12;
const IMUI_RENDERABLE_COLOR: usize = 24;
const IMUI_RENDERABLE_ENABLE_CLIP: usize = 44;
const IMUI_RENDERABLE_CLIP_POSITION: usize = 48;
const IMUI_RENDERABLE_CLIP_SIZE: usize = 56;
const IMUI_RENDERABLE_ROTATION: usize = 40;
const IMUI_IMAGE_TEXTURE_REF: usize = 72;
const IMUI_IMAGE_TEXTURE_SIZE: usize = 96;
const IMUI_IMAGE_TEXTURE_OFFSET: usize = 104;
const IMUI_IMAGE_TEXTURE_SOURCE_SIZE: usize = 112;
const IMUI_IMAGE_RENDER_SIZE: usize = 88;
const IMUI_TEXT_TEXT: usize = 72;
const IMUI_TEXT_OWNER: usize = 104;
const IMUI_TEXT_DIMENSIONS: usize = 160;
const IMUI_TEXT_BOUNDING_BOX: usize = 168;
const IMUI_CONTEXT_HOT: usize = 18016;
const IMUI_CONTEXT_ACTIVE: usize = 18020;
const IMUI_CONTEXT_LMB_STATE: usize = 18032;
const IMUI_CONTEXT_MOUSE_POS: usize = 18024;
const MOUSE_MOUSE_DOWN: usize = 180;
const IMUI_CONTEXT_PRESS_STARTED_HERE: usize = 18036;
const IMUI_CONTEXT_RENDER_QUEUE: usize = 0;
const IMUI_TEXT_FONT_NAME: usize = 120;
const IMUI_TEXT_SIZE: usize = 112;
const IMUI_TEXT_FONT_FLAGS: usize = 152;
const IMUI_TEXT_RENDER_FLAGS: usize = 156;
const TEXT_ATLAS_PIXEL_HEIGHT: usize = 36;
const TEXT_ATLAS_ALPHABET: usize = 8;
const CHARACTER_INFO_CODEPOINT: usize = 0;
const FT_VECTOR_X: usize = 0;
const CHARACTER_INFO_ADVANCE_X: usize = 16;
const IMUI_CONTEXT_ATLASES: usize = 88;
const CACHED_TEXT_ATLASES_NUM_ATLASES: usize = 0;
const CACHED_TEXT_ATLASES_CACHED: usize = 8;
const CACHED_TEXT_ATLAS_ATLAS: usize = 520;
const GRAPHICS_GL_SCISSOR: usize = 1120;
const IMUI_RENDERABLE_SKIP_ASPECT_FITTING: usize = 8;
const CONTEXT_WIDTH: usize = 16;
const CONTEXT_HEIGHT: usize = 20;
const CONTEXT_X: usize = 8;
const CONTEXT_Y: usize = 12;
const IMUI_RENDERABLE_TYPE: usize = 64;
const SAMPLER_STATE_LOD_BIAS: usize = 28;
const SAMPLER_STATE_WRAP_S: usize = 8;
const SAMPLER_STATE_WRAP_T: usize = 12;
const IMUI_CONTEXT_IMAGE_INDEX_VBO: usize = 40;
const IMUI_CONTEXT_IMAGE_DATA_VBO: usize = 24;
const CHARACTER_INFO_BEARING: usize = 28;
const CHARACTER_INFO_POS: usize = 20;
const TEXT_ATLAS_ATLAS_DIMS: usize = 0;
const CHARACTER_INFO_WIDTH: usize = 8;
const CHARACTER_INFO_HEIGHT: usize = 12;
const IMUI_CONTEXT_CHARACTER_DATA_VBO: usize = 56;
const IMUI_CONTEXT_CHARACTER_INDEX_VBO: usize = 72;
const TEXT_ATLAS_TEXTURE: usize = 32;
const CACHED_TEXT_ATLAS_PATH: usize = 0;
const CACHED_TEXT_ATLAS_PIXEL_HEIGHT: usize = 512;
const CACHED_TEXT_ATLAS_FLAGS: usize = 516;
const PX_NOMIPMAP: u32 = 2u32;
const PX_NOREDUCE: u32 = 16u32;
const PX_NOCONVERT: u32 = 4u32;
const K_MOUSE_STILL_UP: u32 = 2u32;
const K_MOUSE_UP: u32 = 0u32;
const K_MOUSE_DOWN: u32 = 1u32;
const K_ACTIVE: u32 = 2u32;
const K_HOT: u32 = 1u32;
const K_NOTHING: u32 = 0u32;
const LEFT: u32 = 0u32;
const K_MOUSE_STILL_DOWN: u32 = 3u32;
const IMIU_RIMAGE: u32 = 1u32;
const IMIU_RTEXT: u32 = 2u32;
const K_VBO_ELEMENT: u32 = 1u32;
const K_VBO_STATIC: u32 = 4u32;
const INFO_HEIGHT: u32 = 2u32;
const INFO_ASCENDER: u32 = 0u32;
const K_TEXT_SHADOW: u32 = 1u32;
const ERROR: u32 = 16u32;

// IMUIRenderable::setPosition
pub(crate) unsafe extern "C" fn imui_renderable_set_position(
    this: Ptr,
    mut new_pos: crate::view::Components<3>,
) {
    let new_pos = (&raw mut new_pos).cast::<u8>();
    unsafe {
        view::Components::<3>::load(new_pos).store(this.add(IMUI_RENDERABLE_POS));
    }
}

// IMUIRenderable::setColor
pub(crate) unsafe extern "C" fn imui_renderable_set_color(
    this: Ptr,
    mut new_color: crate::view::Components<4>,
) {
    let new_color = (&raw mut new_color).cast::<u8>();
    unsafe {
        view::Components::<4>::load(new_color).store(this.add(IMUI_RENDERABLE_COLOR));
    }
}

// IMUIRenderable::setClipping
pub(crate) unsafe extern "C" fn imui_renderable_set_clipping(
    this: Ptr,
    mut offset: crate::view::Components<2>,
    mut size: crate::view::Components<2>,
) {
    let offset = (&raw mut offset).cast::<u8>();
    let size = (&raw mut size).cast::<u8>();
    unsafe {
        *this.add(IMUI_RENDERABLE_ENABLE_CLIP).cast::<bool>() = true;
        view::Components::<2>::load(offset).store(this.add(IMUI_RENDERABLE_CLIP_POSITION));
        view::Components::<2>::load(size).store(this.add(IMUI_RENDERABLE_CLIP_SIZE));
    }
}

// IMUIRenderable::disableClipping
pub(crate) unsafe extern "C" fn imui_renderable_disable_clipping(this: Ptr) {
    unsafe {
        *this.add(IMUI_RENDERABLE_ENABLE_CLIP).cast::<bool>() = false;
    }
}

// IMUIRenderable::setRotation
pub(crate) unsafe extern "C" fn imui_renderable_set_rotation(this: Ptr, new_rotation: f32) {
    unsafe {
        *this.add(IMUI_RENDERABLE_ROTATION).cast::<f32>() = new_rotation;
    }
}

// IMUIImage::loadImage
pub(crate) unsafe extern "C" fn imui_image_load_image(this: Ptr, filename: Ptr) -> bool {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
            ffi::asset_ref_assign(
                this.add(IMUI_IMAGE_TEXTURE_REF),
                tmp.create(|dst| {
                    ffi::asset_manager_load_sync(
                        dst,
                        ffi::engine_get_asset_manager(ffi::engine_instance()),
                        filename,
                        (((PX_NOMIPMAP as i32) | (PX_NOREDUCE as i32)) | (PX_NOCONVERT as i32))
                            as u32,
                        0i32 as u32,
                    );
                }),
            );
        }
        // If this was loaded then we can populate some attributes
        if ffi::asset_ref_valid(this.add(IMUI_IMAGE_TEXTURE_REF)) {
            // Record the original texture dimensions
            *(this
                .add(IMUI_IMAGE_TEXTURE_SIZE)
                .wrapping_offset((0i32 as isize).wrapping_mul(4)))
            .cast::<f32>() = ffi::textures_get_reduced_width(
                ffi::textures_instance(),
                this.add(IMUI_IMAGE_TEXTURE_REF),
            ) as f32;
            *(this
                .add(IMUI_IMAGE_TEXTURE_SIZE)
                .wrapping_offset((1i32 as isize).wrapping_mul(4)))
            .cast::<f32>() = ffi::textures_get_reduced_height(
                ffi::textures_instance(),
                this.add(IMUI_IMAGE_TEXTURE_REF),
            ) as f32;
            // Assume that we're going to render the whole thing unless otherwise told
            {
                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                view::Components::<2>::load(tmp_2.create(|dst| {
                    (view::Components::<2>::splat(0.0f64 as f32)).store(dst);
                }))
                .store(this.add(IMUI_IMAGE_TEXTURE_OFFSET));
            }
            view::Components::<2>::load(this.add(IMUI_IMAGE_TEXTURE_SIZE))
                .store(this.add(IMUI_IMAGE_TEXTURE_SOURCE_SIZE));
            // No scaling by default
            view::Components::<2>::load(this.add(IMUI_IMAGE_TEXTURE_SIZE))
                .store(this.add(IMUI_IMAGE_RENDER_SIZE));
            true
        } else {
            // We're not good, tell the caller
            false
        }
    }
}

// IMUIImage::isValid
pub(crate) unsafe extern "C" fn imui_image_is_valid(this: Ptr) -> bool {
    unsafe { ffi::asset_ref_valid(this.add(IMUI_IMAGE_TEXTURE_REF)) }
}

// IMUIImage::getTextureWidth
pub(crate) unsafe extern "C" fn imui_image_get_texture_width(this: Ptr) -> f32 {
    unsafe {
        *(this
            .add(IMUI_IMAGE_TEXTURE_SIZE)
            .wrapping_offset((0i32 as isize).wrapping_mul(4)))
        .cast::<f32>()
    }
}

// IMUIImage::getTextureHeight
pub(crate) unsafe extern "C" fn imui_image_get_texture_height(this: Ptr) -> f32 {
    unsafe {
        *(this
            .add(IMUI_IMAGE_TEXTURE_SIZE)
            .wrapping_offset((1i32 as isize).wrapping_mul(4)))
        .cast::<f32>()
    }
}

// IMUIImage::setRenderOffset
pub(crate) unsafe extern "C" fn imui_image_set_render_offset(
    this: Ptr,
    mut offset: crate::view::Components<2>,
    mut size: crate::view::Components<2>,
) {
    let offset = (&raw mut offset).cast::<u8>();
    let size = (&raw mut size).cast::<u8>();
    unsafe {
        // Make sure we have a valid texture
        if !ffi::imui_image_is_valid(this) {
            return;
        }
        // If the offset is greater than the texture size, let's wrap around
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            view::Components::<2>::load(tmp.create(|dst| {
                (view::Components::<2>([
                    core::ops::Rem::rem(
                        *(offset.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>(),
                        *(this
                            .add(IMUI_IMAGE_TEXTURE_SIZE)
                            .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                        .cast::<f32>(),
                    ),
                    core::ops::Rem::rem(
                        *(offset.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>(),
                        *(this
                            .add(IMUI_IMAGE_TEXTURE_SIZE)
                            .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                        .cast::<f32>(),
                    ),
                ]))
                .store(dst);
            }))
            .store(this.add(IMUI_IMAGE_TEXTURE_OFFSET));
        }
        // Make sure the requested size doesn't go over the size of the texture
        {
            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
            view::Components::<2>::load(tmp_4.create(|dst| {
                (view::Components::<2>([
                    crate::math::scalar::minimum::<f32>(
                        (size.wrapping_offset((0i32 as isize).wrapping_mul(4)))
                            .cast::<f32>()
                            .read(),
                        *(this
                            .add(IMUI_IMAGE_TEXTURE_SIZE)
                            .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                        .cast::<f32>()
                            - *(this
                                .add(IMUI_IMAGE_TEXTURE_OFFSET)
                                .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                            .cast::<f32>(),
                    ),
                    crate::math::scalar::minimum::<f32>(
                        (size.wrapping_offset((1i32 as isize).wrapping_mul(4)))
                            .cast::<f32>()
                            .read(),
                        *(this
                            .add(IMUI_IMAGE_TEXTURE_SIZE)
                            .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                        .cast::<f32>()
                            - *(this
                                .add(IMUI_IMAGE_TEXTURE_OFFSET)
                                .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                            .cast::<f32>(),
                    ),
                ]))
                .store(dst);
            }))
            .store(this.add(IMUI_IMAGE_TEXTURE_SOURCE_SIZE));
        }
    }
}

// IMUIImage::setRenderSize
pub(crate) unsafe extern "C" fn imui_image_set_render_size(
    this: Ptr,
    mut size: crate::view::Components<2>,
) {
    let size = (&raw mut size).cast::<u8>();
    unsafe {
        view::Components::<2>::load(size).store(this.add(IMUI_IMAGE_RENDER_SIZE));
    }
}

// IMUIText::setText
pub(crate) unsafe extern "C" fn imui_text_set_text(this: Ptr, text: Ptr) {
    unsafe {
        ffi::basic_string_assign(this.add(IMUI_TEXT_TEXT), text);
        // Make sure we've been properly initialized with a font
        if *this.add(IMUI_TEXT_OWNER).cast::<Ptr>() != NULL {
            ffi::imui_context_derive_font_dimensions(
                *this.add(IMUI_TEXT_OWNER).cast::<Ptr>(),
                this,
            );
        } else {
            {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                view::Components::<2>::load(tmp.create(|dst| {
                    (view::Components::<2>::splat(0.0f64 as f32)).store(dst);
                }))
                .store(this.add(IMUI_TEXT_DIMENSIONS));
            }
            {
                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                view::Components::<2>::load(tmp_2.create(|dst| {
                    (view::Components::<2>::splat(0.0f64 as f32)).store(dst);
                }))
                .store(this.add(IMUI_TEXT_BOUNDING_BOX));
            }
        }
    }
}

// IMUIText::setRotation
pub(crate) unsafe extern "C" fn imui_text_set_rotation(this: Ptr, new_rotation: f32) {
    unsafe {
        *this.add(IMUI_RENDERABLE_ROTATION).cast::<f32>() = new_rotation;
        // Make sure we've been properly initialized with a font
        if (*this.add(IMUI_TEXT_OWNER).cast::<Ptr>() != NULL)
            && ffi::std_different(this.add(IMUI_TEXT_TEXT), c_text(c""))
        {
            ffi::imui_context_derive_font_dimensions(
                *this.add(IMUI_TEXT_OWNER).cast::<Ptr>(),
                this,
            );
        } else {
            {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                view::Components::<2>::load(tmp.create(|dst| {
                    (view::Components::<2>::splat(0.0f64 as f32)).store(dst);
                }))
                .store(this.add(IMUI_TEXT_DIMENSIONS));
            }
            {
                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                view::Components::<2>::load(tmp_2.create(|dst| {
                    (view::Components::<2>::splat(0.0f64 as f32)).store(dst);
                }))
                .store(this.add(IMUI_TEXT_BOUNDING_BOX));
            }
        }
    }
}

// IMUIContext::Init
pub(crate) unsafe extern "C" fn imui_context_init(this: Ptr) {
    unsafe {
        *this.add(IMUI_CONTEXT_HOT).cast::<i32>() = 1i32.wrapping_neg();
        *this.add(IMUI_CONTEXT_ACTIVE).cast::<i32>() = 1i32.wrapping_neg();
        *this.add(IMUI_CONTEXT_LMB_STATE).cast::<u32>() = K_MOUSE_STILL_UP;
    }
}

// IMUIContext::DoButton
pub(crate) unsafe extern "C" fn imui_context_do_button(
    this: Ptr,
    id: i32,
    mut top_left: crate::view::Components<2>,
    mut bottom_right: crate::view::Components<2>,
    ui_state: Ptr,
) -> bool {
    let top_left = (&raw mut top_left).cast::<u8>();
    let bottom_right = (&raw mut bottom_right).cast::<u8>();
    unsafe {
        let mut mouse_over: bool = false;
        if (((*(this
            .add(IMUI_CONTEXT_MOUSE_POS)
            .wrapping_offset((0i32 as isize).wrapping_mul(4)))
        .cast::<f32>()
            > *(top_left.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>())
            && (*(this
                .add(IMUI_CONTEXT_MOUSE_POS)
                .wrapping_offset((0i32 as isize).wrapping_mul(4)))
            .cast::<f32>()
                < *(bottom_right.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>()))
            && (*(this
                .add(IMUI_CONTEXT_MOUSE_POS)
                .wrapping_offset((1i32 as isize).wrapping_mul(4)))
            .cast::<f32>()
                > *(top_left.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>()))
            && (*(this
                .add(IMUI_CONTEXT_MOUSE_POS)
                .wrapping_offset((1i32 as isize).wrapping_mul(4)))
            .cast::<f32>()
                < *(bottom_right.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>())
        {
            mouse_over = true;
        }
        ffi::imui_context_do_button_mouse_over(this, id, mouse_over, ui_state)
    }
}

// IMUIContext::DoButtonMouseOver
pub(crate) unsafe extern "C" fn imui_context_do_button_mouse_over(
    this: Ptr,
    id: i32,
    mouse_over: bool,
    ui_state: Ptr,
) -> bool {
    unsafe {
        let mut result_2: bool = false;
        if (*this.add(IMUI_CONTEXT_ACTIVE).cast::<i32>() == id)
            && ((*this.add(IMUI_CONTEXT_LMB_STATE).cast::<u32>() as i32) == (K_MOUSE_UP as i32))
        {
            if *this.add(IMUI_CONTEXT_HOT).cast::<i32>() == id {
                result_2 = true;
            }
            *this.add(IMUI_CONTEXT_ACTIVE).cast::<i32>() = 1i32.wrapping_neg();
        } else {
            if (*this.add(IMUI_CONTEXT_HOT).cast::<i32>() == id)
                && ((*this.add(IMUI_CONTEXT_LMB_STATE).cast::<u32>() as i32)
                    == (K_MOUSE_DOWN as i32))
            {
                *this.add(IMUI_CONTEXT_ACTIVE).cast::<i32>() = id;
            }
        }
        if mouse_over {
            if (*this.add(IMUI_CONTEXT_ACTIVE).cast::<i32>() == 1i32.wrapping_neg())
                && (*this.add(IMUI_CONTEXT_HOT).cast::<i32>() == 1i32.wrapping_neg())
            {
                *this.add(IMUI_CONTEXT_HOT).cast::<i32>() = id;
            }
        } else {
            if *this.add(IMUI_CONTEXT_HOT).cast::<i32>() == id {
                *this.add(IMUI_CONTEXT_HOT).cast::<i32>() = 1i32.wrapping_neg();
            }
        }
        if *this.add(IMUI_CONTEXT_ACTIVE).cast::<i32>() == id {
            *ui_state.cast::<u32>() = K_ACTIVE;
        } else {
            if *this.add(IMUI_CONTEXT_HOT).cast::<i32>() == id {
                *ui_state.cast::<u32>() = K_HOT;
            } else {
                *ui_state.cast::<u32>() = K_NOTHING;
            }
        }
        result_2
    }
}

// IMUIContext::ClearHot
pub(crate) unsafe extern "C" fn imui_context_clear_hot(this: Ptr) {
    unsafe {
        *this.add(IMUI_CONTEXT_HOT).cast::<i32>() = 1i32.wrapping_neg();
    }
}

// IMUIContext::UpdateControls
pub(crate) unsafe extern "C" fn imui_context_update_controls(this: Ptr) {
    unsafe {
        let user_input: Ptr = ffi::input_instance();
        let mouse: Ptr = ffi::input_get_mouse(user_input);
        let pressed: bool = ffi::player_menu_ui_allows_mouse()
            && (*(array_element::<4>(mouse.add(MOUSE_MOUSE_DOWN), LEFT as isize)).cast::<i32>()
                != 0i32);
        let was_pressed: bool = ((*this.add(IMUI_CONTEXT_LMB_STATE).cast::<u32>() as i32)
            == (K_MOUSE_DOWN as i32))
            || ((*this.add(IMUI_CONTEXT_LMB_STATE).cast::<u32>() as i32)
                == (K_MOUSE_STILL_DOWN as i32));
        let dragging: bool = (was_pressed
            && *this.add(IMUI_CONTEXT_PRESS_STARTED_HERE).cast::<bool>())
            && ffi::player_menu_ui_allows_mouse();
        let position_storage = std::pin::pin!(Storage::<8>::new(None));
        let position = position_storage.create(|dst| {
            (view::Components::<2>::splat(0.0)).store(dst);
        });
        let located: bool = ffi::player_menu_ui_mouse_top_left(position, dragging);
        if pressed && !was_pressed {
            *this.add(IMUI_CONTEXT_PRESS_STARTED_HERE).cast::<bool>() = located;
        }
        if located && (!was_pressed || *this.add(IMUI_CONTEXT_PRESS_STARTED_HERE).cast::<bool>()) {
            {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                view::Components::<2>::load(tmp.create(|dst| {
                    (view::Components::<2>([
                        *position.wrapping_add(0).cast::<f32>(),
                        ((ffi::player_menu_ui_height() as f32)
                            - *position.wrapping_add(4).cast::<f32>()),
                    ]))
                    .store(dst);
                }))
                .store(this.add(IMUI_CONTEXT_MOUSE_POS));
            }
        } else {
            if !dragging || !pressed {
                {
                    let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                    view::Components::<2>::load(tmp_2.create(|dst| {
                        (view::Components::<2>::splat(-(1.0E+5f32))).store(dst);
                    }))
                    .store(this.add(IMUI_CONTEXT_MOUSE_POS));
                }
            }
        }
        // A drag with a temporarily unavailable OS pointer keeps its last position.
        // A release outside the window must not click the last hovered control.
        if (was_pressed && !pressed) && !located {
            *this.add(IMUI_CONTEXT_LMB_STATE).cast::<u32>() = K_MOUSE_STILL_UP;
            return;
        }
        {
            match *this.add(IMUI_CONTEXT_LMB_STATE).cast::<u32>() as i32 {
                key if key == (K_MOUSE_UP as i32) => {
                    *this.add(IMUI_CONTEXT_LMB_STATE).cast::<u32>() = K_MOUSE_STILL_UP;
                    if pressed {
                        *this.add(IMUI_CONTEXT_LMB_STATE).cast::<u32>() = K_MOUSE_DOWN;
                    }
                }
                key if key == (K_MOUSE_STILL_UP as i32) => {
                    if pressed {
                        *this.add(IMUI_CONTEXT_LMB_STATE).cast::<u32>() = K_MOUSE_DOWN;
                    }
                }
                key if key == (K_MOUSE_DOWN as i32) => {
                    *this.add(IMUI_CONTEXT_LMB_STATE).cast::<u32>() = K_MOUSE_STILL_DOWN;
                    if !pressed {
                        *this.add(IMUI_CONTEXT_LMB_STATE).cast::<u32>() = K_MOUSE_UP;
                    }
                }
                key if key == (K_MOUSE_STILL_DOWN as i32) => {
                    if !pressed {
                        *this.add(IMUI_CONTEXT_LMB_STATE).cast::<u32>() = K_MOUSE_UP;
                    }
                }
                _ => {}
            }
        }
    }
}

// IMUIContext::getMousePosition
pub(crate) unsafe extern "C" fn imui_context_get_mouse_position(
    this: Ptr,
) -> crate::view::Components<2> {
    unsafe { crate::view::Components::<2>::load(this.add(IMUI_CONTEXT_MOUSE_POS)) }
}

// IMUIContext::getLeftMouseState
pub(crate) unsafe extern "C" fn imui_context_get_left_mouse_state(this: Ptr) -> u32 {
    unsafe { *this.add(IMUI_CONTEXT_LMB_STATE).cast::<u32>() }
}

// IMUIContext::~IMUIContext
#[unsafe(export_name = "_ZN11IMUIContextD1Ev")]
pub(crate) unsafe extern "C" fn destroy_imui_context_imui_context(this: Ptr) {
    unsafe {
        // Free up our resources
        ffi::imui_context_clear_text_atlases(this);
        view::owners::free(this.add(RENDERABLES));
        for i in (0..ATLAS_COUNT).rev() {
            crate::graphics::text::destroy_text_atlas_text_atlas(atlas(this, i));
        }
        view::handles::release_vbo_ring(this.add(IMUI_CONTEXT_CHARACTER_INDEX_VBO));
        view::handles::release_vbo_ring(this.add(IMUI_CONTEXT_CHARACTER_DATA_VBO));
        view::handles::vbo::destroy(this.add(IMUI_CONTEXT_IMAGE_INDEX_VBO));
        view::handles::release_vbo_ring(this.add(IMUI_CONTEXT_IMAGE_DATA_VBO));
        view::owners::free(this.add(IMUI_CONTEXT_RENDER_QUEUE));
    }
}

// IMUIContext::queueImage
pub(crate) unsafe extern "C" fn imui_context_queue_image(this: Ptr, new_image: Ptr) {
    unsafe {
        let mut queued_image: Ptr = ffi::new_imui_image(new_image);
        ffi::vector_push_back(
            this.add(IMUI_CONTEXT_RENDER_QUEUE),
            (&raw mut queued_image).cast::<u8>(),
        );
    }
}

// IMUIContext::makeText
pub(crate) unsafe extern "C" fn imui_context_make_text(
    output: Ptr,
    this: Ptr,
    font_name: Ptr,
    size: i32,
    font_flags: i32,
    render_flags: i32,
) -> Ptr {
    unsafe {
        let new_text_storage = std::pin::pin!(Storage::<176>::new(Some(ffi::drop_imui_text)));
        let new_text = new_text_storage.create(|dst| {
            ffi::init_imui_text(dst);
        });
        ffi::basic_string_assign(new_text.add(IMUI_TEXT_FONT_NAME), font_name);
        *new_text.add(IMUI_TEXT_SIZE).cast::<i32>() = size;
        *new_text.add(IMUI_TEXT_FONT_FLAGS).cast::<i32>() = font_flags;
        *new_text.add(IMUI_TEXT_RENDER_FLAGS).cast::<i32>() = render_flags;
        *new_text.add(IMUI_TEXT_OWNER).cast::<Ptr>() = this;
        ffi::init_imui_text_2(output, new_text);
        output
    }
}

// IMUIContext::deriveFontDimensions
pub(crate) unsafe extern "C" fn imui_context_derive_font_dimensions(this: Ptr, text: Ptr) {
    unsafe {
        // Make sure we have a meaningful text object
        if ((*text.add(IMUI_TEXT_OWNER).cast::<Ptr>() == NULL)
            || ffi::std_equal(text.add(IMUI_TEXT_TEXT), c_text(c"")))
            || ffi::std_equal(text.add(IMUI_TEXT_FONT_NAME), c_text(c""))
        {
            // If not make sure that the dimensions are sensible
            {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                view::Components::<2>::load(tmp.create(|dst| {
                    (view::Components::<2>::splat(0.0f64 as f32)).store(dst);
                }))
                .store(text.add(IMUI_TEXT_DIMENSIONS));
            }
            {
                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                view::Components::<2>::load(tmp_2.create(|dst| {
                    (view::Components::<2>::splat(0.0f64 as f32)).store(dst);
                }))
                .store(text.add(IMUI_TEXT_BOUNDING_BOX));
            }
            return;
        }
        let atlas: Ptr = {
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::imui_context_get_text_atlas(
                this,
                tmp_3.create(|dst| {
                    ffi::init_basic_string(dst, text.add(IMUI_TEXT_FONT_NAME));
                }),
                *text.add(IMUI_TEXT_SIZE).cast::<i32>(),
                *text.add(IMUI_TEXT_FONT_FLAGS).cast::<i32>(),
            )
        };
        if atlas == NULL {
            let error_message_storage =
                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let error_message = error_message_storage.create(|dst| {
                ffi::std_add(
                    dst,
                    c_text(c"Unable to find font "),
                    text.add(IMUI_TEXT_FONT_NAME),
                );
            });
            {
                let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                view::Components::<2>::load(tmp_4.create(|dst| {
                    (view::Components::<2>::splat(0.0f64 as f32)).store(dst);
                }))
                .store(text.add(IMUI_TEXT_DIMENSIONS));
            }
            {
                let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                view::Components::<2>::load(tmp_5.create(|dst| {
                    (view::Components::<2>::splat(0.0f64 as f32)).store(dst);
                }))
                .store(text.add(IMUI_TEXT_BOUNDING_BOX));
            }
            ffi::display_error(c_text(c"Error"), view::characters(error_message).first);
            return;
        }
        // Now that we're sure everything is ok, we can finally figure out how big our text is
        let dimensions_storage = std::pin::pin!(Storage::<8>::new(None));
        let dimensions = dimensions_storage.create(|dst| {
            (view::Components::<2>([
                0i32 as f32,
                *atlas.add(TEXT_ATLAS_PIXEL_HEIGHT).cast::<i32>() as f32,
            ]))
            .store(dst);
        });
        // Get our singleton
        let font_renderer: Ptr = ffi::font_renderer_instance();
        let mut last_c: i32 = 1i32.wrapping_neg();
        let _length: i32 = view::characters(text.add(IMUI_TEXT_TEXT)).len() as i32;
        let mut current_line_x: i32 = 0i32;
        let utf32_string_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let utf32_string = utf32_string_storage.create(|dst| {
            ffi::init_vector(dst);
        });
        {
            let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
            {
                let begin = *(tmp_6.create(|dst| {
                    view::set_pointer(dst, view::characters(text.add(IMUI_TEXT_TEXT)).first);
                }))
                .cast::<Ptr>();
                let end = *(tmp_7.create(|dst| {
                    view::set_pointer(dst, view::characters(text.add(IMUI_TEXT_TEXT)).last);
                }))
                .cast::<Ptr>();
                if !begin.is_null() && begin < end {
                    let bytes = std::slice::from_raw_parts(
                        begin,
                        (end as usize).saturating_sub(begin as usize),
                    );
                    let valid = match std::str::from_utf8(bytes) {
                        Ok(value) => value,
                        Err(error) => {
                            eprintln!(
                                "UI text truncated at invalid UTF-8 byte {}",
                                error.valid_up_to()
                            );
                            std::str::from_utf8_unchecked(&bytes[..error.valid_up_to()])
                        }
                    };
                    let chars: Vec<u32> = valid.chars().map(u32::from).collect();
                    ffi::text_scalars(
                        utf32_string,
                        chars.as_ptr().cast_mut().cast(),
                        chars.len() as u64,
                    );
                }
            }
        }
        {
            let range1: Ptr = utf32_string;
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                'body_1: {
                    let c: u32 = *view::cursor(begin1).cast::<u32>();
                    {
                        if c == (10i8 as u32) {
                            if (current_line_x as f32)
                                > *(dimensions.wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                    .cast::<f32>()
                            {
                                *(dimensions.wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                    .cast::<f32>() = current_line_x as f32;
                            }
                            {
                                let place =
                                    dimensions.wrapping_offset((1i32 as isize).wrapping_mul(4));
                                *place.cast::<f32>() = *place.cast::<f32>()
                                    + (*atlas.add(TEXT_ATLAS_PIXEL_HEIGHT).cast::<i32>() as f32);
                            };
                            // Reset our x position
                            current_line_x = 0i32;
                            last_c = 1i32.wrapping_neg();
                            // Go onto the next character
                            break 'body_1;
                        }
                        let character_storage = std::pin::pin!(Storage::<8>::new(None));
                        let character = character_storage.create(|dst| {
                            ffi::init_normal_iterator(dst);
                        });
                        {
                            {
                                let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
                                ffi::normal_iterator_assign(
                                    character,
                                    tmp_8.create(|dst| {
                                        view::set_pointer(
                                            dst,
                                            view::elements::<36>(atlas.add(TEXT_ATLAS_ALPHABET))
                                                .first,
                                        );
                                    }),
                                );
                            }
                            'cycle_2: while {
                                let tmp_10 = std::pin::pin!(Storage::<8>::new(None));
                                view::cursor(character)
                                    != view::cursor(tmp_10.create(|dst| {
                                        view::set_pointer(
                                            dst,
                                            view::elements::<36>(atlas.add(TEXT_ATLAS_ALPHABET))
                                                .last,
                                        );
                                    }))
                            } {
                                {
                                    if *view::cursor(character)
                                        .add(CHARACTER_INFO_CODEPOINT)
                                        .cast::<u32>()
                                        == c
                                    {
                                        break 'cycle_2;
                                    }
                                }
                                {
                                    let tmp_9 = std::pin::pin!(Storage::<8>::new(None));
                                    tmp_9.create(|dst| {
                                        ffi::normal_iterator_next(dst, character, 0i32);
                                    });
                                }
                            }
                        }
                        // Make sure it's a character we can render
                        if {
                            let tmp_11 = std::pin::pin!(Storage::<8>::new(None));
                            view::cursor(character)
                                != view::cursor(tmp_11.create(|dst| {
                                    view::set_pointer(
                                        dst,
                                        view::elements::<36>(atlas.add(TEXT_ATLAS_ALPHABET)).last,
                                    );
                                }))
                        } {
                            // Put in the approriate ammount of space
                            let mut kerning_x: i32 = 0i32;
                            if last_c != 1i32.wrapping_neg() {
                                let vec_storage = std::pin::pin!(Storage::<16>::new(None));
                                let vec = vec_storage.create(|dst| {
                                    zero_bytes(dst, 16);
                                });
                                ffi::font_renderer_get_kerning(
                                    font_renderer,
                                    0i32,
                                    last_c as i8,
                                    c as i8,
                                    vec,
                                );
                                kerning_x = (*vec.add(FT_VECTOR_X).cast::<i64>())
                                    .wrapping_div(64i32 as i64)
                                    as i32;
                            }
                            current_line_x = current_line_x.wrapping_add(kerning_x);
                            current_line_x = current_line_x.wrapping_add(
                                *view::cursor(character)
                                    .add(CHARACTER_INFO_ADVANCE_X)
                                    .cast::<i32>(),
                            );
                            last_c = c as i32;
                        }
                    }
                }
                view::advance_cursor(begin1, 4);
            }
        }
        if (current_line_x as f32)
            > *(dimensions.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>()
        {
            *(dimensions.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>() =
                current_line_x as f32;
        }
        view::Components::<2>::load(dimensions).store(text.add(IMUI_TEXT_DIMENSIONS));
        // Now we compute the dimensions under a given rotation
        if *text.add(IMUI_RENDERABLE_ROTATION).cast::<f32>() == (0i32 as f32) {
            view::Components::<2>::load(dimensions).store(text.add(IMUI_TEXT_BOUNDING_BOX));
        } else {
            let half_x: f32 = *(text
                .add(IMUI_TEXT_DIMENSIONS)
                .wrapping_offset((0i32 as isize).wrapping_mul(4)))
            .cast::<f32>()
                / 2.0f32;
            let half_y: f32 = *(text
                .add(IMUI_TEXT_DIMENSIONS)
                .wrapping_offset((1i32 as isize).wrapping_mul(4)))
            .cast::<f32>()
                / 2.0f32;
            // Define four coordinates
            let ul_storage = std::pin::pin!(Storage::<8>::new(None));
            let ul = ul_storage.create(|dst| {
                (view::Components::<2>([-half_x, half_y])).store(dst);
            });
            let ur_storage = std::pin::pin!(Storage::<8>::new(None));
            let ur = ur_storage.create(|dst| {
                (view::Components::<2>([half_x, half_y])).store(dst);
            });
            let ll_storage = std::pin::pin!(Storage::<8>::new(None));
            let ll = ll_storage.create(|dst| {
                (view::Components::<2>([-half_x, -half_y])).store(dst);
            });
            let lr_storage = std::pin::pin!(Storage::<8>::new(None));
            let lr = lr_storage.create(|dst| {
                (view::Components::<2>([half_x, -half_y])).store(dst);
            });
            // Get the rotation in radians
            let rotation: f32 = *text.add(IMUI_RENDERABLE_ROTATION).cast::<f32>()
                * (std::f32::consts::PI / 180_f32);
            let ulp_storage = std::pin::pin!(Storage::<8>::new(None));
            let ulp = ulp_storage.create(|dst| {
                (view::Components::<2>([
                    ((*(ul.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>()
                        * ffi::cosf(rotation))
                        - (*(ul.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>()
                            * ffi::sinf(rotation))),
                    ((*(ul.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>()
                        * ffi::sinf(rotation))
                        + (*(ul.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>()
                            * ffi::cosf(rotation))),
                ]))
                .store(dst);
            });
            let urp_storage = std::pin::pin!(Storage::<8>::new(None));
            let urp = urp_storage.create(|dst| {
                (view::Components::<2>([
                    ((*(ur.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>()
                        * ffi::cosf(rotation))
                        - (*(ur.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>()
                            * ffi::sinf(rotation))),
                    ((*(ur.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>()
                        * ffi::sinf(rotation))
                        + (*(ur.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>()
                            * ffi::cosf(rotation))),
                ]))
                .store(dst);
            });
            let llp_storage = std::pin::pin!(Storage::<8>::new(None));
            let llp = llp_storage.create(|dst| {
                (view::Components::<2>([
                    ((*(ll.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>()
                        * ffi::cosf(rotation))
                        - (*(ll.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>()
                            * ffi::sinf(rotation))),
                    ((*(ll.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>()
                        * ffi::sinf(rotation))
                        + (*(ll.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>()
                            * ffi::cosf(rotation))),
                ]))
                .store(dst);
            });
            let lrp_storage = std::pin::pin!(Storage::<8>::new(None));
            let lrp = lrp_storage.create(|dst| {
                (view::Components::<2>([
                    ((*(lr.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>()
                        * ffi::cosf(rotation))
                        - (*(lr.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>()
                            * ffi::sinf(rotation))),
                    ((*(lr.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>()
                        * ffi::sinf(rotation))
                        + (*(lr.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>()
                            * ffi::cosf(rotation))),
                ]))
                .store(dst);
            });
            // Now find the extremal points
            let max_x: f32 = crate::math::scalar::maximum::<f32>(
                crate::math::scalar::maximum::<f32>(
                    (ulp.wrapping_offset((0i32 as isize).wrapping_mul(4)))
                        .cast::<f32>()
                        .read(),
                    (urp.wrapping_offset((0i32 as isize).wrapping_mul(4)))
                        .cast::<f32>()
                        .read(),
                ),
                crate::math::scalar::maximum::<f32>(
                    (llp.wrapping_offset((0i32 as isize).wrapping_mul(4)))
                        .cast::<f32>()
                        .read(),
                    (lrp.wrapping_offset((0i32 as isize).wrapping_mul(4)))
                        .cast::<f32>()
                        .read(),
                ),
            );
            let min_x: f32 = crate::math::scalar::minimum::<f32>(
                crate::math::scalar::minimum::<f32>(
                    (ulp.wrapping_offset((0i32 as isize).wrapping_mul(4)))
                        .cast::<f32>()
                        .read(),
                    (urp.wrapping_offset((0i32 as isize).wrapping_mul(4)))
                        .cast::<f32>()
                        .read(),
                ),
                crate::math::scalar::minimum::<f32>(
                    (llp.wrapping_offset((0i32 as isize).wrapping_mul(4)))
                        .cast::<f32>()
                        .read(),
                    (lrp.wrapping_offset((0i32 as isize).wrapping_mul(4)))
                        .cast::<f32>()
                        .read(),
                ),
            );
            let max_y: f32 = crate::math::scalar::maximum::<f32>(
                crate::math::scalar::maximum::<f32>(
                    (ulp.wrapping_offset((1i32 as isize).wrapping_mul(4)))
                        .cast::<f32>()
                        .read(),
                    (urp.wrapping_offset((1i32 as isize).wrapping_mul(4)))
                        .cast::<f32>()
                        .read(),
                ),
                crate::math::scalar::maximum::<f32>(
                    (llp.wrapping_offset((1i32 as isize).wrapping_mul(4)))
                        .cast::<f32>()
                        .read(),
                    (lrp.wrapping_offset((1i32 as isize).wrapping_mul(4)))
                        .cast::<f32>()
                        .read(),
                ),
            );
            let min_y: f32 = crate::math::scalar::minimum::<f32>(
                crate::math::scalar::minimum::<f32>(
                    (ulp.wrapping_offset((1i32 as isize).wrapping_mul(4)))
                        .cast::<f32>()
                        .read(),
                    (urp.wrapping_offset((1i32 as isize).wrapping_mul(4)))
                        .cast::<f32>()
                        .read(),
                ),
                crate::math::scalar::minimum::<f32>(
                    (llp.wrapping_offset((1i32 as isize).wrapping_mul(4)))
                        .cast::<f32>()
                        .read(),
                    (lrp.wrapping_offset((1i32 as isize).wrapping_mul(4)))
                        .cast::<f32>()
                        .read(),
                ),
            );
            // Finally write out our bouding values
            {
                let tmp_12 = std::pin::pin!(Storage::<8>::new(None));
                view::Components::<2>::load(tmp_12.create(|dst| {
                    (view::Components::<2>([
                        (f32::abs(max_x) + f32::abs(min_x)),
                        (f32::abs(max_y) + f32::abs(min_y)),
                    ]))
                    .store(dst);
                }))
                .store(text.add(IMUI_TEXT_BOUNDING_BOX));
            }
        }
    }
}

// IMUIContext::queueText
pub(crate) unsafe extern "C" fn imui_context_queue_text(this: Ptr, new_text: Ptr) {
    unsafe {
        let mut queued_text: Ptr = ffi::new_imui_text(new_text);
        ffi::vector_push_back(
            this.add(IMUI_CONTEXT_RENDER_QUEUE),
            (&raw mut queued_text).cast::<u8>(),
        );
    }
}

// IMUIContext::clearTextAtlases
pub(crate) unsafe extern "C" fn imui_context_clear_text_atlases(this: Ptr) {
    unsafe {
        {
            let mut i: i32 = 0i32;
            while i < *this
                .add(IMUI_CONTEXT_ATLASES)
                .add(CACHED_TEXT_ATLASES_NUM_ATLASES)
                .cast::<i32>()
            {
                {
                    ffi::text_atlas_dispose(
                        (array_element::<560>(
                            this.add(IMUI_CONTEXT_ATLASES)
                                .add(CACHED_TEXT_ATLASES_CACHED),
                            i as isize,
                        ))
                        .add(CACHED_TEXT_ATLAS_ATLAS),
                    );
                }
                i = i.wrapping_add(1i32);
            }
        }
        // Reset the cached atlas counter
        *this
            .add(IMUI_CONTEXT_ATLASES)
            .add(CACHED_TEXT_ATLASES_NUM_ATLASES)
            .cast::<i32>() = 0i32;
    }
}

// RenderableZCompare::operator()
pub(crate) unsafe extern "C" fn renderable_z_compare_invoke(_this: Ptr, a: Ptr, b: Ptr) -> bool {
    unsafe {
        *(a.add(IMUI_RENDERABLE_POS)
            .wrapping_offset((2i32 as isize).wrapping_mul(4)))
        .cast::<f32>()
            > *(b
                .add(IMUI_RENDERABLE_POS)
                .wrapping_offset((2i32 as isize).wrapping_mul(4)))
            .cast::<f32>()
    }
}

// IMUIContext::render
pub(crate) unsafe extern "C" fn imui_context_render(this: Ptr) {
    unsafe {
        let _p453 = crate::graphics::frame_timers::gpu_zone(c"IMUIContext::render");
        let graphics: Ptr = ffi::graphics_instance();
        let shaders: Ptr = ffi::shaders_instance();
        let textures: Ptr = ffi::textures_instance();
        // Sort renderables so we can draw them in order of depth
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<1>::new(None));
            ffi::std_sort(
                tmp.create(|dst| {
                    view::set_pointer(
                        dst,
                        view::elements::<8>(this.add(IMUI_CONTEXT_RENDER_QUEUE)).first,
                    );
                }),
                tmp_2.create(|dst| {
                    view::set_pointer(
                        dst,
                        view::elements::<8>(this.add(IMUI_CONTEXT_RENDER_QUEUE)).last,
                    );
                }),
                tmp_3.create(|dst| {
                    zero_bytes(dst, 1);
                }),
            );
        }
        let shader_id: i32 = {
            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_return_program(
                shaders,
                tmp_4.create(|dst| {
                    ffi::init_basic_string_2(dst, c_text(c"simple_2d #TEXTURE #FLIPPED"));
                }),
            )
        };
        ffi::shaders_set_program(shaders, shader_id);
        let mvp_mat_id: i32 = {
            let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_return_shader_variable(
                shaders,
                tmp_5.create(|dst| {
                    ffi::init_basic_string_2(dst, c_text(c"mvp_mat"));
                }),
                shader_id,
            )
        };
        let color_id: i32 = {
            let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_return_shader_variable(
                shaders,
                tmp_6.create(|dst| {
                    ffi::init_basic_string_2(dst, c_text(c"color"));
                }),
                shader_id,
            )
        };
        crate::graphics::graphics::apply_state(graphics, crate::graphics::state::GlState::HUD);
        let proj_mat_storage = std::pin::pin!(Storage::<64>::new(None));
        let proj_mat = proj_mat_storage.create(|dst| {
            ffi::init_tmat4x4(dst);
        });
        let mut win_width: f32 = ffi::player_menu_ui_width() as f32;
        let mut win_height: f32 = ffi::player_menu_ui_height() as f32;
        let menu: Ptr = ffi::player_menu_ui_current();
        let previous_scissor: bool = ffi::graphics_scissor_test_enabled(graphics);
        let previous_scissor_rect_storage = std::pin::pin!(Storage::<16>::new(None));
        let previous_scissor_rect = previous_scissor_rect_storage.create(|dst| {
            {
                zero_bytes(dst, 16);
                *dst.add(0).cast::<i32>() = *graphics.add(GRAPHICS_GL_SCISSOR).cast::<i32>();
                *dst.add(4).cast::<i32>() = *graphics
                    .add(GRAPHICS_GL_SCISSOR)
                    .wrapping_add(4)
                    .cast::<i32>();
                *dst.add(8).cast::<i32>() = *graphics
                    .add(GRAPHICS_GL_SCISSOR)
                    .wrapping_add(8)
                    .cast::<i32>();
                *dst.add(12).cast::<i32>() = *graphics
                    .add(GRAPHICS_GL_SCISSOR)
                    .wrapping_add(12)
                    .cast::<i32>();
            };
        });
        let max_aspect_ratio: f32 = 16.0f32 / 9.0f32;
        let aspect_ratio: f32 = win_width / win_height;
        let mut x_offset: f32 = 0.0f32;
        while view::elements::<8>(this.add(IMUI_CONTEXT_RENDER_QUEUE)).len() > (0i32 as u64) {
            let renderable: Ptr = *(view::elements::<8>(this.add(IMUI_CONTEXT_RENDER_QUEUE)).get(
                (view::elements::<8>(this.add(IMUI_CONTEXT_RENDER_QUEUE)).len())
                    .wrapping_sub(1i32 as u64),
            ))
            .cast::<Ptr>();
            ffi::vector_resize(
                this.add(IMUI_CONTEXT_RENDER_QUEUE),
                (view::elements::<8>(this.add(IMUI_CONTEXT_RENDER_QUEUE)).len())
                    .wrapping_sub(1i32 as u64),
            );
            x_offset = 0.0f32;
            if (*renderable
                .add(IMUI_RENDERABLE_SKIP_ASPECT_FITTING)
                .cast::<bool>() as i32)
                == (false as i32)
            {
                if aspect_ratio > max_aspect_ratio {
                    x_offset = (win_width - (win_height * max_aspect_ratio)) / 2.0f32;
                }
            }
            {
                let tmp_7 = std::pin::pin!(Storage::<4>::new(None));
                let tmp_8 = std::pin::pin!(Storage::<4>::new(None));
                let tmp_9 = std::pin::pin!(Storage::<64>::new(None));
                let tmp_10 = std::pin::pin!(Storage::<4>::new(None));
                let tmp_11 = std::pin::pin!(Storage::<4>::new(None));
                let tmp_12 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_13 = std::pin::pin!(Storage::<64>::new(None));
                let tmp_14 = std::pin::pin!(Storage::<64>::new(None));
                ffi::tmat4x4_assign(
                    proj_mat,
                    tmp_14.create(|dst| {
                        ffi::reverse_z(
                            dst,
                            tmp_13.create(|dst| {
                                ffi::glm_translate(
                                    dst,
                                    tmp_9.create(|dst| {
                                        ffi::glm_ortho(
                                            dst,
                                            tmp_7.put(0.0f32),
                                            (&raw mut win_width).cast::<u8>(),
                                            tmp_8.put(0.0f32),
                                            (&raw mut win_height).cast::<u8>(),
                                        );
                                    }),
                                    tmp_12.create(|dst| {
                                        ffi::init_tvec3(
                                            dst,
                                            (&raw mut x_offset).cast::<u8>(),
                                            tmp_10.put(0.0f32),
                                            tmp_11.put(0.0f32),
                                        );
                                    }),
                                );
                            }),
                        );
                    }),
                );
            }
            if *renderable.add(IMUI_RENDERABLE_ENABLE_CLIP).cast::<bool>() || !menu.is_null() {
                let mut x: i32 = 0i32;
                let mut y: i32 = 0i32;
                let mut right: i32 = win_width as i32;
                let mut top: i32 = win_height as i32;
                if *renderable.add(IMUI_RENDERABLE_ENABLE_CLIP).cast::<bool>() {
                    x = (*(renderable
                        .add(IMUI_RENDERABLE_CLIP_POSITION)
                        .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                    .cast::<f32>()
                        + x_offset) as i32;
                    y = ((win_height
                        - *(renderable
                            .add(IMUI_RENDERABLE_CLIP_POSITION)
                            .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                        .cast::<f32>())
                        - *(renderable
                            .add(IMUI_RENDERABLE_CLIP_SIZE)
                            .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                        .cast::<f32>()) as i32;
                    right = x.wrapping_add(
                        *(renderable
                            .add(IMUI_RENDERABLE_CLIP_SIZE)
                            .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                        .cast::<f32>() as i32,
                    );
                    top = y.wrapping_add(
                        *(renderable
                            .add(IMUI_RENDERABLE_CLIP_SIZE)
                            .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                        .cast::<f32>() as i32,
                    );
                }
                if !menu.is_null() {
                    {
                        x = crate::math::scalar::maximum::<i32>(
                            0i32,
                            crate::math::scalar::minimum::<i32>(
                                (menu.add(CONTEXT_WIDTH)).cast::<i32>().read(),
                                x,
                            ),
                        );
                    }
                    {
                        y = crate::math::scalar::maximum::<i32>(
                            0i32,
                            crate::math::scalar::minimum::<i32>(
                                (menu.add(CONTEXT_HEIGHT)).cast::<i32>().read(),
                                y,
                            ),
                        );
                    }
                    right = crate::math::scalar::minimum::<i32>(
                        (menu.add(CONTEXT_WIDTH)).cast::<i32>().read(),
                        right,
                    );
                    top = crate::math::scalar::minimum::<i32>(
                        (menu.add(CONTEXT_HEIGHT)).cast::<i32>().read(),
                        top,
                    );
                }
                {
                    ffi::graphics_set_scissor_rect(
                        graphics,
                        x.wrapping_add(if !menu.is_null() {
                            *menu.add(CONTEXT_X).cast::<i32>()
                        } else {
                            0i32
                        }),
                        y.wrapping_add(if !menu.is_null() {
                            *menu.add(CONTEXT_Y).cast::<i32>()
                        } else {
                            0i32
                        }),
                        crate::math::scalar::maximum::<i32>(0i32, right.wrapping_sub(x)),
                        crate::math::scalar::maximum::<i32>(0i32, top.wrapping_sub(y)),
                    );
                }
                ffi::graphics_set_scissor_test(graphics, true);
            } else {
                // Unclipped artwork must not inherit the preceding text's clip or
                // a scissor left enabled by the scene/lobby. Personal menus still
                // clip all artwork to their own viewport through the branch above.
                ffi::graphics_set_scissor_test(graphics, false);
            }
            'choice_2: {
                match *renderable.add(IMUI_RENDERABLE_TYPE).cast::<u32>() as i32 {
                    key if key == (IMIU_RIMAGE as i32) => {
                        {
                            // Cast this to an image
                            let image: Ptr = renderable;
                            // If we don't have a valid texture or we're completely transparent, skip this
                            if !ffi::imui_image_is_valid(image)
                                || (*(image
                                    .add(IMUI_RENDERABLE_COLOR)
                                    .wrapping_offset((3i32 as isize).wrapping_mul(4)))
                                .cast::<f32>()
                                    <= 0.0f32)
                            {
                                break 'choice_2;
                            }
                            // Get our texture dimensions
                            let mut width: f32 = *(image
                                .add(IMUI_IMAGE_TEXTURE_SIZE)
                                .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                            .cast::<f32>();
                            let mut height: f32 = *(image
                                .add(IMUI_IMAGE_TEXTURE_SIZE)
                                .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                            .cast::<f32>();
                            // Image need to be scaled up to compensate for texture reduction
                            width = ffi::textures_get_reduced_width(
                                textures,
                                image.add(IMUI_IMAGE_TEXTURE_REF),
                            ) as f32;
                            height = ffi::textures_get_reduced_height(
                                textures,
                                image.add(IMUI_IMAGE_TEXTURE_REF),
                            ) as f32;
                            // Image use non-premultiplied alpha
                            ffi::graphics_set_blend_func(graphics, 770i32, 771i32);
                            // Bind the texture
                            ffi::textures_bind_texture(textures, image.add(IMUI_IMAGE_TEXTURE_REF));
                            // This draw's sampling (sharper, clamped), by a sampler (the texture keeps its own)
                            let image_sampler_storage = std::pin::pin!(Storage::<36>::new(None));
                            let image_sampler = {
                                let tmp_21 =
                                    std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                                image_sampler_storage.create(|dst| {
                                    ffi::textures_get_sampler_state(
                                        dst,
                                        textures,
                                        tmp_21.create(|dst| {
                                            ffi::texture_asset_get_texture_ref(
                                                dst,
                                                ffi::asset_ref_get(
                                                    image.add(IMUI_IMAGE_TEXTURE_REF),
                                                ),
                                            );
                                        }),
                                    );
                                })
                            };
                            *image_sampler.add(SAMPLER_STATE_LOD_BIAS).cast::<f32>() = -1.0f32;
                            *image_sampler.add(SAMPLER_STATE_WRAP_S).cast::<i32>() = 33071i32;
                            *image_sampler.add(SAMPLER_STATE_WRAP_T).cast::<i32>() = 33071i32;
                            ffi::textures_bind_sampler(textures, 0i32, image_sampler);
                            // Inform the shader of the color
                            ffi::shaders_set_uniform_vec4(
                                ffi::shaders_instance(),
                                color_id,
                                image.add(IMUI_RENDERABLE_COLOR),
                            );
                            // Now we get to build some triangles and attach some texture coordinates
                            let to_storage = std::pin::pin!(Storage::<8>::new(None));
                            let to = to_storage.create(|dst| {
                                (view::Components::<2>([
                                    (*(image
                                        .add(IMUI_IMAGE_TEXTURE_OFFSET)
                                        .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                    .cast::<f32>()
                                        / width),
                                    ((height
                                        - (*(image
                                            .add(IMUI_IMAGE_TEXTURE_OFFSET)
                                            .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                        .cast::<f32>()
                                            + *(image
                                                .add(IMUI_IMAGE_TEXTURE_SOURCE_SIZE)
                                                .wrapping_offset(
                                                    (1i32 as isize).wrapping_mul(4),
                                                ))
                                            .cast::<f32>()))
                                        / height),
                                ]))
                                .store(dst);
                            });
                            let tss_storage = std::pin::pin!(Storage::<8>::new(None));
                            let tss = tss_storage.create(|dst| {
                                (view::Components::<2>([
                                    (*(image
                                        .add(IMUI_IMAGE_TEXTURE_SOURCE_SIZE)
                                        .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                    .cast::<f32>()
                                        / width),
                                    (*(image
                                        .add(IMUI_IMAGE_TEXTURE_SOURCE_SIZE)
                                        .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                    .cast::<f32>()
                                        / height),
                                ]))
                                .store(dst);
                            });
                            let rs_storage = std::pin::pin!(Storage::<8>::new(None));
                            let rs = rs_storage.create(|dst| {
                                copy_bytes(image.add(IMUI_IMAGE_RENDER_SIZE), dst, 8);
                            });
                            let data_storage = std::pin::pin!(Storage::<64>::new(None));
                            let data = data_storage.create(|dst| {
                                {
                                    zero_bytes(dst, 64);
                                    *dst.add(0).cast::<f32>() = *(to
                                        .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                    .cast::<f32>();
                                    *dst.add(4).cast::<f32>() = *(to
                                        .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                    .cast::<f32>();
                                    *dst.add(8).cast::<f32>() = 0.0f64 as f32;
                                    *dst.add(12).cast::<f32>() = 0.0f64 as f32;
                                    *dst.add(16).cast::<f32>() = *(to
                                        .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                    .cast::<f32>()
                                        + *(tss.wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                            .cast::<f32>();
                                    *dst.add(20).cast::<f32>() = *(to
                                        .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                    .cast::<f32>();
                                    *dst.add(24).cast::<f32>() = 1.0f64 as f32;
                                    *dst.add(28).cast::<f32>() = 0.0f64 as f32;
                                    *dst.add(32).cast::<f32>() = *(to
                                        .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                    .cast::<f32>()
                                        + *(tss.wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                            .cast::<f32>();
                                    *dst.add(36).cast::<f32>() = *(to
                                        .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                    .cast::<f32>()
                                        + *(tss.wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                            .cast::<f32>();
                                    *dst.add(40).cast::<f32>() = 1.0f64 as f32;
                                    *dst.add(44).cast::<f32>() = 1.0f64 as f32;
                                    *dst.add(48).cast::<f32>() = *(to
                                        .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                    .cast::<f32>();
                                    *dst.add(52).cast::<f32>() = *(to
                                        .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                    .cast::<f32>()
                                        + *(tss.wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                            .cast::<f32>();
                                    *dst.add(56).cast::<f32>() = 0.0f64 as f32;
                                    *dst.add(60).cast::<f32>() = 1.0f64 as f32;
                                };
                            });
                            static ONCE_INDICES: OnceValue<24> = OnceValue::new(None);
                            let indices = ONCE_INDICES.get(|dst| {
                                {
                                    zero_bytes(dst, 24);
                                    *dst.add(0).cast::<u32>() = 0i32 as u32;
                                    *dst.add(4).cast::<u32>() = 1i32 as u32;
                                    *dst.add(8).cast::<u32>() = 2i32 as u32;
                                    *dst.add(12).cast::<u32>() = 0i32 as u32;
                                    *dst.add(16).cast::<u32>() = 2i32 as u32;
                                    *dst.add(20).cast::<u32>() = 3i32 as u32;
                                };
                            });
                            // Set up the model matrix
                            let model_mat_storage = std::pin::pin!(Storage::<64>::new(None));
                            let model_mat = model_mat_storage.create(|dst| {
                                ffi::init_tmat4x4(dst);
                            });
                            {
                                let tmp_22 = std::pin::pin!(Storage::<4>::new(None));
                                let tmp_23 = std::pin::pin!(Storage::<4>::new(None));
                                let tmp_24 = std::pin::pin!(Storage::<12>::new(None));
                                let tmp_25 = std::pin::pin!(Storage::<64>::new(None));
                                ffi::tmat4x4_assign(
                                    model_mat,
                                    tmp_25.create(|dst| {
                                        ffi::glm_translate(
                                            dst,
                                            model_mat,
                                            tmp_24.create(|dst| {
                                                ffi::init_tvec3(
                                                    dst,
                                                    image.add(IMUI_RENDERABLE_POS).wrapping_offset(
                                                        (0i32 as isize).wrapping_mul(4),
                                                    ),
                                                    tmp_22.put(
                                                        win_height
                                                            - (*(image
                                                                .add(IMUI_RENDERABLE_POS)
                                                                .wrapping_offset(
                                                                    (1i32 as isize).wrapping_mul(4),
                                                                ))
                                                            .cast::<f32>()
                                                                + *(rs.wrapping_offset(
                                                                    (1i32 as isize).wrapping_mul(4),
                                                                ))
                                                                .cast::<f32>()),
                                                    ),
                                                    tmp_23.put(0.0f32),
                                                );
                                            }),
                                        );
                                    }),
                                );
                            }
                            {
                                let tmp_26 = std::pin::pin!(Storage::<4>::new(None));
                                let tmp_27 = std::pin::pin!(Storage::<4>::new(None));
                                let tmp_28 = std::pin::pin!(Storage::<4>::new(None));
                                let tmp_29 = std::pin::pin!(Storage::<12>::new(None));
                                let tmp_30 = std::pin::pin!(Storage::<64>::new(None));
                                ffi::tmat4x4_assign(
                                    model_mat,
                                    tmp_30.create(|dst| {
                                        ffi::glm_translate(
                                            dst,
                                            model_mat,
                                            tmp_29.create(|dst| {
                                                ffi::init_tvec3(
                                                    dst,
                                                    tmp_26.put(
                                                        0.5f32
                                                            * *(image
                                                                .add(IMUI_IMAGE_RENDER_SIZE)
                                                                .wrapping_offset(
                                                                    (0i32 as isize).wrapping_mul(4),
                                                                ))
                                                            .cast::<f32>(),
                                                    ),
                                                    tmp_27.put(
                                                        0.5f32
                                                            * *(image
                                                                .add(IMUI_IMAGE_RENDER_SIZE)
                                                                .wrapping_offset(
                                                                    (1i32 as isize).wrapping_mul(4),
                                                                ))
                                                            .cast::<f32>(),
                                                    ),
                                                    tmp_28.put(0.0f32),
                                                );
                                            }),
                                        );
                                    }),
                                );
                            }
                            {
                                let tmp_31 = std::pin::pin!(Storage::<4>::new(None));
                                let tmp_32 = std::pin::pin!(Storage::<4>::new(None));
                                let tmp_33 = std::pin::pin!(Storage::<4>::new(None));
                                let tmp_34 = std::pin::pin!(Storage::<12>::new(None));
                                let tmp_35 = std::pin::pin!(Storage::<64>::new(None));
                                ffi::tmat4x4_assign(
                                    model_mat,
                                    tmp_35.create(|dst| {
                                        ffi::glm_rotate(
                                            dst,
                                            model_mat,
                                            image.add(IMUI_RENDERABLE_ROTATION),
                                            tmp_34.create(|dst| {
                                                ffi::init_tvec3(
                                                    dst,
                                                    tmp_31.put(0.0f32),
                                                    tmp_32.put(0.0f32),
                                                    tmp_33.put(1.0f32),
                                                );
                                            }),
                                        );
                                    }),
                                );
                            }
                            {
                                let tmp_36 = std::pin::pin!(Storage::<4>::new(None));
                                let tmp_37 = std::pin::pin!(Storage::<4>::new(None));
                                let tmp_38 = std::pin::pin!(Storage::<4>::new(None));
                                let tmp_39 = std::pin::pin!(Storage::<12>::new(None));
                                let tmp_40 = std::pin::pin!(Storage::<64>::new(None));
                                ffi::tmat4x4_assign(
                                    model_mat,
                                    tmp_40.create(|dst| {
                                        ffi::glm_translate(
                                            dst,
                                            model_mat,
                                            tmp_39.create(|dst| {
                                                ffi::init_tvec3(
                                                    dst,
                                                    tmp_36.put(
                                                        -0.5f32
                                                            * *(image
                                                                .add(IMUI_IMAGE_RENDER_SIZE)
                                                                .wrapping_offset(
                                                                    (0i32 as isize).wrapping_mul(4),
                                                                ))
                                                            .cast::<f32>(),
                                                    ),
                                                    tmp_37.put(
                                                        -0.5f32
                                                            * *(image
                                                                .add(IMUI_IMAGE_RENDER_SIZE)
                                                                .wrapping_offset(
                                                                    (1i32 as isize).wrapping_mul(4),
                                                                ))
                                                            .cast::<f32>(),
                                                    ),
                                                    tmp_38.put(0.0f32),
                                                );
                                            }),
                                        );
                                    }),
                                );
                            }
                            {
                                let tmp_41 = std::pin::pin!(Storage::<4>::new(None));
                                let tmp_42 = std::pin::pin!(Storage::<12>::new(None));
                                let tmp_43 = std::pin::pin!(Storage::<64>::new(None));
                                ffi::tmat4x4_assign(
                                    model_mat,
                                    tmp_43.create(|dst| {
                                        ffi::glm_scale(
                                            dst,
                                            model_mat,
                                            tmp_42.create(|dst| {
                                                ffi::init_tvec3(
                                                    dst,
                                                    image
                                                        .add(IMUI_IMAGE_RENDER_SIZE)
                                                        .wrapping_offset(
                                                            (0i32 as isize).wrapping_mul(4),
                                                        ),
                                                    image
                                                        .add(IMUI_IMAGE_RENDER_SIZE)
                                                        .wrapping_offset(
                                                            (1i32 as isize).wrapping_mul(4),
                                                        ),
                                                    tmp_41.put(1.0f32),
                                                );
                                            }),
                                        );
                                    }),
                                );
                            }
                            let mvp_mat_storage = std::pin::pin!(Storage::<64>::new(None));
                            let mvp_mat = mvp_mat_storage.create(|dst| {
                                ffi::glm_detail_star(dst, proj_mat, model_mat);
                            });
                            ffi::shaders_set_uniform_mat4(
                                ffi::shaders_instance(),
                                mvp_mat_id,
                                mvp_mat,
                            );
                            if !(ffi::vbo_container_valid(ffi::reference_counter_get(
                                this.add(IMUI_CONTEXT_IMAGE_INDEX_VBO),
                            ))) {
                                ffi::vbo_container_fill(
                                    ffi::reference_counter_get(
                                        this.add(IMUI_CONTEXT_IMAGE_INDEX_VBO),
                                    ),
                                    ((K_VBO_ELEMENT as i32) | (K_VBO_STATIC as i32)) as i8,
                                    24u64 as u32,
                                    indices,
                                );
                            }
                            ffi::vbo_ring_container_fill(
                                ffi::reference_counter_get_2(this.add(IMUI_CONTEXT_IMAGE_DATA_VBO)),
                                64u64 as u32,
                                data,
                            );
                            // Overgrowth Online (GL 4.6 stage 2.4): tex coord then position, interleaved
                            static ONCE_LAYOUT: OnceValue<96> =
                                OnceValue::new(Some(ffi::drop_vertex_layout));
                            let layout = ONCE_LAYOUT.get(|dst| {
                                ffi::init_vertex_layout(dst);
                            });
                            if ffi::vertex_layout_count(layout) == 0i32 {
                                ffi::vertex_layout_add(
                                    layout,
                                    c_text(c"vert_coord"),
                                    0i32 as u32,
                                    2i32,
                                    5126i32 as u32,
                                    0i32 as u8,
                                    (2i32 as u64).wrapping_mul(4u64) as u32,
                                );
                                ffi::vertex_layout_add_2(
                                    layout,
                                    c_text(c"tex_coord"),
                                    0i32 as u32,
                                    2i32,
                                );
                            }
                            {
                                let buffers_storage = std::pin::pin!(Storage::<8>::new(None));
                                let buffers = buffers_storage.create(|dst| {
                                    {
                                        zero_bytes(dst, 8);
                                        *dst.add(0).cast::<u32>() = ffi::vbo_ring_container_id(
                                            ffi::reference_counter_get_2(
                                                this.add(IMUI_CONTEXT_IMAGE_DATA_VBO),
                                            ),
                                        );
                                        *dst.add(4).cast::<u32>() = ffi::vbo_ring_container_id(
                                            ffi::reference_counter_get_2(
                                                this.add(IMUI_CONTEXT_IMAGE_DATA_VBO),
                                            ),
                                        );
                                    };
                                });
                                let offsets_storage = std::pin::pin!(Storage::<16>::new(None));
                                let offsets = offsets_storage.create(|dst| {
                                    {
                                        zero_bytes(dst, 16);
                                        *dst.add(0).cast::<i64>() = ffi::vbo_ring_container_offset(
                                            ffi::reference_counter_get_2(
                                                this.add(IMUI_CONTEXT_IMAGE_DATA_VBO),
                                            ),
                                        )
                                            as i64;
                                        *dst.add(8).cast::<i64>() = ffi::vbo_ring_container_offset(
                                            ffi::reference_counter_get_2(
                                                this.add(IMUI_CONTEXT_IMAGE_DATA_VBO),
                                            ),
                                        )
                                            as i64;
                                    };
                                });
                                let strides_storage = std::pin::pin!(Storage::<8>::new(None));
                                let strides = strides_storage.create(|dst| {
                                    {
                                        zero_bytes(dst, 8);
                                        *dst.add(0).cast::<i32>() =
                                            (4i32 as u64).wrapping_mul(4u64) as i32;
                                        *dst.add(4).cast::<i32>() =
                                            (4i32 as u64).wrapping_mul(4u64) as i32;
                                    };
                                });
                                ffi::graphics_begin_vertex_layout(
                                    graphics,
                                    layout,
                                    shader_id,
                                    if ffi::vbo_ring_container_valid(ffi::reference_counter_get_2(
                                        this.add(IMUI_CONTEXT_IMAGE_DATA_VBO),
                                    )) {
                                        3u32
                                    } else {
                                        0u32
                                    },
                                    buffers,
                                    offsets,
                                    strides,
                                    ffi::vbo_container_id(ffi::reference_counter_get(
                                        this.add(IMUI_CONTEXT_IMAGE_INDEX_VBO),
                                    )),
                                );
                            }
                            ffi::graphics_draw_elements(
                                graphics,
                                4i32 as u32,
                                6i32 as u32,
                                5125i32 as u32,
                                ffi::vbo_container_offset(ffi::reference_counter_get(
                                    this.add(IMUI_CONTEXT_IMAGE_INDEX_VBO),
                                )) as Ptr,
                            );
                            ffi::graphics_end_vertex_layout(graphics);
                        }
                    }
                    key if key == (IMIU_RTEXT as i32) => {
                        {
                            // Storage for character mapping in the texture atlas
                            let mut num_characters: u32 = 0i32 as u32;
                            let indices_2_storage = std::pin::pin!(Storage::<24576>::new(None));
                            let indices_2 = indices_2_storage.zeroed();
                            let mut verts_storage = Box::pin(Storage::<65536>::new(None));
                            let verts_storage = verts_storage.as_mut();
                            let verts = verts_storage.zeroed();
                            // Cast this to a text object
                            let text: Ptr = renderable;
                            // Make sure there's anything to do
                            if ((*text.add(IMUI_TEXT_OWNER).cast::<Ptr>() == NULL)
                                || ffi::std_equal(text.add(IMUI_TEXT_TEXT), c_text(c"")))
                                || ffi::std_equal(text.add(IMUI_TEXT_FONT_NAME), c_text(c""))
                            {
                                break 'choice_2;
                            }
                            // Make sure we have our text atlas
                            let atlas: Ptr = {
                                let tmp_44 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::imui_context_get_text_atlas(
                                    this,
                                    tmp_44.create(|dst| {
                                        ffi::init_basic_string(dst, text.add(IMUI_TEXT_FONT_NAME));
                                    }),
                                    *text.add(IMUI_TEXT_SIZE).cast::<i32>(),
                                    *text.add(IMUI_TEXT_FONT_FLAGS).cast::<i32>(),
                                )
                            };
                            if atlas == NULL {
                                let error_message_storage = std::pin::pin!(Storage::<32>::new(
                                    Some(ffi::drop_basic_string)
                                ));
                                let error_message = error_message_storage.create(|dst| {
                                    ffi::std_add(
                                        dst,
                                        c_text(c"Unable to find font "),
                                        text.add(IMUI_TEXT_FONT_NAME),
                                    );
                                });
                                ffi::display_error(
                                    c_text(c"Error"),
                                    view::characters(error_message).first,
                                );
                                break 'choice_2;
                            }
                            // Now that we're sure everything is ok, we can finally figure out how big our text is
                            let dimensions_storage = std::pin::pin!(Storage::<8>::new(None));
                            let _dimensions = dimensions_storage.create(|dst| {
                                (view::Components::<2>([
                                    0i32 as f32,
                                    *atlas.add(TEXT_ATLAS_PIXEL_HEIGHT).cast::<i32>() as f32,
                                ]))
                                .store(dst);
                            });
                            // Get our singleton
                            let font_renderer: Ptr = ffi::font_renderer_instance();
                            let mut last_c: i32 = 1i32.wrapping_neg();
                            let _length: i32 =
                                view::characters(text.add(IMUI_TEXT_TEXT)).len() as i32;
                            let line_height: i32 =
                                ffi::font_renderer_get_font_info(font_renderer, 0i32, INFO_HEIGHT)
                                    .wrapping_div(64i32);
                            let ascender_height: i32 = ffi::font_renderer_get_font_info(
                                font_renderer,
                                0i32,
                                INFO_ASCENDER,
                            )
                            .wrapping_div(64i32);
                            let ascender_size: f32 = ((i32::wrapping_abs(ascender_height) as f32)
                                / (i32::wrapping_abs(line_height) as f32))
                                * (*text.add(IMUI_TEXT_SIZE).cast::<i32>() as f32);
                            // Since we have the size already caclulated we can center text on the origin
                            // (for rotational purposes)
                            let start_x: f32 = ((-1.0f64
                                * (*(text
                                    .add(IMUI_TEXT_DIMENSIONS)
                                    .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                .cast::<f32>() as f64))
                                / 2.0f64) as f32;
                            let current_pos_storage = std::pin::pin!(Storage::<8>::new(None));
                            let current_pos = current_pos_storage.create(|dst| {
                                (view::Components::<2>([
                                    start_x,
                                    ((*(text
                                        .add(IMUI_TEXT_DIMENSIONS)
                                        .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                    .cast::<f32>()
                                        / 2.0f32)
                                        - ascender_size),
                                ]))
                                .store(dst);
                            });
                            let utf32_string_storage =
                                std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
                            let utf32_string = utf32_string_storage.create(|dst| {
                                ffi::init_vector(dst);
                            });
                            {
                                let tmp_45 = std::pin::pin!(Storage::<8>::new(None));
                                let tmp_46 = std::pin::pin!(Storage::<8>::new(None));
                                {
                                    let begin = *(tmp_45.create(|dst| {
                                        view::set_pointer(
                                            dst,
                                            view::characters(text.add(IMUI_TEXT_TEXT)).first,
                                        );
                                    }))
                                    .cast::<Ptr>();
                                    let end = *(tmp_46.create(|dst| {
                                        view::set_pointer(
                                            dst,
                                            view::characters(text.add(IMUI_TEXT_TEXT)).last,
                                        );
                                    }))
                                    .cast::<Ptr>();
                                    if !begin.is_null() && begin < end {
                                        let bytes = std::slice::from_raw_parts(
                                            begin,
                                            (end as usize).saturating_sub(begin as usize),
                                        );
                                        let valid = match std::str::from_utf8(bytes) {
                                            Ok(value) => value,
                                            Err(error) => {
                                                eprintln!(
                                                    "UI text truncated at invalid UTF-8 byte {}",
                                                    error.valid_up_to()
                                                );
                                                std::str::from_utf8_unchecked(
                                                    &bytes[..error.valid_up_to()],
                                                )
                                            }
                                        };
                                        let chars: Vec<u32> =
                                            valid.chars().map(u32::from).collect();
                                        ffi::text_scalars(
                                            utf32_string,
                                            chars.as_ptr().cast_mut().cast(),
                                            chars.len() as u64,
                                        );
                                    }
                                }
                            }
                            {
                                let mut i: u32 = 0i32 as u32;
                                while ((i as u64) < view::elements::<4>(utf32_string).len())
                                    && (i < 1024u32)
                                {
                                    {
                                        if num_characters < 1024u32 {
                                            let c: u32 = *(view::elements::<4>(utf32_string)
                                                .get(i as u64))
                                            .cast::<u32>();
                                            if c == (10i8 as u32) {
                                                {
                                                    let place = current_pos.wrapping_offset(
                                                        (1i32 as isize).wrapping_mul(4),
                                                    );
                                                    *place.cast::<f32>() = *place.cast::<f32>()
                                                        + (*atlas
                                                            .add(TEXT_ATLAS_PIXEL_HEIGHT)
                                                            .cast::<i32>()
                                                            as f32);
                                                };
                                                *(current_pos.wrapping_offset(
                                                    (0i32 as isize).wrapping_mul(4),
                                                ))
                                                .cast::<f32>() = start_x;
                                            }
                                            let character_storage =
                                                std::pin::pin!(Storage::<8>::new(None));
                                            let character = character_storage.create(|dst| {
                                                ffi::init_normal_iterator(dst);
                                            });
                                            {
                                                {
                                                    let tmp_47 =
                                                        std::pin::pin!(Storage::<8>::new(None));
                                                    ffi::normal_iterator_assign(
                                                        character,
                                                        tmp_47.create(|dst| {
                                                            view::set_pointer(
                                                                dst,
                                                                view::elements::<36>(
                                                                    atlas.add(TEXT_ATLAS_ALPHABET),
                                                                )
                                                                .first,
                                                            );
                                                        }),
                                                    );
                                                }
                                                'cycle_4: while {
                                                    let tmp_49 =
                                                        std::pin::pin!(Storage::<8>::new(None));
                                                    view::cursor(character)
                                                        != view::cursor(tmp_49.create(|dst| {
                                                            view::set_pointer(
                                                                dst,
                                                                view::elements::<36>(
                                                                    atlas.add(TEXT_ATLAS_ALPHABET),
                                                                )
                                                                .last,
                                                            );
                                                        }))
                                                } {
                                                    {
                                                        if *view::cursor(character)
                                                            .add(CHARACTER_INFO_CODEPOINT)
                                                            .cast::<u32>()
                                                            == c
                                                        {
                                                            break 'cycle_4;
                                                        }
                                                    }
                                                    {
                                                        let tmp_48 =
                                                            std::pin::pin!(Storage::<8>::new(None));
                                                        tmp_48.create(|dst| {
                                                            ffi::normal_iterator_next(
                                                                dst, character, 0i32,
                                                            );
                                                        });
                                                    }
                                                }
                                            }
                                            if {
                                                let tmp_50 =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                view::cursor(character)
                                                    != view::cursor(tmp_50.create(|dst| {
                                                        view::set_pointer(
                                                            dst,
                                                            view::elements::<36>(
                                                                atlas.add(TEXT_ATLAS_ALPHABET),
                                                            )
                                                            .last,
                                                        );
                                                    }))
                                            } {
                                                let mut kerning_x: i32 = 0i32;
                                                if last_c != 1i32.wrapping_neg() {
                                                    let vec_storage =
                                                        std::pin::pin!(Storage::<16>::new(None));
                                                    let vec = vec_storage.create(|dst| {
                                                        zero_bytes(dst, 16);
                                                    });
                                                    ffi::font_renderer_get_kerning(
                                                        font_renderer,
                                                        0i32,
                                                        last_c as i8,
                                                        c as i8,
                                                        vec,
                                                    );
                                                    kerning_x =
                                                        (*vec.add(FT_VECTOR_X).cast::<i64>())
                                                            .wrapping_div(64i32 as i64)
                                                            as i32;
                                                }
                                                {
                                                    let place = current_pos.wrapping_offset(
                                                        (0i32 as isize).wrapping_mul(4),
                                                    );
                                                    *place.cast::<f32>() =
                                                        *place.cast::<f32>() + (kerning_x as f32);
                                                };
                                                let mut vert_index: i32 = (num_characters
                                                    .wrapping_mul(4i32 as u32))
                                                .wrapping_mul(4i32 as u32)
                                                    as i32;
                                                *(array_element::<4>(verts, {
                                                    let previous = vert_index;
                                                    vert_index = vert_index.wrapping_add(1i32);
                                                    previous
                                                }
                                                    as isize))
                                                .cast::<f32>() = *(current_pos.wrapping_offset(
                                                    (0i32 as isize).wrapping_mul(4),
                                                ))
                                                .cast::<f32>()
                                                    + (*view::cursor(character)
                                                        .add(CHARACTER_INFO_BEARING)
                                                        .cast::<i32>()
                                                        as f32);
                                                *(array_element::<4>(verts, {
                                                    let previous = vert_index;
                                                    vert_index = vert_index.wrapping_add(1i32);
                                                    previous
                                                }
                                                    as isize))
                                                .cast::<f32>() = *(current_pos.wrapping_offset(
                                                    (1i32 as isize).wrapping_mul(4),
                                                ))
                                                .cast::<f32>()
                                                    + (*view::cursor(character)
                                                        .add(CHARACTER_INFO_BEARING)
                                                        .wrapping_add(4)
                                                        .cast::<i32>()
                                                        as f32);
                                                *(array_element::<4>(verts, {
                                                    let previous = vert_index;
                                                    vert_index = vert_index.wrapping_add(1i32);
                                                    previous
                                                }
                                                    as isize))
                                                .cast::<f32>() = (*view::cursor(character)
                                                    .add(CHARACTER_INFO_POS)
                                                    .cast::<i32>()
                                                    as f32)
                                                    / (*atlas
                                                        .add(TEXT_ATLAS_ATLAS_DIMS)
                                                        .cast::<i32>()
                                                        as f32);
                                                *(array_element::<4>(verts, {
                                                    let previous = vert_index;
                                                    vert_index = vert_index.wrapping_add(1i32);
                                                    previous
                                                }
                                                    as isize))
                                                .cast::<f32>() = 1.0f32
                                                    - ((*view::cursor(character)
                                                        .add(CHARACTER_INFO_POS)
                                                        .wrapping_add(4)
                                                        .cast::<i32>()
                                                        as f32)
                                                        / (*atlas
                                                            .add(TEXT_ATLAS_ATLAS_DIMS)
                                                            .wrapping_add(4)
                                                            .cast::<i32>()
                                                            as f32));
                                                *(array_element::<4>(verts, {
                                                    let previous = vert_index;
                                                    vert_index = vert_index.wrapping_add(1i32);
                                                    previous
                                                }
                                                    as isize))
                                                .cast::<f32>() = (*(current_pos.wrapping_offset(
                                                    (0i32 as isize).wrapping_mul(4),
                                                ))
                                                .cast::<f32>()
                                                    + (*view::cursor(character)
                                                        .add(CHARACTER_INFO_WIDTH)
                                                        .cast::<i32>()
                                                        as f32))
                                                    + (*view::cursor(character)
                                                        .add(CHARACTER_INFO_BEARING)
                                                        .cast::<i32>()
                                                        as f32);
                                                *(array_element::<4>(verts, {
                                                    let previous = vert_index;
                                                    vert_index = vert_index.wrapping_add(1i32);
                                                    previous
                                                }
                                                    as isize))
                                                .cast::<f32>() = *(current_pos.wrapping_offset(
                                                    (1i32 as isize).wrapping_mul(4),
                                                ))
                                                .cast::<f32>()
                                                    + (*view::cursor(character)
                                                        .add(CHARACTER_INFO_BEARING)
                                                        .wrapping_add(4)
                                                        .cast::<i32>()
                                                        as f32);
                                                *(array_element::<4>(verts, {
                                                    let previous = vert_index;
                                                    vert_index = vert_index.wrapping_add(1i32);
                                                    previous
                                                }
                                                    as isize))
                                                .cast::<f32>() = ((*view::cursor(character)
                                                    .add(CHARACTER_INFO_POS)
                                                    .cast::<i32>())
                                                .wrapping_add(
                                                    *view::cursor(character)
                                                        .add(CHARACTER_INFO_WIDTH)
                                                        .cast::<i32>(),
                                                )
                                                    as f32)
                                                    / (*atlas
                                                        .add(TEXT_ATLAS_ATLAS_DIMS)
                                                        .cast::<i32>()
                                                        as f32);
                                                *(array_element::<4>(verts, {
                                                    let previous = vert_index;
                                                    vert_index = vert_index.wrapping_add(1i32);
                                                    previous
                                                }
                                                    as isize))
                                                .cast::<f32>() = 1.0f32
                                                    - ((*view::cursor(character)
                                                        .add(CHARACTER_INFO_POS)
                                                        .wrapping_add(4)
                                                        .cast::<i32>()
                                                        as f32)
                                                        / (*atlas
                                                            .add(TEXT_ATLAS_ATLAS_DIMS)
                                                            .wrapping_add(4)
                                                            .cast::<i32>()
                                                            as f32));
                                                *(array_element::<4>(verts, {
                                                    let previous = vert_index;
                                                    vert_index = vert_index.wrapping_add(1i32);
                                                    previous
                                                }
                                                    as isize))
                                                .cast::<f32>() = (*(current_pos.wrapping_offset(
                                                    (0i32 as isize).wrapping_mul(4),
                                                ))
                                                .cast::<f32>()
                                                    + (*view::cursor(character)
                                                        .add(CHARACTER_INFO_WIDTH)
                                                        .cast::<i32>()
                                                        as f32))
                                                    + (*view::cursor(character)
                                                        .add(CHARACTER_INFO_BEARING)
                                                        .cast::<i32>()
                                                        as f32);
                                                *(array_element::<4>(verts, {
                                                    let previous = vert_index;
                                                    vert_index = vert_index.wrapping_add(1i32);
                                                    previous
                                                }
                                                    as isize))
                                                .cast::<f32>() = *(current_pos.wrapping_offset(
                                                    (1i32 as isize).wrapping_mul(4),
                                                ))
                                                .cast::<f32>()
                                                    - ((*view::cursor(character)
                                                        .add(CHARACTER_INFO_HEIGHT)
                                                        .cast::<i32>())
                                                    .wrapping_sub(
                                                        *view::cursor(character)
                                                            .add(CHARACTER_INFO_BEARING)
                                                            .wrapping_add(4)
                                                            .cast::<i32>(),
                                                    )
                                                        as f32);
                                                *(array_element::<4>(verts, {
                                                    let previous = vert_index;
                                                    vert_index = vert_index.wrapping_add(1i32);
                                                    previous
                                                }
                                                    as isize))
                                                .cast::<f32>() = ((*view::cursor(character)
                                                    .add(CHARACTER_INFO_POS)
                                                    .cast::<i32>())
                                                .wrapping_add(
                                                    *view::cursor(character)
                                                        .add(CHARACTER_INFO_WIDTH)
                                                        .cast::<i32>(),
                                                )
                                                    as f32)
                                                    / (*atlas
                                                        .add(TEXT_ATLAS_ATLAS_DIMS)
                                                        .cast::<i32>()
                                                        as f32);
                                                *(array_element::<4>(verts, {
                                                    let previous = vert_index;
                                                    vert_index = vert_index.wrapping_add(1i32);
                                                    previous
                                                }
                                                    as isize))
                                                .cast::<f32>() = 1.0f32
                                                    - (((*view::cursor(character)
                                                        .add(CHARACTER_INFO_POS)
                                                        .wrapping_add(4)
                                                        .cast::<i32>())
                                                    .wrapping_add(
                                                        *view::cursor(character)
                                                            .add(CHARACTER_INFO_HEIGHT)
                                                            .cast::<i32>(),
                                                    )
                                                        as f32)
                                                        / (*atlas
                                                            .add(TEXT_ATLAS_ATLAS_DIMS)
                                                            .wrapping_add(4)
                                                            .cast::<i32>()
                                                            as f32));
                                                *(array_element::<4>(verts, {
                                                    let previous = vert_index;
                                                    vert_index = vert_index.wrapping_add(1i32);
                                                    previous
                                                }
                                                    as isize))
                                                .cast::<f32>() = *(current_pos.wrapping_offset(
                                                    (0i32 as isize).wrapping_mul(4),
                                                ))
                                                .cast::<f32>()
                                                    + (*view::cursor(character)
                                                        .add(CHARACTER_INFO_BEARING)
                                                        .cast::<i32>()
                                                        as f32);
                                                *(array_element::<4>(verts, {
                                                    let previous = vert_index;
                                                    vert_index = vert_index.wrapping_add(1i32);
                                                    previous
                                                }
                                                    as isize))
                                                .cast::<f32>() = *(current_pos.wrapping_offset(
                                                    (1i32 as isize).wrapping_mul(4),
                                                ))
                                                .cast::<f32>()
                                                    - ((*view::cursor(character)
                                                        .add(CHARACTER_INFO_HEIGHT)
                                                        .cast::<i32>())
                                                    .wrapping_sub(
                                                        *view::cursor(character)
                                                            .add(CHARACTER_INFO_BEARING)
                                                            .wrapping_add(4)
                                                            .cast::<i32>(),
                                                    )
                                                        as f32);
                                                *(array_element::<4>(verts, {
                                                    let previous = vert_index;
                                                    vert_index = vert_index.wrapping_add(1i32);
                                                    previous
                                                }
                                                    as isize))
                                                .cast::<f32>() = (*view::cursor(character)
                                                    .add(CHARACTER_INFO_POS)
                                                    .cast::<i32>()
                                                    as f32)
                                                    / (*atlas
                                                        .add(TEXT_ATLAS_ATLAS_DIMS)
                                                        .cast::<i32>()
                                                        as f32);
                                                *(array_element::<4>(verts, {
                                                    let previous = vert_index;
                                                    vert_index = vert_index.wrapping_add(1i32);
                                                    previous
                                                }
                                                    as isize))
                                                .cast::<f32>() = 1.0f32
                                                    - (((*view::cursor(character)
                                                        .add(CHARACTER_INFO_POS)
                                                        .wrapping_add(4)
                                                        .cast::<i32>())
                                                    .wrapping_add(
                                                        *view::cursor(character)
                                                            .add(CHARACTER_INFO_HEIGHT)
                                                            .cast::<i32>(),
                                                    )
                                                        as f32)
                                                        / (*atlas
                                                            .add(TEXT_ATLAS_ATLAS_DIMS)
                                                            .wrapping_add(4)
                                                            .cast::<i32>()
                                                            as f32));
                                                let mut indices_index: u32 =
                                                    num_characters.wrapping_mul(6i32 as u32);
                                                let vert_start: u32 =
                                                    num_characters.wrapping_mul(4i32 as u32);
                                                *(array_element::<4>(indices_2, {
                                                    let previous = indices_index;
                                                    indices_index =
                                                        indices_index.wrapping_add(1u32);
                                                    previous
                                                }
                                                    as isize))
                                                .cast::<u32>() =
                                                    vert_start.wrapping_add(0i32 as u32);
                                                *(array_element::<4>(indices_2, {
                                                    let previous = indices_index;
                                                    indices_index =
                                                        indices_index.wrapping_add(1u32);
                                                    previous
                                                }
                                                    as isize))
                                                .cast::<u32>() =
                                                    vert_start.wrapping_add(1i32 as u32);
                                                *(array_element::<4>(indices_2, {
                                                    let previous = indices_index;
                                                    indices_index =
                                                        indices_index.wrapping_add(1u32);
                                                    previous
                                                }
                                                    as isize))
                                                .cast::<u32>() =
                                                    vert_start.wrapping_add(2i32 as u32);
                                                *(array_element::<4>(indices_2, {
                                                    let previous = indices_index;
                                                    indices_index =
                                                        indices_index.wrapping_add(1u32);
                                                    previous
                                                }
                                                    as isize))
                                                .cast::<u32>() =
                                                    vert_start.wrapping_add(0i32 as u32);
                                                *(array_element::<4>(indices_2, {
                                                    let previous = indices_index;
                                                    indices_index =
                                                        indices_index.wrapping_add(1u32);
                                                    previous
                                                }
                                                    as isize))
                                                .cast::<u32>() =
                                                    vert_start.wrapping_add(2i32 as u32);
                                                *(array_element::<4>(indices_2, {
                                                    let previous = indices_index;
                                                    indices_index =
                                                        indices_index.wrapping_add(1u32);
                                                    previous
                                                }
                                                    as isize))
                                                .cast::<u32>() =
                                                    vert_start.wrapping_add(3i32 as u32);
                                                num_characters = num_characters.wrapping_add(1u32);
                                                {
                                                    let place = current_pos.wrapping_offset(
                                                        (0i32 as isize).wrapping_mul(4),
                                                    );
                                                    *place.cast::<f32>() = *place.cast::<f32>()
                                                        + (*view::cursor(character)
                                                            .add(CHARACTER_INFO_ADVANCE_X)
                                                            .cast::<i32>()
                                                            as f32);
                                                };
                                                last_c = c as i32;
                                            }
                                        }
                                    }
                                    i = i.wrapping_add(1u32);
                                }
                            }
                            ffi::vbo_ring_container_fill(
                                ffi::reference_counter_get_2(
                                    this.add(IMUI_CONTEXT_CHARACTER_DATA_VBO),
                                ),
                                (65536u64.wrapping_mul(num_characters as u64))
                                    .wrapping_div(1024u32 as u64)
                                    as u32,
                                verts,
                            );
                            ffi::vbo_ring_container_fill(
                                ffi::reference_counter_get_2(
                                    this.add(IMUI_CONTEXT_CHARACTER_INDEX_VBO),
                                ),
                                (24576u64.wrapping_mul(num_characters as u64))
                                    .wrapping_div(1024u32 as u64)
                                    as u32,
                                indices_2,
                            );
                            ffi::textures_bind_texture_2(
                                ffi::textures_instance(),
                                atlas.add(TEXT_ATLAS_TEXTURE),
                                0i32,
                            );
                            // Overgrowth Online (GL 4.6 stage 2.4): position then tex coord, interleaved
                            static ONCE_LAYOUT_2: OnceValue<96> =
                                OnceValue::new(Some(ffi::drop_vertex_layout));
                            let layout_2 = ONCE_LAYOUT_2.get(|dst| {
                                ffi::init_vertex_layout(dst);
                            });
                            if ffi::vertex_layout_count(layout_2) == 0i32 {
                                ffi::vertex_layout_add_2(
                                    layout_2,
                                    c_text(c"vert_coord"),
                                    0i32 as u32,
                                    2i32,
                                );
                                ffi::vertex_layout_add(
                                    layout_2,
                                    c_text(c"tex_coord"),
                                    0i32 as u32,
                                    2i32,
                                    5126i32 as u32,
                                    0i32 as u8,
                                    (2i32 as u64).wrapping_mul(4u64) as u32,
                                );
                            }
                            {
                                let buffers_2_storage = std::pin::pin!(Storage::<8>::new(None));
                                let buffers_2 = buffers_2_storage.create(|dst| {
                                    {
                                        zero_bytes(dst, 8);
                                        *dst.add(0).cast::<u32>() = ffi::vbo_ring_container_id(
                                            ffi::reference_counter_get_2(
                                                this.add(IMUI_CONTEXT_CHARACTER_DATA_VBO),
                                            ),
                                        );
                                        *dst.add(4).cast::<u32>() = ffi::vbo_ring_container_id(
                                            ffi::reference_counter_get_2(
                                                this.add(IMUI_CONTEXT_CHARACTER_DATA_VBO),
                                            ),
                                        );
                                    };
                                });
                                let offsets_2_storage = std::pin::pin!(Storage::<16>::new(None));
                                let offsets_2 = offsets_2_storage.create(|dst| {
                                    {
                                        zero_bytes(dst, 16);
                                        *dst.add(0).cast::<i64>() = ffi::vbo_ring_container_offset(
                                            ffi::reference_counter_get_2(
                                                this.add(IMUI_CONTEXT_CHARACTER_DATA_VBO),
                                            ),
                                        )
                                            as i64;
                                        *dst.add(8).cast::<i64>() = ffi::vbo_ring_container_offset(
                                            ffi::reference_counter_get_2(
                                                this.add(IMUI_CONTEXT_CHARACTER_DATA_VBO),
                                            ),
                                        )
                                            as i64;
                                    };
                                });
                                let strides_2_storage = std::pin::pin!(Storage::<8>::new(None));
                                let strides_2 = strides_2_storage.create(|dst| {
                                    {
                                        zero_bytes(dst, 8);
                                        *dst.add(0).cast::<i32>() =
                                            (4i32 as u64).wrapping_mul(4u64) as i32;
                                        *dst.add(4).cast::<i32>() =
                                            (4i32 as u64).wrapping_mul(4u64) as i32;
                                    };
                                });
                                ffi::graphics_begin_vertex_layout(
                                    graphics,
                                    layout_2,
                                    shader_id,
                                    if ffi::vbo_ring_container_valid(ffi::reference_counter_get_2(
                                        this.add(IMUI_CONTEXT_CHARACTER_DATA_VBO),
                                    )) {
                                        3u32
                                    } else {
                                        0u32
                                    },
                                    buffers_2,
                                    offsets_2,
                                    strides_2,
                                    if ffi::vbo_ring_container_valid(ffi::reference_counter_get_2(
                                        this.add(IMUI_CONTEXT_CHARACTER_INDEX_VBO),
                                    )) {
                                        ffi::vbo_ring_container_id(ffi::reference_counter_get_2(
                                            this.add(IMUI_CONTEXT_CHARACTER_INDEX_VBO),
                                        ))
                                    } else {
                                        0i32 as u32
                                    },
                                );
                            }
                            let num_indices: i32 = ((24576u64.wrapping_mul(num_characters as u64))
                                .wrapping_div(1024u32 as u64))
                            .wrapping_div(4u64)
                                as i32;
                            // Set up the model matrix
                            let model_mat_2_storage = std::pin::pin!(Storage::<64>::new(None));
                            let model_mat_2 = model_mat_2_storage.create(|dst| {
                                ffi::init_tmat4x4(dst);
                            });
                            {
                                let tmp_51 = std::pin::pin!(Storage::<4>::new(None));
                                let tmp_52 = std::pin::pin!(Storage::<8>::new(None));
                                let tmp_53 = std::pin::pin!(Storage::<4>::new(None));
                                let tmp_54 = std::pin::pin!(Storage::<12>::new(None));
                                let tmp_55 = std::pin::pin!(Storage::<64>::new(None));
                                ffi::tmat4x4_assign(
                                    model_mat_2,
                                    tmp_55.create(|dst| {
                                        ffi::glm_translate(
                                            dst,
                                            model_mat_2,
                                            tmp_54.create(|dst| {
                                                ffi::init_tvec3_2(
                                                    dst,
                                                    tmp_51.put(
                                                        *(text
                                                            .add(IMUI_RENDERABLE_POS)
                                                            .wrapping_offset(
                                                                (0i32 as isize).wrapping_mul(4),
                                                            ))
                                                        .cast::<f32>()
                                                            + (0.5f32
                                                                * *(text
                                                                    .add(IMUI_TEXT_BOUNDING_BOX)
                                                                    .wrapping_offset(
                                                                        (0i32 as isize)
                                                                            .wrapping_mul(4),
                                                                    ))
                                                                .cast::<f32>()),
                                                    ),
                                                    tmp_52.put(
                                                        (win_height as f64)
                                                            - ((*(text
                                                                .add(IMUI_RENDERABLE_POS)
                                                                .wrapping_offset(
                                                                    (1i32 as isize).wrapping_mul(4),
                                                                ))
                                                            .cast::<f32>()
                                                                as f64)
                                                                + (0.5f64
                                                                    * (*(text
                                                                        .add(IMUI_TEXT_BOUNDING_BOX)
                                                                        .wrapping_offset(
                                                                            (1i32 as isize)
                                                                                .wrapping_mul(4),
                                                                        ))
                                                                    .cast::<f32>()
                                                                        as f64))),
                                                    ),
                                                    tmp_53.put(0.0f32),
                                                );
                                            }),
                                        );
                                    }),
                                );
                            }
                            {
                                let tmp_56 = std::pin::pin!(Storage::<4>::new(None));
                                let tmp_57 = std::pin::pin!(Storage::<4>::new(None));
                                let tmp_58 = std::pin::pin!(Storage::<4>::new(None));
                                let tmp_59 = std::pin::pin!(Storage::<12>::new(None));
                                let tmp_60 = std::pin::pin!(Storage::<64>::new(None));
                                ffi::tmat4x4_assign(
                                    model_mat_2,
                                    tmp_60.create(|dst| {
                                        ffi::glm_rotate(
                                            dst,
                                            model_mat_2,
                                            text.add(IMUI_RENDERABLE_ROTATION),
                                            tmp_59.create(|dst| {
                                                ffi::init_tvec3(
                                                    dst,
                                                    tmp_56.put(0.0f32),
                                                    tmp_57.put(0.0f32),
                                                    tmp_58.put(1.0f32),
                                                );
                                            }),
                                        );
                                    }),
                                );
                            }
                            let mvp_mat_2_storage = std::pin::pin!(Storage::<64>::new(None));
                            let mvp_mat_2 = mvp_mat_2_storage.create(|dst| {
                                ffi::glm_detail_star(dst, proj_mat, model_mat_2);
                            });
                            if (*text.add(IMUI_TEXT_RENDER_FLAGS).cast::<i32>()
                                & (K_TEXT_SHADOW as i32))
                                != 0i32
                            {
                                let offset_model_mat_storage =
                                    std::pin::pin!(Storage::<64>::new(None));
                                let offset_model_mat = offset_model_mat_storage.create(|dst| {
                                    ffi::init_tmat4x4(dst);
                                });
                                {
                                    let tmp_61 = std::pin::pin!(Storage::<8>::new(None));
                                    let tmp_62 = std::pin::pin!(Storage::<8>::new(None));
                                    let tmp_63 = std::pin::pin!(Storage::<4>::new(None));
                                    let tmp_64 = std::pin::pin!(Storage::<12>::new(None));
                                    let tmp_65 = std::pin::pin!(Storage::<64>::new(None));
                                    ffi::tmat4x4_assign(
                                    offset_model_mat,
                                     tmp_65.create(|dst|{
                                        ffi::glm_translate(
                                            dst,
                                             offset_model_mat,
                                             tmp_64.create(|dst|{
                                                ffi::init_tvec3_3(
                                                    dst,
                                                     tmp_61.put(((*(text.add(IMUI_RENDERABLE_POS).wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>() + (0.5f32 * *(text.add(IMUI_TEXT_BOUNDING_BOX).wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>())) as f64) + 2.0f64),
                                                     tmp_62.put((win_height as f64) - (((*(text.add(IMUI_RENDERABLE_POS).wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>() as f64) + (0.5f64 * (*(text.add(IMUI_TEXT_BOUNDING_BOX).wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>() as f64))) + 2.0f64)),
                                                     tmp_63.put(0.0f32)
                                                );
                                            })
                                        );
                                    })
                                );
                                }
                                let mat_storage = std::pin::pin!(Storage::<64>::new(None));
                                let mat = mat_storage.create(|dst| {
                                    ffi::glm_detail_star(dst, proj_mat, offset_model_mat);
                                });
                                ffi::shaders_set_uniform_mat4(
                                    ffi::shaders_instance(),
                                    mvp_mat_id,
                                    mat,
                                );
                                {
                                    let tmp_66 = std::pin::pin!(Storage::<16>::new(None));
                                    ffi::shaders_set_uniform_vec4_2(
                                        ffi::shaders_instance(),
                                        color_id,
                                        tmp_66.create(|dst| {
                                            (view::Components::<4>([
                                                0.0f32,
                                                0.0f32,
                                                0.0f32,
                                                *text
                                                    .add(IMUI_RENDERABLE_COLOR)
                                                    .wrapping_add(12)
                                                    .cast::<f32>(),
                                            ]))
                                            .store(dst);
                                        }),
                                    );
                                }
                                ffi::graphics_draw_elements(
                                    graphics,
                                    4i32 as u32,
                                    num_indices as u32,
                                    5125i32 as u32,
                                    ffi::vbo_ring_container_offset(ffi::reference_counter_get_2(
                                        this.add(IMUI_CONTEXT_CHARACTER_INDEX_VBO),
                                    )) as Ptr,
                                );
                            }
                            ffi::shaders_set_uniform_mat4(
                                ffi::shaders_instance(),
                                mvp_mat_id,
                                mvp_mat_2,
                            );
                            ffi::shaders_set_uniform_vec4(
                                ffi::shaders_instance(),
                                color_id,
                                text.add(IMUI_RENDERABLE_COLOR)
                                    .wrapping_offset((0i32 as isize).wrapping_mul(4)),
                            );
                            ffi::graphics_draw_elements(
                                graphics,
                                4i32 as u32,
                                num_indices as u32,
                                5125i32 as u32,
                                ffi::vbo_ring_container_offset(ffi::reference_counter_get_2(
                                    this.add(IMUI_CONTEXT_CHARACTER_INDEX_VBO),
                                )) as Ptr,
                            );
                            ffi::graphics_end_vertex_layout(graphics);
                            ffi::graphics_bind_element_vbo(graphics, 0i32);
                            ffi::graphics_bind_array_vbo(graphics, 0i32);
                            ffi::graphics_reset_vertex_attrib_arrays(graphics);
                        }
                    }
                    _ => {
                        crate::logging::Line::new(ERROR, b"__", b"imui.cpp", 781)
                            .bytes(b"Unknown renderable type: ")
                            .number((renderable.add(IMUI_RENDERABLE_TYPE)).cast::<i32>().read())
                            .newline();
                    }
                }
            }
            // Clean up the copy
            ffi::delete_imui_renderable(renderable);
        }
        ffi::graphics_reset_vertex_attrib_arrays(graphics);
        ffi::vector_clear(this.add(IMUI_CONTEXT_RENDER_QUEUE));
        ffi::graphics_set_scissor_rect(
            graphics,
            *previous_scissor_rect.cast::<i32>(),
            *previous_scissor_rect.wrapping_add(4).cast::<i32>(),
            *previous_scissor_rect.wrapping_add(8).cast::<i32>(),
            *previous_scissor_rect.wrapping_add(12).cast::<i32>(),
        );
        ffi::graphics_set_scissor_test(graphics, previous_scissor);
    }
}

// IMUIContext::getTextAtlas
pub(crate) unsafe extern "C" fn imui_context_get_text_atlas(
    this: Ptr,
    font_name: Ptr,
    size: i32,
    flags: i32,
) -> Ptr {
    unsafe {
        let mut atlas: Ptr = NULL;
        if view::characters(font_name).len() >= (512u32 as u64) {
            ffi::display_error(c_text(c"Error"), c_text(c"Font path is too long"));
        } else {
            let mut found: i32 = 1i32.wrapping_neg();
            // See if we've chached this font atlas
            {
                let mut i: i32 = 0i32;
                while i < *this
                    .add(IMUI_CONTEXT_ATLASES)
                    .add(CACHED_TEXT_ATLASES_NUM_ATLASES)
                    .cast::<i32>()
                {
                    {
                        let cached: Ptr = array_element::<560>(
                            this.add(IMUI_CONTEXT_ATLASES)
                                .add(CACHED_TEXT_ATLASES_CACHED),
                            i as isize,
                        );
                        if ((ffi::strcmp(
                            cached.add(CACHED_TEXT_ATLAS_PATH),
                            view::characters(font_name).first,
                        ) == 0i32)
                            && (size == *cached.add(CACHED_TEXT_ATLAS_PIXEL_HEIGHT).cast::<i32>()))
                            && (flags == *cached.add(CACHED_TEXT_ATLAS_FLAGS).cast::<i32>())
                        {
                            found = i;
                        }
                    }
                    i = i.wrapping_add(1i32);
                }
            }
            if found == 1i32.wrapping_neg() {
                // If we don't have this font cached, try to load it
                if *this
                    .add(IMUI_CONTEXT_ATLASES)
                    .add(CACHED_TEXT_ATLASES_NUM_ATLASES)
                    .cast::<i32>()
                    >= 32i32
                {
                    ffi::display_error(c_text(c"Error"), c_text(c"Too many cached text atlases"));
                } else {
                    found = {
                        let place = this
                            .add(IMUI_CONTEXT_ATLASES)
                            .add(CACHED_TEXT_ATLASES_NUM_ATLASES);
                        let previous = *place.cast::<i32>();
                        *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
                        previous
                    };
                    let new_atlas: Ptr = array_element::<560>(
                        this.add(IMUI_CONTEXT_ATLASES)
                            .add(CACHED_TEXT_ATLASES_CACHED),
                        found as isize,
                    );
                    ffi::strncpy(
                        new_atlas.add(CACHED_TEXT_ATLAS_PATH),
                        view::characters(font_name).first,
                        512u32 as u64,
                    );
                    *new_atlas.add(CACHED_TEXT_ATLAS_PIXEL_HEIGHT).cast::<i32>() = size;
                    *new_atlas.add(CACHED_TEXT_ATLAS_FLAGS).cast::<i32>() = flags;
                    ffi::text_atlas_create(
                        new_atlas.add(CACHED_TEXT_ATLAS_ATLAS),
                        view::characters(font_name).first,
                        size,
                        ffi::font_renderer_instance(),
                        flags,
                    );
                }
            }
            // See if, one way or another, we have a texture atlas
            if found != 1i32.wrapping_neg() {
                atlas = (array_element::<560>(
                    this.add(IMUI_CONTEXT_ATLASES)
                        .add(CACHED_TEXT_ATLASES_CACHED),
                    found as isize,
                ))
                .add(CACHED_TEXT_ATLAS_ATLAS);
            }
        }
        atlas
    }
}

const RENDERABLES: usize = 18040;
const ATLAS_COUNT: usize = 32;
unsafe fn atlas(p: Ptr, i: usize) -> Ptr {
    unsafe {
        p.add(IMUI_CONTEXT_ATLASES + CACHED_TEXT_ATLASES_CACHED + 560 * i + CACHED_TEXT_ATLAS_ATLAS)
    }
}
pub(crate) unsafe fn create(p: Ptr) {
    const QUADS: u32 = 1024;
    const VERTEX_BYTES: u32 = 4 * 4;
    const DYNAMIC_FRAME: i8 = 8 | 64;
    const FLOAT: i8 = 2;
    unsafe {
        p.write_bytes(0, 18064);
        view::owners::vector(p.add(IMUI_CONTEXT_RENDER_QUEUE));
        let ring = |offset: usize, size: u32, kind: i8| {
            let storage = view::factory::vbo_ring_container(size, kind | DYNAMIC_FRAME);
            view::counted::adopt(p.add(offset), storage);
        };
        ring(IMUI_CONTEXT_IMAGE_DATA_VBO, 4 * VERTEX_BYTES, FLOAT);
        view::handles::vbo::new(p.add(IMUI_CONTEXT_IMAGE_INDEX_VBO));
        ring(
            IMUI_CONTEXT_CHARACTER_DATA_VBO,
            QUADS * 4 * VERTEX_BYTES,
            FLOAT,
        );
        ring(
            IMUI_CONTEXT_CHARACTER_INDEX_VBO,
            QUADS * 6 * 4,
            K_VBO_ELEMENT as i8,
        );
        for i in 0..ATLAS_COUNT {
            crate::graphics::text::initialize_text_atlas_text_atlas(atlas(p, i));
        }
        view::owners::vector(p.add(RENDERABLES));
    }
}
