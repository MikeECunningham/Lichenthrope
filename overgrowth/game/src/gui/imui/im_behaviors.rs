//! GUI/IMUI/im_behaviors from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: im_behaviors.cpp
//      Developer: Wolfire Games LLC
//    Description: A collection of useful behaviors for the UI tools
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
#[path = "bindings/im_behaviors.rs"]
mod ffi;
use crate::{NULL, Ptr, Storage, c_text, copy_bytes, view};

const IM_FADE_IN_ELAPSED: usize = 32;
const IM_FADE_IN_TWEEN_TYPE: usize = 24;
const IM_FADE_IN_TWEENER: usize = 16;
const IM_FADE_IN_TARGET_TIME: usize = 40;
const IM_FADE_IN_ORIGINAL_ALPHA: usize = 48;
const IM_MOVE_IN_TWEEN_TYPE: usize = 24;
const IM_MOVE_IN_ELAPSED: usize = 32;
const IM_MOVE_IN_TARGET_TIME: usize = 40;
const IM_MOVE_IN_TWEENER: usize = 16;
const IM_MOVE_IN_OFFSET: usize = 48;
const IM_CHANGE_TEXT_FADE_OUT_IN_ELAPSED: usize = 40;
const IM_CHANGE_TEXT_FADE_OUT_IN_TWEENER_OUT_TYPE: usize = 32;
const IM_CHANGE_TEXT_FADE_OUT_IN_TWEENER_IN_TYPE: usize = 36;
const IM_CHANGE_TEXT_FADE_OUT_IN_TWEENER_OUT: usize = 16;
const IM_CHANGE_TEXT_FADE_OUT_IN_TWEENER_IN: usize = 24;
const IM_CHANGE_TEXT_FADE_OUT_IN_TARGET_TIME: usize = 48;
const IM_CHANGE_TEXT_FADE_OUT_IN_TARGET_TEXT: usize = 64;
const IM_CHANGE_TEXT_FADE_OUT_IN_FADE_AWAY_DONE: usize = 96;
const IM_CHANGE_TEXT_FADE_OUT_IN_ORIGINAL_ALPHA: usize = 56;
const IM_CHANGE_IMAGE_FADE_OUT_IN_ELAPSED: usize = 40;
const IM_CHANGE_IMAGE_FADE_OUT_IN_TWEENER_OUT_TYPE: usize = 32;
const IM_CHANGE_IMAGE_FADE_OUT_IN_TWEENER_IN_TYPE: usize = 36;
const IM_CHANGE_IMAGE_FADE_OUT_IN_TWEENER_OUT: usize = 16;
const IM_CHANGE_IMAGE_FADE_OUT_IN_TWEENER_IN: usize = 24;
const IM_CHANGE_IMAGE_FADE_OUT_IN_TARGET_TIME: usize = 48;
const IM_CHANGE_IMAGE_FADE_OUT_IN_TARGET_IMAGE: usize = 64;
const IM_CHANGE_IMAGE_FADE_OUT_IN_FADE_AWAY_DONE: usize = 96;
const IM_CHANGE_IMAGE_FADE_OUT_IN_ORIGINAL_ALPHA: usize = 56;
const IM_PULSE_ALPHA_SPEED: usize = 24;
const IM_PULSE_ALPHA_MID_POINT: usize = 16;
const IM_PULSE_ALPHA_DIFFERENCE: usize = 20;
const IM_PULSE_ALPHA_ELAPSED_TIME: usize = 32;
const IM_PULSE_BORDER_ALPHA_SPEED: usize = 24;
const IM_PULSE_BORDER_ALPHA_MID_POINT: usize = 16;
const IM_PULSE_BORDER_ALPHA_DIFFERENCE: usize = 20;
const IM_PULSE_BORDER_ALPHA_ELAPSED_TIME: usize = 32;
const IM_MOUSE_OVER_SCALE_TWEEN_TYPE: usize = 88;
const IM_MOUSE_OVER_SCALE_ELAPSED: usize = 96;
const IM_MOUSE_OVER_SCALE_TARGET_TIME: usize = 104;
const IM_MOUSE_OVER_SCALE_TWEENER: usize = 80;
const IM_MOUSE_OVER_SCALE_OFFSET: usize = 112;
const IM_MOUSE_OVER_SCALE_OLD_X: usize = 116;
const IM_MOUSE_OVER_SCALE_OLD_Y: usize = 120;
const IM_MOUSE_OVER_MOVE_TWEEN_TYPE: usize = 88;
const IM_MOUSE_OVER_MOVE_ELAPSED: usize = 96;
const IM_MOUSE_OVER_MOVE_TARGET_TIME: usize = 104;
const IM_MOUSE_OVER_MOVE_TWEENER: usize = 80;
const IM_MOUSE_OVER_MOVE_OFFSET: usize = 112;
const IM_ELEMENT_BORDER: usize = 357;
const IM_MOUSE_OVER_SHOW_BORDER_ORIGINAL_BORDER_STATE: usize = 12;
const IM_MOUSE_OVER_PULSE_COLOR_SPEED: usize = 72;
const IM_MOUSE_OVER_PULSE_COLOR_MID_POINTS: usize = 12;
const IM_MOUSE_OVER_PULSE_COLOR_DIFFERENCES: usize = 28;
const IM_MOUSE_OVER_PULSE_COLOR_ORIGINAL_COLOR: usize = 44;
const IM_MOUSE_OVER_PULSE_COLOR_ELAPSED_TIME: usize = 64;
const IM_MOUSE_OVER_PULSE_BORDER_SPEED: usize = 72;
const IM_MOUSE_OVER_PULSE_BORDER_MID_POINTS: usize = 12;
const IM_MOUSE_OVER_PULSE_BORDER_DIFFERENCES: usize = 28;
const IM_MOUSE_OVER_PULSE_BORDER_ORIGINAL_COLOR: usize = 44;
const IM_MOUSE_OVER_PULSE_BORDER_ELAPSED_TIME: usize = 64;
const IM_MOUSE_OVER_PULSE_BORDER_ALPHA_SPEED: usize = 24;
const IM_MOUSE_OVER_PULSE_BORDER_ALPHA_MID_POINT: usize = 12;
const IM_MOUSE_OVER_PULSE_BORDER_ALPHA_DIFFERENCE: usize = 16;
const IM_MOUSE_OVER_PULSE_BORDER_ALPHA_ORIGINAL_ALPHA: usize = 20;
const IM_MOUSE_OVER_PULSE_BORDER_ALPHA_ELAPSED_TIME: usize = 32;
const IM_MOUSE_OVER_FADE_IN_ELAPSED: usize = 32;
const IM_MOUSE_OVER_FADE_IN_TARGET_ALPHA: usize = 48;
const IM_MOUSE_OVER_FADE_IN_TWEEN_TYPE: usize = 24;
const IM_MOUSE_OVER_FADE_IN_TWEENER: usize = 16;
const IM_MOUSE_OVER_FADE_IN_TARGET_TIME: usize = 40;
const IM_FIXED_MESSAGE_ON_MOUSE_OVER_ENTER_MESSAGE: usize = 16;
const IM_FIXED_MESSAGE_ON_MOUSE_OVER_OVER_MESSAGE: usize = 24;
const IM_FIXED_MESSAGE_ON_MOUSE_OVER_LEAVE_MESSAGE: usize = 32;
const IM_FIXED_MESSAGE_ON_CLICK_THE_MESSAGE: usize = 16;
const IM_MOUSE_OVER_SOUND_AUDIO_FILE: usize = 16;
const SOUND_GROUP_PLAY_INFO_FLAGS: usize = 148;
const IM_SOUND_ON_CLICK_AUDIO_FILE: usize = 16;
const IM_FUNC_ON_CLICK_FUNC: usize = 16;
const K_RELATIVE: u32 = 2u32;
const AS_EXECUTION_FINISHED: u32 = 0u32;
const ERROR: u32 = 16u32;

// IMFadeIn::IMFadeIn
pub(crate) unsafe extern "C" fn initialize_im_fade_in_im_fade_in(
    this: Ptr,
    time: u64,
    tweener: u32,
) {
    unsafe {
        *this.add(IM_FADE_IN_ELAPSED).cast::<u64>() = 0i32 as u64;
        *this.add(IM_FADE_IN_TWEEN_TYPE).cast::<u32>() = tweener;
        *this.add(IM_FADE_IN_TWEENER).cast::<Ptr>() =
            ffi::get_tween_instance(*this.add(IM_FADE_IN_TWEEN_TYPE).cast::<u32>());
        *this.add(IM_FADE_IN_TARGET_TIME).cast::<u64>() = time;
        ffi::im_tween_compute(
            *this.add(IM_FADE_IN_TWEENER).cast::<Ptr>(),
            0i32 as f32,
            0.1_f32,
            0.5f64 as f32,
            *this.add(IM_FADE_IN_TARGET_TIME).cast::<u64>() as f32,
        );
    }
}

// IMFadeIn::initialize
pub(crate) unsafe extern "C" fn im_fade_in_initialize(
    this: Ptr,
    element: Ptr,
    _delta: u64,
    _draw_offset: crate::view::Components<2>,
    _guistate: Ptr,
) -> bool {
    unsafe {
        *this.add(IM_FADE_IN_ORIGINAL_ALPHA).cast::<f32>() = ffi::im_element_get_alpha(element);
        ffi::im_element_set_effect_alpha(element, 0.0f32);
        true
    }
}

// IMFadeIn::update
pub(crate) unsafe extern "C" fn im_fade_in_update(
    this: Ptr,
    element: Ptr,
    delta: u64,
    _draw_offset: crate::view::Components<2>,
    _guistate: Ptr,
) -> bool {
    unsafe {
        let new_value: f32 = ffi::im_tween_compute(
            *this.add(IM_FADE_IN_TWEENER).cast::<Ptr>(),
            *this.add(IM_FADE_IN_ELAPSED).cast::<u64>() as f32,
            0.0f32,
            *this.add(IM_FADE_IN_ORIGINAL_ALPHA).cast::<f32>(),
            *this.add(IM_FADE_IN_TARGET_TIME).cast::<u64>() as f32,
        );
        ffi::im_element_set_effect_alpha(element, new_value);
        {
            let place = this.add(IM_FADE_IN_ELAPSED);
            *place.cast::<u64>() = (*place.cast::<u64>()).wrapping_add(delta);
        };
        if *this.add(IM_FADE_IN_ELAPSED).cast::<u64>()
            >= *this.add(IM_FADE_IN_TARGET_TIME).cast::<u64>()
        {
            // We're done so inform the element to remove this tween
            ffi::im_element_clear_effect_alpha(element);
            false
        } else {
            // keep going
            true
        }
    }
}

// IMFadeIn::cleanUp
pub(crate) unsafe extern "C" fn im_fade_in_clean_up(_this: Ptr, element: Ptr) {
    unsafe {
        ffi::im_element_clear_effect_alpha(element);
    }
}

// IMMoveIn::IMMoveIn
pub(crate) unsafe extern "C" fn initialize_im_move_in_im_move_in(
    this: Ptr,
    time: u64,
    _offset: Ptr,
    tweener: u32,
) {
    unsafe {
        *this.add(IM_MOVE_IN_TWEEN_TYPE).cast::<u32>() = tweener;
        *this.add(IM_MOVE_IN_ELAPSED).cast::<u64>() = 0i32 as u64;
        *this.add(IM_MOVE_IN_TARGET_TIME).cast::<u64>() = time;
        *this.add(IM_MOVE_IN_TWEENER).cast::<Ptr>() =
            ffi::get_tween_instance(*this.add(IM_MOVE_IN_TWEEN_TYPE).cast::<u32>());
    }
}

// IMMoveIn::initialize
pub(crate) unsafe extern "C" fn im_move_in_initialize(
    this: Ptr,
    element: Ptr,
    _delta: u64,
    _draw_offset: crate::view::Components<2>,
    _guistate: Ptr,
) -> bool {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::im_element_set_displacement(
                element,
                tmp.create(|dst| {
                    copy_bytes(this.add(IM_MOVE_IN_OFFSET), dst, 8);
                }),
            );
        }
        true
    }
}

// IMMoveIn::update
pub(crate) unsafe extern "C" fn im_move_in_update(
    this: Ptr,
    element: Ptr,
    delta: u64,
    _draw_offset: crate::view::Components<2>,
    _guistate: Ptr,
) -> bool {
    unsafe {
        {
            let place = this.add(IM_MOVE_IN_ELAPSED);
            *place.cast::<u64>() = (*place.cast::<u64>()).wrapping_add(delta);
        };
        let tween_value: f32 = ffi::im_tween_compute(
            *this.add(IM_MOVE_IN_TWEENER).cast::<Ptr>(),
            *this.add(IM_MOVE_IN_ELAPSED).cast::<u64>() as f32,
            0.0f32,
            1.0f32,
            *this.add(IM_MOVE_IN_TARGET_TIME).cast::<u64>() as f32,
        );
        let new_displacement_storage = std::pin::pin!(Storage::<8>::new(None));
        let new_displacement = new_displacement_storage.create(|dst| {
            (view::Components::<2>([
                ffi::mix(
                    *this.add(IM_MOVE_IN_OFFSET).wrapping_add(0).cast::<f32>(),
                    0.0f32,
                    tween_value,
                ),
                ffi::mix(
                    *this.add(IM_MOVE_IN_OFFSET).wrapping_add(4).cast::<f32>(),
                    0.0f32,
                    tween_value,
                ),
            ]))
            .store(dst);
        });
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::im_element_set_displacement(
                element,
                tmp.create(|dst| {
                    copy_bytes(new_displacement, dst, 8);
                }),
            );
        }
        if *this.add(IM_MOVE_IN_ELAPSED).cast::<u64>()
            >= *this.add(IM_MOVE_IN_TARGET_TIME).cast::<u64>()
        {
            // We're done so inform the element to remove this tween
            {
                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                ffi::im_element_set_displacement(
                    element,
                    tmp_2.create(|dst| {
                        (view::Components::<2>([0i32 as f32, 0i32 as f32])).store(dst);
                    }),
                );
            }
            false
        } else {
            // keep going
            true
        }
    }
}

// IMChangeTextFadeOutIn::IMChangeTextFadeOutIn
pub(crate) unsafe extern "C" fn initialize_im_change_text_fade_out_in_im_change_text_fade_out_in(
    this: Ptr,
    time: u64,
    target_text: Ptr,
    tweener_out: u32,
    tweener_in: u32,
) {
    unsafe {
        *this.add(IM_CHANGE_TEXT_FADE_OUT_IN_ELAPSED).cast::<u64>() = 0i32 as u64;
        *this
            .add(IM_CHANGE_TEXT_FADE_OUT_IN_TWEENER_OUT_TYPE)
            .cast::<u32>() = tweener_out;
        *this
            .add(IM_CHANGE_TEXT_FADE_OUT_IN_TWEENER_IN_TYPE)
            .cast::<u32>() = tweener_in;
        *this
            .add(IM_CHANGE_TEXT_FADE_OUT_IN_TWEENER_OUT)
            .cast::<Ptr>() = ffi::get_tween_instance(
            *this
                .add(IM_CHANGE_TEXT_FADE_OUT_IN_TWEENER_OUT_TYPE)
                .cast::<u32>(),
        );
        *this
            .add(IM_CHANGE_TEXT_FADE_OUT_IN_TWEENER_IN)
            .cast::<Ptr>() = ffi::get_tween_instance(
            *this
                .add(IM_CHANGE_TEXT_FADE_OUT_IN_TWEENER_IN_TYPE)
                .cast::<u32>(),
        );
        *this
            .add(IM_CHANGE_TEXT_FADE_OUT_IN_TARGET_TIME)
            .cast::<u64>() = time;
        ffi::basic_string_assign(
            this.add(IM_CHANGE_TEXT_FADE_OUT_IN_TARGET_TEXT),
            target_text,
        );
        *this
            .add(IM_CHANGE_TEXT_FADE_OUT_IN_FADE_AWAY_DONE)
            .cast::<bool>() = false;
    }
}

// IMChangeTextFadeOutIn::initialize
pub(crate) unsafe extern "C" fn im_change_text_fade_out_in_initialize(
    this: Ptr,
    element: Ptr,
    _delta: u64,
    _draw_offset: crate::view::Components<2>,
    _guistate: Ptr,
) -> bool {
    unsafe {
        *this
            .add(IM_CHANGE_TEXT_FADE_OUT_IN_ORIGINAL_ALPHA)
            .cast::<f32>() = ffi::im_element_get_alpha(element);
        true
    }
}

// IMChangeTextFadeOutIn::update
pub(crate) unsafe extern "C" fn im_change_text_fade_out_in_update(
    this: Ptr,
    element: Ptr,
    delta: u64,
    _draw_offset: crate::view::Components<2>,
    _guistate: Ptr,
) -> bool {
    unsafe {
        if !(*this
            .add(IM_CHANGE_TEXT_FADE_OUT_IN_FADE_AWAY_DONE)
            .cast::<bool>())
        {
            let new_value: f32 = ffi::im_tween_compute(
                *this
                    .add(IM_CHANGE_TEXT_FADE_OUT_IN_TWEENER_OUT)
                    .cast::<Ptr>(),
                *this.add(IM_CHANGE_TEXT_FADE_OUT_IN_ELAPSED).cast::<u64>() as f32,
                *this
                    .add(IM_CHANGE_TEXT_FADE_OUT_IN_ORIGINAL_ALPHA)
                    .cast::<f32>(),
                0.0f32,
                *this
                    .add(IM_CHANGE_TEXT_FADE_OUT_IN_TARGET_TIME)
                    .cast::<u64>() as f32,
            );
            ffi::im_element_set_effect_alpha(element, new_value);
            {
                let place = this.add(IM_CHANGE_TEXT_FADE_OUT_IN_ELAPSED);
                *place.cast::<u64>() = (*place.cast::<u64>()).wrapping_add(delta);
            };
            if *this.add(IM_CHANGE_TEXT_FADE_OUT_IN_ELAPSED).cast::<u64>()
                >= *this
                    .add(IM_CHANGE_TEXT_FADE_OUT_IN_TARGET_TIME)
                    .cast::<u64>()
            {
                // We're done so change the text
                let text_element: Ptr = element;
                ffi::im_text_set_text(
                    text_element,
                    this.add(IM_CHANGE_TEXT_FADE_OUT_IN_TARGET_TEXT),
                );
                ffi::im_element_set_effect_alpha(text_element, 0.0f32);
                *this.add(IM_CHANGE_TEXT_FADE_OUT_IN_ELAPSED).cast::<u64>() = 0i32 as u64;
                *this
                    .add(IM_CHANGE_TEXT_FADE_OUT_IN_FADE_AWAY_DONE)
                    .cast::<bool>() = true;
                true
            } else {
                // keep going
                true
            }
        } else {
            let new_value_2: f32 = ffi::im_tween_compute(
                *this
                    .add(IM_CHANGE_TEXT_FADE_OUT_IN_TWEENER_IN)
                    .cast::<Ptr>(),
                *this.add(IM_CHANGE_TEXT_FADE_OUT_IN_ELAPSED).cast::<u64>() as f32,
                0.0f32,
                *this
                    .add(IM_CHANGE_TEXT_FADE_OUT_IN_ORIGINAL_ALPHA)
                    .cast::<f32>(),
                *this
                    .add(IM_CHANGE_TEXT_FADE_OUT_IN_TARGET_TIME)
                    .cast::<u64>() as f32,
            );
            ffi::im_element_set_effect_alpha(element, new_value_2);
            {
                let place = this.add(IM_CHANGE_TEXT_FADE_OUT_IN_ELAPSED);
                *place.cast::<u64>() = (*place.cast::<u64>()).wrapping_add(delta);
            };
            if *this.add(IM_CHANGE_TEXT_FADE_OUT_IN_ELAPSED).cast::<u64>()
                >= *this
                    .add(IM_CHANGE_TEXT_FADE_OUT_IN_TARGET_TIME)
                    .cast::<u64>()
            {
                // We're done so inform the element to remove this tween
                ffi::im_element_clear_effect_alpha(element);
                false
            } else {
                // keep going
                true
            }
        }
    }
}

// IMChangeImageFadeOutIn::IMChangeImageFadeOutIn
pub(crate) unsafe extern "C" fn initialize_im_change_image_fade_out_in_im_change_image_fade_out_in(
    this: Ptr,
    time: u64,
    target_image: Ptr,
    tweener_out: u32,
    tweener_in: u32,
) {
    unsafe {
        *this.add(IM_CHANGE_IMAGE_FADE_OUT_IN_ELAPSED).cast::<u64>() = 0i32 as u64;
        *this
            .add(IM_CHANGE_IMAGE_FADE_OUT_IN_TWEENER_OUT_TYPE)
            .cast::<u32>() = tweener_out;
        *this
            .add(IM_CHANGE_IMAGE_FADE_OUT_IN_TWEENER_IN_TYPE)
            .cast::<u32>() = tweener_in;
        *this
            .add(IM_CHANGE_IMAGE_FADE_OUT_IN_TWEENER_OUT)
            .cast::<Ptr>() = ffi::get_tween_instance(
            *this
                .add(IM_CHANGE_IMAGE_FADE_OUT_IN_TWEENER_OUT_TYPE)
                .cast::<u32>(),
        );
        *this
            .add(IM_CHANGE_IMAGE_FADE_OUT_IN_TWEENER_IN)
            .cast::<Ptr>() = ffi::get_tween_instance(
            *this
                .add(IM_CHANGE_IMAGE_FADE_OUT_IN_TWEENER_IN_TYPE)
                .cast::<u32>(),
        );
        *this
            .add(IM_CHANGE_IMAGE_FADE_OUT_IN_TARGET_TIME)
            .cast::<u64>() = time;
        ffi::basic_string_assign(
            this.add(IM_CHANGE_IMAGE_FADE_OUT_IN_TARGET_IMAGE),
            target_image,
        );
        *this
            .add(IM_CHANGE_IMAGE_FADE_OUT_IN_FADE_AWAY_DONE)
            .cast::<bool>() = false;
    }
}

// IMChangeImageFadeOutIn::initialize
pub(crate) unsafe extern "C" fn im_change_image_fade_out_in_initialize(
    this: Ptr,
    element: Ptr,
    _delta: u64,
    _draw_offset: crate::view::Components<2>,
    _guistate: Ptr,
) -> bool {
    unsafe {
        *this
            .add(IM_CHANGE_IMAGE_FADE_OUT_IN_ORIGINAL_ALPHA)
            .cast::<f32>() = ffi::im_element_get_alpha(element);
        true
    }
}

// IMChangeImageFadeOutIn::update
pub(crate) unsafe extern "C" fn im_change_image_fade_out_in_update(
    this: Ptr,
    element: Ptr,
    delta: u64,
    _draw_offset: crate::view::Components<2>,
    _guistate: Ptr,
) -> bool {
    unsafe {
        if !(*this
            .add(IM_CHANGE_IMAGE_FADE_OUT_IN_FADE_AWAY_DONE)
            .cast::<bool>())
        {
            let new_value: f32 = ffi::im_tween_compute(
                *this
                    .add(IM_CHANGE_IMAGE_FADE_OUT_IN_TWEENER_OUT)
                    .cast::<Ptr>(),
                *this.add(IM_CHANGE_IMAGE_FADE_OUT_IN_ELAPSED).cast::<u64>() as f32,
                *this
                    .add(IM_CHANGE_IMAGE_FADE_OUT_IN_ORIGINAL_ALPHA)
                    .cast::<f32>(),
                0.0f32,
                *this
                    .add(IM_CHANGE_IMAGE_FADE_OUT_IN_TARGET_TIME)
                    .cast::<u64>() as f32,
            );
            ffi::im_element_set_effect_alpha(element, new_value);
            {
                let place = this.add(IM_CHANGE_IMAGE_FADE_OUT_IN_ELAPSED);
                *place.cast::<u64>() = (*place.cast::<u64>()).wrapping_add(delta);
            };
            if *this.add(IM_CHANGE_IMAGE_FADE_OUT_IN_ELAPSED).cast::<u64>()
                >= *this
                    .add(IM_CHANGE_IMAGE_FADE_OUT_IN_TARGET_TIME)
                    .cast::<u64>()
            {
                // We're done so change the image
                let image_element: Ptr = element;
                // store the old x value so we can rescale
                let old_x: f32 = ffi::im_element_get_size_x(image_element);
                ffi::im_image_set_image_file(
                    image_element,
                    this.add(IM_CHANGE_IMAGE_FADE_OUT_IN_TARGET_IMAGE),
                );
                ffi::im_image_scale_to_size_x(image_element, old_x);
                ffi::im_element_set_effect_alpha(image_element, 0.0f32);
                *this.add(IM_CHANGE_IMAGE_FADE_OUT_IN_ELAPSED).cast::<u64>() = 0i32 as u64;
                *this
                    .add(IM_CHANGE_IMAGE_FADE_OUT_IN_FADE_AWAY_DONE)
                    .cast::<bool>() = true;
                true
            } else {
                // keep going
                true
            }
        } else {
            let new_value_2: f32 = ffi::im_tween_compute(
                *this
                    .add(IM_CHANGE_IMAGE_FADE_OUT_IN_TWEENER_IN)
                    .cast::<Ptr>(),
                *this.add(IM_CHANGE_IMAGE_FADE_OUT_IN_ELAPSED).cast::<u64>() as f32,
                0.0f32,
                *this
                    .add(IM_CHANGE_IMAGE_FADE_OUT_IN_ORIGINAL_ALPHA)
                    .cast::<f32>(),
                *this
                    .add(IM_CHANGE_IMAGE_FADE_OUT_IN_TARGET_TIME)
                    .cast::<u64>() as f32,
            );
            ffi::im_element_set_effect_alpha(element, new_value_2);
            {
                let place = this.add(IM_CHANGE_IMAGE_FADE_OUT_IN_ELAPSED);
                *place.cast::<u64>() = (*place.cast::<u64>()).wrapping_add(delta);
            };
            if *this.add(IM_CHANGE_IMAGE_FADE_OUT_IN_ELAPSED).cast::<u64>()
                >= *this
                    .add(IM_CHANGE_IMAGE_FADE_OUT_IN_TARGET_TIME)
                    .cast::<u64>()
            {
                // We're done so inform the element to remove this tween
                ffi::im_element_clear_effect_alpha(element);
                false
            } else {
                // keep going
                true
            }
        }
    }
}

// IMPulseAlpha::IMPulseAlpha
pub(crate) unsafe extern "C" fn initialize_im_pulse_alpha_im_pulse_alpha(
    this: Ptr,
    lower: f32,
    upper: f32,
    speed: f32,
) {
    unsafe {
        *this.add(IM_PULSE_ALPHA_SPEED).cast::<f32>() = speed;
        *this.add(IM_PULSE_ALPHA_MID_POINT).cast::<f32>() = (lower + upper) / 2_f32;
        *this.add(IM_PULSE_ALPHA_DIFFERENCE).cast::<f32>() = (lower - upper) / 2_f32;
    }
}

// IMPulseAlpha::initialize
pub(crate) unsafe extern "C" fn im_pulse_alpha_initialize(
    _this: Ptr,
    _element: Ptr,
    _delta: u64,
    _draw_offset: crate::view::Components<2>,
    _guistate: Ptr,
) -> bool {
    true
}

// IMPulseAlpha::computeTransition
pub(crate) unsafe extern "C" fn im_pulse_alpha_compute_transition(
    this: Ptr,
    base: f32,
    range: f32,
) -> f32 {
    unsafe {
        base + ((ffi::sin(
            (((*this.add(IM_PULSE_ALPHA_ELAPSED_TIME).cast::<u64>() as f32) as f64)
                / (1000.0f64 / (*this.add(IM_PULSE_ALPHA_SPEED).cast::<f32>() as f64)))
                * (2.0f64 * std::f64::consts::PI),
        ) as f32)
            * range)
    }
}

// IMPulseAlpha::update
pub(crate) unsafe extern "C" fn im_pulse_alpha_update(
    this: Ptr,
    element: Ptr,
    delta: u64,
    _draw_offset: crate::view::Components<2>,
    _guistate: Ptr,
) -> bool {
    unsafe {
        let current_alpha: f32 = ffi::im_pulse_alpha_compute_transition(
            this,
            *this.add(IM_PULSE_ALPHA_MID_POINT).cast::<f32>(),
            *this.add(IM_PULSE_ALPHA_DIFFERENCE).cast::<f32>(),
        );
        ffi::im_element_set_effect_alpha(element, current_alpha);
        {
            let place = this.add(IM_PULSE_ALPHA_ELAPSED_TIME);
            *place.cast::<u64>() = (*place.cast::<u64>()).wrapping_add(delta);
        };
        true
    }
}

// IMPulseBorderAlpha::IMPulseBorderAlpha
pub(crate) unsafe extern "C" fn initialize_im_pulse_border_alpha_im_pulse_border_alpha(
    this: Ptr,
    lower: f32,
    upper: f32,
    speed: f32,
) {
    unsafe {
        *this.add(IM_PULSE_BORDER_ALPHA_SPEED).cast::<f32>() = speed;
        *this.add(IM_PULSE_BORDER_ALPHA_MID_POINT).cast::<f32>() = (lower + upper) / 2_f32;
        *this.add(IM_PULSE_BORDER_ALPHA_DIFFERENCE).cast::<f32>() = (lower - upper) / 2_f32;
    }
}

// IMPulseBorderAlpha::initialize
pub(crate) unsafe extern "C" fn im_pulse_border_alpha_initialize(
    _this: Ptr,
    _element: Ptr,
    _delta: u64,
    _draw_offset: crate::view::Components<2>,
    _guistate: Ptr,
) -> bool {
    true
}

// IMPulseBorderAlpha::computeTransition
pub(crate) unsafe extern "C" fn im_pulse_border_alpha_compute_transition(
    this: Ptr,
    base: f32,
    range: f32,
) -> f32 {
    unsafe {
        base + ((ffi::sin(
            (((*this.add(IM_PULSE_BORDER_ALPHA_ELAPSED_TIME).cast::<u64>() as f32) as f64)
                / (1000.0f64 / (*this.add(IM_PULSE_BORDER_ALPHA_SPEED).cast::<f32>() as f64)))
                * (2.0f64 * std::f64::consts::PI),
        ) as f32)
            * range)
    }
}

// IMPulseBorderAlpha::update
pub(crate) unsafe extern "C" fn im_pulse_border_alpha_update(
    this: Ptr,
    element: Ptr,
    delta: u64,
    _draw_offset: crate::view::Components<2>,
    _guistate: Ptr,
) -> bool {
    unsafe {
        let current_alpha: f32 = ffi::im_pulse_border_alpha_compute_transition(
            this,
            *this.add(IM_PULSE_BORDER_ALPHA_MID_POINT).cast::<f32>(),
            *this.add(IM_PULSE_BORDER_ALPHA_DIFFERENCE).cast::<f32>(),
        );
        ffi::im_element_set_border_alpha(element, current_alpha);
        {
            let place = this.add(IM_PULSE_BORDER_ALPHA_ELAPSED_TIME);
            *place.cast::<u64>() = (*place.cast::<u64>()).wrapping_add(delta);
        };
        true
    }
}

// IMMouseOverScale::IMMouseOverScale
pub(crate) unsafe extern "C" fn initialize_im_mouse_over_scale_im_mouse_over_scale(
    this: Ptr,
    time: u64,
    offset: f32,
    tweener: u32,
) {
    unsafe {
        *this.add(IM_MOUSE_OVER_SCALE_TWEEN_TYPE).cast::<u32>() = tweener;
        *this.add(IM_MOUSE_OVER_SCALE_ELAPSED).cast::<u64>() = 0i32 as u64;
        *this.add(IM_MOUSE_OVER_SCALE_TARGET_TIME).cast::<u64>() = time;
        *this.add(IM_MOUSE_OVER_SCALE_TWEENER).cast::<Ptr>() =
            ffi::get_tween_instance(*this.add(IM_MOUSE_OVER_SCALE_TWEEN_TYPE).cast::<u32>());
        *this.add(IM_MOUSE_OVER_SCALE_OFFSET).cast::<f32>() = offset;
    }
}

// IMMouseOverScale::onStart
pub(crate) unsafe extern "C" fn im_mouse_over_scale_on_start(
    this: Ptr,
    element: Ptr,
    _delta: u64,
    _draw_offset: crate::view::Components<2>,
    _guistate: Ptr,
) {
    unsafe {
        let image_element: Ptr = element;
        // store the old x value so we can rescale
        *this.add(IM_MOUSE_OVER_SCALE_OLD_X).cast::<f32>() =
            ffi::im_element_get_size_x(image_element);
        *this.add(IM_MOUSE_OVER_SCALE_OLD_Y).cast::<f32>() =
            ffi::im_element_get_size_y(image_element);
        *this.add(IM_MOUSE_OVER_SCALE_ELAPSED).cast::<u64>() = 0i32 as u64;
    }
}

// IMMouseOverScale::onContinue
pub(crate) unsafe extern "C" fn im_mouse_over_scale_on_continue(
    this: Ptr,
    element: Ptr,
    delta: u64,
    _draw_offset: crate::view::Components<2>,
    _guistate: Ptr,
) {
    unsafe {
        {
            let place = this.add(IM_MOUSE_OVER_SCALE_ELAPSED);
            *place.cast::<u64>() = (*place.cast::<u64>()).wrapping_add(delta);
        };
        if *this.add(IM_MOUSE_OVER_SCALE_ELAPSED).cast::<u64>()
            > *this.add(IM_MOUSE_OVER_SCALE_TARGET_TIME).cast::<u64>()
        {
            *this.add(IM_MOUSE_OVER_SCALE_ELAPSED).cast::<u64>() =
                *this.add(IM_MOUSE_OVER_SCALE_TARGET_TIME).cast::<u64>();
        }
        let tween_value: f32 = ffi::im_tween_compute(
            *this.add(IM_MOUSE_OVER_SCALE_TWEENER).cast::<Ptr>(),
            *this.add(IM_MOUSE_OVER_SCALE_ELAPSED).cast::<u64>() as f32,
            0.0f32,
            *this.add(IM_MOUSE_OVER_SCALE_OFFSET).cast::<f32>(),
            *this.add(IM_MOUSE_OVER_SCALE_TARGET_TIME).cast::<u64>() as f32,
        );
        let image_element: Ptr = element;
        ffi::im_element_set_size_x(
            image_element,
            *this.add(IM_MOUSE_OVER_SCALE_OLD_X).cast::<f32>() + tween_value,
        );
        ffi::im_element_set_size_y(
            image_element,
            *this.add(IM_MOUSE_OVER_SCALE_OLD_Y).cast::<f32>() + tween_value,
        );
        let offset: f32 = (tween_value / 2.0f32) * -1.0f32;
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::im_element_set_displacement(
                element,
                tmp.create(|dst| {
                    (view::Components::<2>([offset, offset])).store(dst);
                }),
            );
        }
    }
}

// IMMouseOverScale::onFinish
pub(crate) unsafe extern "C" fn im_mouse_over_scale_on_finish(
    this: Ptr,
    element: Ptr,
    _delta: u64,
    _draw_offset: crate::view::Components<2>,
    _guistate: Ptr,
) -> bool {
    unsafe {
        let image_element: Ptr = element;
        ffi::im_element_set_size_x(
            image_element,
            *this.add(IM_MOUSE_OVER_SCALE_OLD_X).cast::<f32>(),
        );
        ffi::im_element_set_size_y(
            image_element,
            *this.add(IM_MOUSE_OVER_SCALE_OLD_Y).cast::<f32>(),
        );
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::im_element_set_displacement(
                element,
                tmp.create(|dst| {
                    (view::Components::<2>([0i32 as f32, 0i32 as f32])).store(dst);
                }),
            );
        }
        true
    }
}

// IMMouseOverMove::IMMouseOverMove
pub(crate) unsafe extern "C" fn initialize_im_mouse_over_move_im_mouse_over_move(
    this: Ptr,
    time: u64,
    _offset: Ptr,
    tweener: u32,
) {
    unsafe {
        *this.add(IM_MOUSE_OVER_MOVE_TWEEN_TYPE).cast::<u32>() = tweener;
        *this.add(IM_MOUSE_OVER_MOVE_ELAPSED).cast::<u64>() = 0i32 as u64;
        *this.add(IM_MOUSE_OVER_MOVE_TARGET_TIME).cast::<u64>() = time;
        *this.add(IM_MOUSE_OVER_MOVE_TWEENER).cast::<Ptr>() =
            ffi::get_tween_instance(*this.add(IM_MOUSE_OVER_MOVE_TWEEN_TYPE).cast::<u32>());
    }
}

// IMMouseOverMove::onStart
pub(crate) unsafe extern "C" fn im_mouse_over_move_on_start(
    this: Ptr,
    element: Ptr,
    _delta: u64,
    _draw_offset: crate::view::Components<2>,
    _guistate: Ptr,
) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::im_element_set_displacement(
                element,
                tmp.create(|dst| {
                    (view::Components::<2>([0i32 as f32, 0i32 as f32])).store(dst);
                }),
            );
        }
        *this.add(IM_MOUSE_OVER_MOVE_ELAPSED).cast::<u64>() = 0i32 as u64;
    }
}

// IMMouseOverMove::onContinue
pub(crate) unsafe extern "C" fn im_mouse_over_move_on_continue(
    this: Ptr,
    element: Ptr,
    delta: u64,
    _draw_offset: crate::view::Components<2>,
    _guistate: Ptr,
) {
    unsafe {
        {
            let place = this.add(IM_MOUSE_OVER_MOVE_ELAPSED);
            *place.cast::<u64>() = (*place.cast::<u64>()).wrapping_add(delta);
        };
        let tween_value: f32 = ffi::im_tween_compute(
            *this.add(IM_MOUSE_OVER_MOVE_TWEENER).cast::<Ptr>(),
            *this.add(IM_MOUSE_OVER_MOVE_ELAPSED).cast::<u64>() as f32,
            0.0f32,
            1.0f32,
            *this.add(IM_MOUSE_OVER_MOVE_TARGET_TIME).cast::<u64>() as f32,
        );
        let new_displacement_storage = std::pin::pin!(Storage::<8>::new(None));
        let new_displacement = new_displacement_storage.create(|dst| {
            (view::Components::<2>([
                ffi::mix(
                    0.0f32,
                    *this
                        .add(IM_MOUSE_OVER_MOVE_OFFSET)
                        .wrapping_add(0)
                        .cast::<f32>(),
                    tween_value,
                ),
                ffi::mix(
                    0.0f32,
                    *this
                        .add(IM_MOUSE_OVER_MOVE_OFFSET)
                        .wrapping_add(4)
                        .cast::<f32>(),
                    tween_value,
                ),
            ]))
            .store(dst);
        });
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::im_element_set_displacement(
                element,
                tmp.create(|dst| {
                    copy_bytes(new_displacement, dst, 8);
                }),
            );
        }
        if *this.add(IM_MOUSE_OVER_MOVE_ELAPSED).cast::<u64>()
            >= *this.add(IM_MOUSE_OVER_MOVE_TARGET_TIME).cast::<u64>()
        {
            // We're done so inform the element to remove this tween
            {
                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                ffi::im_element_set_displacement(
                    element,
                    tmp_2.create(|dst| {
                        copy_bytes(this.add(IM_MOUSE_OVER_MOVE_OFFSET), dst, 8);
                    }),
                );
            }
        }
    }
}

// IMMouseOverMove::onFinish
pub(crate) unsafe extern "C" fn im_mouse_over_move_on_finish(
    _this: Ptr,
    element: Ptr,
    _delta: u64,
    _draw_offset: crate::view::Components<2>,
    _guistate: Ptr,
) -> bool {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::im_element_set_displacement(
                element,
                tmp.create(|dst| {
                    (view::Components::<2>([0i32 as f32, 0i32 as f32])).store(dst);
                }),
            );
        }
        true
    }
}

// IMMouseOverShowBorder::onStart
pub(crate) unsafe extern "C" fn im_mouse_over_show_border_on_start(
    this: Ptr,
    element: Ptr,
    _delta: u64,
    _draw_offset: crate::view::Components<2>,
    _guistate: Ptr,
) {
    unsafe {
        *this
            .add(IM_MOUSE_OVER_SHOW_BORDER_ORIGINAL_BORDER_STATE)
            .cast::<bool>() = *element.add(IM_ELEMENT_BORDER).cast::<bool>();
        ffi::im_element_show_border(element);
    }
}

// IMMouseOverShowBorder::onContinue
pub(crate) unsafe extern "C" fn im_mouse_over_show_border_on_continue(
    _this: Ptr,
    _element: Ptr,
    _delta: u64,
    _draw_offset: crate::view::Components<2>,
    _guistate: Ptr,
) {
    {}
}

// IMMouseOverShowBorder::onFinish
pub(crate) unsafe extern "C" fn im_mouse_over_show_border_on_finish(
    this: Ptr,
    element: Ptr,
    _delta: u64,
    _draw_offset: crate::view::Components<2>,
    _guistate: Ptr,
) -> bool {
    unsafe {
        ffi::im_element_show_border_2(
            element,
            *this
                .add(IM_MOUSE_OVER_SHOW_BORDER_ORIGINAL_BORDER_STATE)
                .cast::<bool>(),
        );
        true
    }
}

// IMMouseOverPulseColor::IMMouseOverPulseColor
pub(crate) unsafe extern "C" fn initialize_im_mouse_over_pulse_color_im_mouse_over_pulse_color(
    this: Ptr,
    first: Ptr,
    second: Ptr,
    speed: f32,
) {
    unsafe {
        *this.add(IM_MOUSE_OVER_PULSE_COLOR_SPEED).cast::<f32>() = speed;
        {
            let tmp = std::pin::pin!(Storage::<16>::new(None));
            view::Components::<4>::load(tmp.create(|dst| {
                (view::Components::<4>([
                    ((*first.wrapping_add(0).cast::<f32>()
                        + *second.wrapping_add(0).cast::<f32>())
                        / 2.0f32),
                    ((*first.wrapping_add(4).cast::<f32>()
                        + *second.wrapping_add(4).cast::<f32>())
                        / 2.0f32),
                    ((*first.wrapping_add(8).cast::<f32>()
                        + *second.wrapping_add(8).cast::<f32>())
                        / 2.0f32),
                    ((*first.wrapping_add(12).cast::<f32>()
                        + *second.wrapping_add(12).cast::<f32>())
                        / 2.0f32),
                ]))
                .store(dst);
            }))
            .store(this.add(IM_MOUSE_OVER_PULSE_COLOR_MID_POINTS));
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
            view::Components::<4>::load(tmp_2.create(|dst| {
                (view::Components::<4>([
                    ((*first.wrapping_add(0).cast::<f32>()
                        - *second.wrapping_add(0).cast::<f32>())
                        / 2.0f32),
                    ((*first.wrapping_add(4).cast::<f32>()
                        - *second.wrapping_add(4).cast::<f32>())
                        / 2.0f32),
                    ((*first.wrapping_add(8).cast::<f32>()
                        - *second.wrapping_add(8).cast::<f32>())
                        / 2.0f32),
                    ((*first.wrapping_add(12).cast::<f32>()
                        - *second.wrapping_add(12).cast::<f32>())
                        / 2.0f32),
                ]))
                .store(dst);
            }))
            .store(this.add(IM_MOUSE_OVER_PULSE_COLOR_DIFFERENCES));
        }
    }
}

// IMMouseOverPulseColor::onStart
pub(crate) unsafe extern "C" fn im_mouse_over_pulse_color_on_start(
    this: Ptr,
    element: Ptr,
    _delta: u64,
    _draw_offset: crate::view::Components<2>,
    _guistate: Ptr,
) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<16>::new(None));
            view::Components::<4>::load(tmp.create(|dst| {
                ffi::im_element_get_color(dst, element);
            }))
            .store(this.add(IM_MOUSE_OVER_PULSE_COLOR_ORIGINAL_COLOR));
        }
        *this
            .add(IM_MOUSE_OVER_PULSE_COLOR_ELAPSED_TIME)
            .cast::<u64>() = 0i32 as u64;
    }
}

// IMMouseOverPulseColor::computeTransition
pub(crate) unsafe extern "C" fn im_mouse_over_pulse_color_compute_transition(
    this: Ptr,
    base: f32,
    range: f32,
) -> f32 {
    unsafe {
        base + ((ffi::sin(
            (((*this
                .add(IM_MOUSE_OVER_PULSE_COLOR_ELAPSED_TIME)
                .cast::<u64>() as f32) as f64)
                / (1000.0f64 * (*this.add(IM_MOUSE_OVER_PULSE_COLOR_SPEED).cast::<f32>() as f64)))
                * (2.0f64 * std::f64::consts::PI),
        ) as f32)
            * range)
    }
}

// IMMouseOverPulseColor::onContinue
pub(crate) unsafe extern "C" fn im_mouse_over_pulse_color_on_continue(
    this: Ptr,
    element: Ptr,
    delta: u64,
    _draw_offset: crate::view::Components<2>,
    _guistate: Ptr,
) {
    unsafe {
        let current_color_storage = std::pin::pin!(Storage::<16>::new(None));
        let current_color = current_color_storage.create(|dst| {
            (view::Components::<4>([
                ffi::im_mouse_over_pulse_color_compute_transition(
                    this,
                    *this
                        .add(IM_MOUSE_OVER_PULSE_COLOR_MID_POINTS)
                        .wrapping_add(0)
                        .cast::<f32>(),
                    *this
                        .add(IM_MOUSE_OVER_PULSE_COLOR_DIFFERENCES)
                        .wrapping_add(0)
                        .cast::<f32>(),
                ),
                ffi::im_mouse_over_pulse_color_compute_transition(
                    this,
                    *this
                        .add(IM_MOUSE_OVER_PULSE_COLOR_MID_POINTS)
                        .wrapping_add(4)
                        .cast::<f32>(),
                    *this
                        .add(IM_MOUSE_OVER_PULSE_COLOR_DIFFERENCES)
                        .wrapping_add(4)
                        .cast::<f32>(),
                ),
                ffi::im_mouse_over_pulse_color_compute_transition(
                    this,
                    *this
                        .add(IM_MOUSE_OVER_PULSE_COLOR_MID_POINTS)
                        .wrapping_add(8)
                        .cast::<f32>(),
                    *this
                        .add(IM_MOUSE_OVER_PULSE_COLOR_DIFFERENCES)
                        .wrapping_add(8)
                        .cast::<f32>(),
                ),
                ffi::im_mouse_over_pulse_color_compute_transition(
                    this,
                    *this
                        .add(IM_MOUSE_OVER_PULSE_COLOR_MID_POINTS)
                        .wrapping_add(12)
                        .cast::<f32>(),
                    *this
                        .add(IM_MOUSE_OVER_PULSE_COLOR_DIFFERENCES)
                        .wrapping_add(12)
                        .cast::<f32>(),
                ),
            ]))
            .store(dst);
        });
        {
            let tmp = std::pin::pin!(Storage::<16>::new(None));
            ffi::im_element_set_effect_color(
                element,
                tmp.create(|dst| {
                    copy_bytes(current_color, dst, 16);
                }),
            );
        }
        {
            let place = this.add(IM_MOUSE_OVER_PULSE_COLOR_ELAPSED_TIME);
            *place.cast::<u64>() = (*place.cast::<u64>()).wrapping_add(delta);
        };
    }
}

// IMMouseOverPulseColor::onFinish
pub(crate) unsafe extern "C" fn im_mouse_over_pulse_color_on_finish(
    _this: Ptr,
    element: Ptr,
    _delta: u64,
    _draw_offset: crate::view::Components<2>,
    _guistate: Ptr,
) -> bool {
    unsafe {
        ffi::im_element_clear_color_effect(element);
        true
    }
}

// IMMouseOverPulseBorder::IMMouseOverPulseBorder
pub(crate) unsafe extern "C" fn initialize_im_mouse_over_pulse_border_im_mouse_over_pulse_border(
    this: Ptr,
    first: Ptr,
    second: Ptr,
    speed: f32,
) {
    unsafe {
        *this.add(IM_MOUSE_OVER_PULSE_BORDER_SPEED).cast::<f32>() = speed;
        {
            let tmp = std::pin::pin!(Storage::<16>::new(None));
            view::Components::<4>::load(tmp.create(|dst| {
                (view::Components::<4>([
                    (*first.wrapping_add(0).cast::<f32>()
                        + (*second.wrapping_add(0).cast::<f32>() / 2_f32)),
                    (*first.wrapping_add(4).cast::<f32>()
                        + (*second.wrapping_add(4).cast::<f32>() / 2_f32)),
                    (*first.wrapping_add(8).cast::<f32>()
                        + (*second.wrapping_add(8).cast::<f32>() / 2_f32)),
                    (*first.wrapping_add(12).cast::<f32>()
                        + (*second.wrapping_add(12).cast::<f32>() / 2_f32)),
                ]))
                .store(dst);
            }))
            .store(this.add(IM_MOUSE_OVER_PULSE_BORDER_MID_POINTS));
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
            view::Components::<4>::load(tmp_2.create(|dst| {
                (view::Components::<4>([
                    ((*first.wrapping_add(0).cast::<f32>()
                        - *second.wrapping_add(0).cast::<f32>())
                        / 2_f32),
                    ((*first.wrapping_add(4).cast::<f32>()
                        - *second.wrapping_add(4).cast::<f32>())
                        / 2_f32),
                    ((*first.wrapping_add(8).cast::<f32>()
                        - *second.wrapping_add(8).cast::<f32>())
                        / 2_f32),
                    ((*first.wrapping_add(12).cast::<f32>()
                        - *second.wrapping_add(12).cast::<f32>())
                        / 2_f32),
                ]))
                .store(dst);
            }))
            .store(this.add(IM_MOUSE_OVER_PULSE_BORDER_DIFFERENCES));
        }
    }
}

// IMMouseOverPulseBorder::onStart
pub(crate) unsafe extern "C" fn im_mouse_over_pulse_border_on_start(
    this: Ptr,
    element: Ptr,
    _delta: u64,
    _draw_offset: crate::view::Components<2>,
    _guistate: Ptr,
) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<16>::new(None));
            view::Components::<4>::load(tmp.create(|dst| {
                ffi::im_element_get_border_color(dst, element);
            }))
            .store(this.add(IM_MOUSE_OVER_PULSE_BORDER_ORIGINAL_COLOR));
        }
        *this
            .add(IM_MOUSE_OVER_PULSE_BORDER_ELAPSED_TIME)
            .cast::<u64>() = 0i32 as u64;
    }
}

// IMMouseOverPulseBorder::computeTransition
pub(crate) unsafe extern "C" fn im_mouse_over_pulse_border_compute_transition(
    this: Ptr,
    base: f32,
    range: f32,
) -> f32 {
    unsafe {
        base + ((ffi::sin(
            (((*this
                .add(IM_MOUSE_OVER_PULSE_BORDER_ELAPSED_TIME)
                .cast::<u64>() as f32) as f64)
                / (1000.0f64 / (*this.add(IM_MOUSE_OVER_PULSE_BORDER_SPEED).cast::<f32>() as f64)))
                * (2.0f64 * std::f64::consts::PI),
        ) as f32)
            * range)
    }
}

// IMMouseOverPulseBorder::onContinue
pub(crate) unsafe extern "C" fn im_mouse_over_pulse_border_on_continue(
    this: Ptr,
    element: Ptr,
    delta: u64,
    _draw_offset: crate::view::Components<2>,
    _guistate: Ptr,
) {
    unsafe {
        let current_color_storage = std::pin::pin!(Storage::<16>::new(None));
        let current_color = current_color_storage.create(|dst| {
            (view::Components::<4>([
                ffi::im_mouse_over_pulse_border_compute_transition(
                    this,
                    *this
                        .add(IM_MOUSE_OVER_PULSE_BORDER_MID_POINTS)
                        .wrapping_add(0)
                        .cast::<f32>(),
                    *this
                        .add(IM_MOUSE_OVER_PULSE_BORDER_DIFFERENCES)
                        .wrapping_add(0)
                        .cast::<f32>(),
                ),
                ffi::im_mouse_over_pulse_border_compute_transition(
                    this,
                    *this
                        .add(IM_MOUSE_OVER_PULSE_BORDER_MID_POINTS)
                        .wrapping_add(4)
                        .cast::<f32>(),
                    *this
                        .add(IM_MOUSE_OVER_PULSE_BORDER_DIFFERENCES)
                        .wrapping_add(4)
                        .cast::<f32>(),
                ),
                ffi::im_mouse_over_pulse_border_compute_transition(
                    this,
                    *this
                        .add(IM_MOUSE_OVER_PULSE_BORDER_MID_POINTS)
                        .wrapping_add(8)
                        .cast::<f32>(),
                    *this
                        .add(IM_MOUSE_OVER_PULSE_BORDER_DIFFERENCES)
                        .wrapping_add(8)
                        .cast::<f32>(),
                ),
                ffi::im_mouse_over_pulse_border_compute_transition(
                    this,
                    *this
                        .add(IM_MOUSE_OVER_PULSE_BORDER_MID_POINTS)
                        .wrapping_add(12)
                        .cast::<f32>(),
                    *this
                        .add(IM_MOUSE_OVER_PULSE_BORDER_DIFFERENCES)
                        .wrapping_add(12)
                        .cast::<f32>(),
                ),
            ]))
            .store(dst);
        });
        {
            let tmp = std::pin::pin!(Storage::<16>::new(None));
            ffi::im_element_set_border_color(
                element,
                tmp.create(|dst| {
                    copy_bytes(current_color, dst, 16);
                }),
            );
        }
        {
            let place = this.add(IM_MOUSE_OVER_PULSE_BORDER_ELAPSED_TIME);
            *place.cast::<u64>() = (*place.cast::<u64>()).wrapping_add(delta);
        };
    }
}

// IMMouseOverPulseBorder::onFinish
pub(crate) unsafe extern "C" fn im_mouse_over_pulse_border_on_finish(
    this: Ptr,
    element: Ptr,
    _delta: u64,
    _draw_offset: crate::view::Components<2>,
    _guistate: Ptr,
) -> bool {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<16>::new(None));
            ffi::im_element_set_border_color(
                element,
                tmp.create(|dst| {
                    copy_bytes(this.add(IM_MOUSE_OVER_PULSE_BORDER_ORIGINAL_COLOR), dst, 16);
                }),
            );
        }
        true
    }
}

// IMMouseOverPulseBorderAlpha::IMMouseOverPulseBorderAlpha
pub(crate) unsafe extern "C" fn initialize_im_mouse_over_pulse_border_alpha_im_mouse_over_pulse_border_alpha(
    this: Ptr,
    lower: f32,
    upper: f32,
    speed: f32,
) {
    unsafe {
        *this
            .add(IM_MOUSE_OVER_PULSE_BORDER_ALPHA_SPEED)
            .cast::<f32>() = speed;
        *this
            .add(IM_MOUSE_OVER_PULSE_BORDER_ALPHA_MID_POINT)
            .cast::<f32>() = (lower + upper) / 2_f32;
        *this
            .add(IM_MOUSE_OVER_PULSE_BORDER_ALPHA_DIFFERENCE)
            .cast::<f32>() = (lower - upper) / 2_f32;
    }
}

// IMMouseOverPulseBorderAlpha::onStart
pub(crate) unsafe extern "C" fn im_mouse_over_pulse_border_alpha_on_start(
    this: Ptr,
    element: Ptr,
    _delta: u64,
    _draw_offset: crate::view::Components<2>,
    _guistate: Ptr,
) {
    unsafe {
        *this
            .add(IM_MOUSE_OVER_PULSE_BORDER_ALPHA_ORIGINAL_ALPHA)
            .cast::<f32>() = ffi::im_element_get_border_alpha(element);
        *this
            .add(IM_MOUSE_OVER_PULSE_BORDER_ALPHA_ELAPSED_TIME)
            .cast::<u64>() = 0i32 as u64;
    }
}

// IMMouseOverPulseBorderAlpha::computeTransition
pub(crate) unsafe extern "C" fn im_mouse_over_pulse_border_alpha_compute_transition(
    this: Ptr,
    base: f32,
    range: f32,
) -> f32 {
    unsafe {
        base + ((ffi::sin(
            (((*this
                .add(IM_MOUSE_OVER_PULSE_BORDER_ALPHA_ELAPSED_TIME)
                .cast::<u64>() as f32) as f64)
                / (1000.0f64
                    / (*this
                        .add(IM_MOUSE_OVER_PULSE_BORDER_ALPHA_SPEED)
                        .cast::<f32>() as f64)))
                * (2.0f64 * std::f64::consts::PI),
        ) as f32)
            * range)
    }
}

// IMMouseOverPulseBorderAlpha::onContinue
pub(crate) unsafe extern "C" fn im_mouse_over_pulse_border_alpha_on_continue(
    this: Ptr,
    element: Ptr,
    delta: u64,
    _draw_offset: crate::view::Components<2>,
    _guistate: Ptr,
) {
    unsafe {
        let current_alpha: f32 = ffi::im_mouse_over_pulse_border_alpha_compute_transition(
            this,
            *this
                .add(IM_MOUSE_OVER_PULSE_BORDER_ALPHA_MID_POINT)
                .cast::<f32>(),
            *this
                .add(IM_MOUSE_OVER_PULSE_BORDER_ALPHA_DIFFERENCE)
                .cast::<f32>(),
        );
        ffi::im_element_set_border_alpha(element, current_alpha);
        {
            let place = this.add(IM_MOUSE_OVER_PULSE_BORDER_ALPHA_ELAPSED_TIME);
            *place.cast::<u64>() = (*place.cast::<u64>()).wrapping_add(delta);
        };
    }
}

// IMMouseOverPulseBorderAlpha::onFinish
pub(crate) unsafe extern "C" fn im_mouse_over_pulse_border_alpha_on_finish(
    this: Ptr,
    element: Ptr,
    _delta: u64,
    _draw_offset: crate::view::Components<2>,
    _guistate: Ptr,
) -> bool {
    unsafe {
        ffi::im_element_set_border_alpha(
            element,
            *this
                .add(IM_MOUSE_OVER_PULSE_BORDER_ALPHA_ORIGINAL_ALPHA)
                .cast::<f32>(),
        );
        true
    }
}

// IMMouseOverFadeIn::IMMouseOverFadeIn
pub(crate) unsafe extern "C" fn initialize_im_mouse_over_fade_in_im_mouse_over_fade_in(
    this: Ptr,
    time: u64,
    tweener: u32,
    target_alpha: f32,
) {
    unsafe {
        *this.add(IM_MOUSE_OVER_FADE_IN_ELAPSED).cast::<u64>() = 0i32 as u64;
        *this.add(IM_MOUSE_OVER_FADE_IN_TARGET_ALPHA).cast::<f32>() = target_alpha;
        *this.add(IM_MOUSE_OVER_FADE_IN_TWEEN_TYPE).cast::<u32>() = tweener;
        *this.add(IM_MOUSE_OVER_FADE_IN_TWEENER).cast::<Ptr>() =
            ffi::get_tween_instance(*this.add(IM_MOUSE_OVER_FADE_IN_TWEEN_TYPE).cast::<u32>());
        *this.add(IM_MOUSE_OVER_FADE_IN_TARGET_TIME).cast::<u64>() = time;
        ffi::im_tween_compute(
            *this.add(IM_MOUSE_OVER_FADE_IN_TWEENER).cast::<Ptr>(),
            0.0f32,
            0.0f32,
            1.0f32,
            *this.add(IM_MOUSE_OVER_FADE_IN_TARGET_TIME).cast::<u64>() as f32,
        );
    }
}

// IMMouseOverFadeIn::onStart
pub(crate) unsafe extern "C" fn im_mouse_over_fade_in_on_start(
    this: Ptr,
    _element: Ptr,
    _delta: u64,
    _draw_offset: crate::view::Components<2>,
    _guistate: Ptr,
) {
    unsafe {
        *this.add(IM_MOUSE_OVER_FADE_IN_ELAPSED).cast::<u64>() = 0i32 as u64;
    }
}

// IMMouseOverFadeIn::onContinue
pub(crate) unsafe extern "C" fn im_mouse_over_fade_in_on_continue(
    this: Ptr,
    element: Ptr,
    delta: u64,
    _draw_offset: crate::view::Components<2>,
    _guistate: Ptr,
) {
    unsafe {
        if *this.add(IM_MOUSE_OVER_FADE_IN_ELAPSED).cast::<u64>()
            > *this.add(IM_MOUSE_OVER_FADE_IN_TARGET_TIME).cast::<u64>()
        {
            *this.add(IM_MOUSE_OVER_FADE_IN_ELAPSED).cast::<u64>() =
                *this.add(IM_MOUSE_OVER_FADE_IN_TARGET_TIME).cast::<u64>();
        }
        let new_value: f32 = ffi::im_tween_compute(
            *this.add(IM_MOUSE_OVER_FADE_IN_TWEENER).cast::<Ptr>(),
            *this.add(IM_MOUSE_OVER_FADE_IN_ELAPSED).cast::<u64>() as f32,
            0.0f32,
            *this.add(IM_MOUSE_OVER_FADE_IN_TARGET_ALPHA).cast::<f32>(),
            *this.add(IM_MOUSE_OVER_FADE_IN_TARGET_TIME).cast::<u64>() as f32,
        );
        ffi::im_element_set_effect_alpha(element, new_value);
        {
            let place = this.add(IM_MOUSE_OVER_FADE_IN_ELAPSED);
            *place.cast::<u64>() = (*place.cast::<u64>()).wrapping_add(delta);
        };
    }
}

// IMMouseOverFadeIn::onFinish
pub(crate) unsafe extern "C" fn im_mouse_over_fade_in_on_finish(
    _this: Ptr,
    element: Ptr,
    _delta: u64,
    _draw_offset: crate::view::Components<2>,
    _guistate: Ptr,
) -> bool {
    unsafe {
        ffi::im_element_clear_color_effect(element);
        true
    }
}

// IMFixedMessageOnMouseOver::IMFixedMessageOnMouseOver
pub(crate) unsafe extern "C" fn initialize_im_fixed_message_on_mouse_over_im_fixed_message_on_mouse_over(
    this: Ptr,
    enter_message: Ptr,
    over_message: Ptr,
    leave_message: Ptr,
) {
    unsafe {
        *this
            .add(IM_FIXED_MESSAGE_ON_MOUSE_OVER_ENTER_MESSAGE)
            .cast::<Ptr>() = enter_message;
        *this
            .add(IM_FIXED_MESSAGE_ON_MOUSE_OVER_OVER_MESSAGE)
            .cast::<Ptr>() = over_message;
        *this
            .add(IM_FIXED_MESSAGE_ON_MOUSE_OVER_LEAVE_MESSAGE)
            .cast::<Ptr>() = leave_message;
    }
}

// IMFixedMessageOnMouseOver::onStart
pub(crate) unsafe extern "C" fn im_fixed_message_on_mouse_over_on_start(
    this: Ptr,
    element: Ptr,
    _delta: u64,
    _draw_offset: crate::view::Components<2>,
    _guistate: Ptr,
) {
    unsafe {
        if *this
            .add(IM_FIXED_MESSAGE_ON_MOUSE_OVER_ENTER_MESSAGE)
            .cast::<Ptr>()
            != NULL
        {
            crate::gui::imui::message::add_ref(
                *this
                    .add(IM_FIXED_MESSAGE_ON_MOUSE_OVER_ENTER_MESSAGE)
                    .cast::<Ptr>(),
            );
            ffi::im_element_send_message(
                element,
                *this
                    .add(IM_FIXED_MESSAGE_ON_MOUSE_OVER_ENTER_MESSAGE)
                    .cast::<Ptr>(),
            );
        }
    }
}

// IMFixedMessageOnMouseOver::onContinue
pub(crate) unsafe extern "C" fn im_fixed_message_on_mouse_over_on_continue(
    this: Ptr,
    element: Ptr,
    _delta: u64,
    _draw_offset: crate::view::Components<2>,
    _guistate: Ptr,
) {
    unsafe {
        if *this
            .add(IM_FIXED_MESSAGE_ON_MOUSE_OVER_OVER_MESSAGE)
            .cast::<Ptr>()
            != NULL
        {
            crate::gui::imui::message::add_ref(
                *this
                    .add(IM_FIXED_MESSAGE_ON_MOUSE_OVER_OVER_MESSAGE)
                    .cast::<Ptr>(),
            );
            ffi::im_element_send_message(
                element,
                *this
                    .add(IM_FIXED_MESSAGE_ON_MOUSE_OVER_OVER_MESSAGE)
                    .cast::<Ptr>(),
            );
        }
    }
}

// IMFixedMessageOnMouseOver::onFinish
pub(crate) unsafe extern "C" fn im_fixed_message_on_mouse_over_on_finish(
    this: Ptr,
    element: Ptr,
    _delta: u64,
    _draw_offset: crate::view::Components<2>,
    _guistate: Ptr,
) -> bool {
    unsafe {
        if *this
            .add(IM_FIXED_MESSAGE_ON_MOUSE_OVER_LEAVE_MESSAGE)
            .cast::<Ptr>()
            != NULL
        {
            crate::gui::imui::message::add_ref(
                *this
                    .add(IM_FIXED_MESSAGE_ON_MOUSE_OVER_LEAVE_MESSAGE)
                    .cast::<Ptr>(),
            );
            ffi::im_element_send_message(
                element,
                *this
                    .add(IM_FIXED_MESSAGE_ON_MOUSE_OVER_LEAVE_MESSAGE)
                    .cast::<Ptr>(),
            );
        }
        true
    }
}

// IMFixedMessageOnClick::IMFixedMessageOnClick
pub(crate) unsafe extern "C" fn initialize_im_fixed_message_on_click_im_fixed_message_on_click(
    this: Ptr,
    message_name: Ptr,
) {
    unsafe {
        *this
            .add(IM_FIXED_MESSAGE_ON_CLICK_THE_MESSAGE)
            .cast::<Ptr>() = crate::gui::imui::message::create(message_name);
    }
}

// IMFixedMessageOnClick::IMFixedMessageOnClick
pub(crate) unsafe extern "C" fn initialize_im_fixed_message_on_click_im_fixed_message_on_click_2(
    this: Ptr,
    message_name: Ptr,
    param: i32,
) {
    unsafe {
        *this
            .add(IM_FIXED_MESSAGE_ON_CLICK_THE_MESSAGE)
            .cast::<Ptr>() = crate::gui::imui::message::make_int(message_name, param);
    }
}

// IMFixedMessageOnClick::IMFixedMessageOnClick
pub(crate) unsafe extern "C" fn initialize_im_fixed_message_on_click_im_fixed_message_on_click_3(
    this: Ptr,
    message_name: Ptr,
    param: Ptr,
) {
    unsafe {
        *this
            .add(IM_FIXED_MESSAGE_ON_CLICK_THE_MESSAGE)
            .cast::<Ptr>() = crate::gui::imui::message::make_string(message_name, param);
    }
}

// IMFixedMessageOnClick::IMFixedMessageOnClick
pub(crate) unsafe extern "C" fn initialize_im_fixed_message_on_click_im_fixed_message_on_click_4(
    this: Ptr,
    message_name: Ptr,
    param: f32,
) {
    unsafe {
        *this
            .add(IM_FIXED_MESSAGE_ON_CLICK_THE_MESSAGE)
            .cast::<Ptr>() = crate::gui::imui::message::make_float(message_name, param);
    }
}

// IMFixedMessageOnClick::IMFixedMessageOnClick
pub(crate) unsafe extern "C" fn initialize_im_fixed_message_on_click_im_fixed_message_on_click_5(
    this: Ptr,
    message: Ptr,
) {
    unsafe {
        *this
            .add(IM_FIXED_MESSAGE_ON_CLICK_THE_MESSAGE)
            .cast::<Ptr>() = message;
    }
}

// IMFixedMessageOnClick::onUp
pub(crate) unsafe extern "C" fn im_fixed_message_on_click_on_up(
    this: Ptr,
    element: Ptr,
    _delta: u64,
    _draw_offset: crate::view::Components<2>,
    _guistate: Ptr,
) -> bool {
    unsafe {
        if !(*this
            .add(IM_FIXED_MESSAGE_ON_CLICK_THE_MESSAGE)
            .cast::<Ptr>())
        .is_null()
        {
            crate::gui::imui::message::add_ref(
                *this
                    .add(IM_FIXED_MESSAGE_ON_CLICK_THE_MESSAGE)
                    .cast::<Ptr>(),
            );
            ffi::im_element_send_message(
                element,
                *this
                    .add(IM_FIXED_MESSAGE_ON_CLICK_THE_MESSAGE)
                    .cast::<Ptr>(),
            );
        }
        true
    }
}

// IMMouseOverSound::IMMouseOverSound
pub(crate) unsafe extern "C" fn initialize_im_mouse_over_sound_im_mouse_over_sound(
    this: Ptr,
    audio_file: Ptr,
) {
    unsafe {
        ffi::basic_string_assign(this.add(IM_MOUSE_OVER_SOUND_AUDIO_FILE), audio_file);
    }
}

// IMMouseOverSound::onStart
pub(crate) unsafe extern "C" fn im_mouse_over_sound_on_start(
    this: Ptr,
    _element: Ptr,
    _delta: u64,
    _draw_offset: crate::view::Components<2>,
    _guistate: Ptr,
) {
    unsafe {
        let sgr_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
        let sgr = sgr_storage.create(|dst| {
            ffi::asset_manager_load_sync(
                dst,
                ffi::engine_get_asset_manager(ffi::engine_instance()),
                this.add(IM_MOUSE_OVER_SOUND_AUDIO_FILE),
            );
        });
        let sgpi_storage =
            std::pin::pin!(Storage::<208>::new(Some(ffi::drop_sound_group_play_info)));
        let sgpi = {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            sgpi_storage.create(|dst| {
                ffi::init_sound_group_play_info(
                    dst,
                    ffi::asset_ref_star(sgr),
                    tmp.create(|dst| {
                        (view::Components::<3>::splat(0.0f32)).store(dst);
                    }),
                );
            })
        };
        *sgpi.add(SOUND_GROUP_PLAY_INFO_FLAGS).cast::<u8>() =
            ((*sgpi.add(SOUND_GROUP_PLAY_INFO_FLAGS).cast::<u8>() as i32) | (K_RELATIVE as i32))
                as u8;
        let audio_handle: i32 = ffi::threaded_sound_create_handle(
            ffi::engine_get_sound(ffi::engine_instance()),
            c_text(c"onStart"),
        ) as i32;
        {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::threaded_sound_play_group(
                ffi::engine_get_sound(ffi::engine_instance()),
                tmp_2.put(audio_handle as u64),
                sgpi,
            );
        }
    }
}

// IMMouseOverSound::onContinue
pub(crate) unsafe extern "C" fn im_mouse_over_sound_on_continue(
    _this: Ptr,
    _element: Ptr,
    _delta: u64,
    _draw_offset: crate::view::Components<2>,
    _guistate: Ptr,
) {
    {}
}

// IMMouseOverSound::onFinish
pub(crate) unsafe extern "C" fn im_mouse_over_sound_on_finish(
    _this: Ptr,
    _element: Ptr,
    _delta: u64,
    _draw_offset: crate::view::Components<2>,
    _guistate: Ptr,
) -> bool {
    true
}

// IMSoundOnClick::IMSoundOnClick
pub(crate) unsafe extern "C" fn initialize_im_sound_on_click_im_sound_on_click(
    this: Ptr,
    audio_file: Ptr,
) {
    unsafe {
        ffi::basic_string_assign(this.add(IM_SOUND_ON_CLICK_AUDIO_FILE), audio_file);
    }
}

// IMSoundOnClick::onUp
pub(crate) unsafe extern "C" fn im_sound_on_click_on_up(
    this: Ptr,
    _element: Ptr,
    _delta: u64,
    _draw_offset: crate::view::Components<2>,
    _guistate: Ptr,
) -> bool {
    unsafe {
        let sgr_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
        let sgr = sgr_storage.create(|dst| {
            ffi::asset_manager_load_sync(
                dst,
                ffi::engine_get_asset_manager(ffi::engine_instance()),
                this.add(IM_SOUND_ON_CLICK_AUDIO_FILE),
            );
        });
        let sgpi_storage =
            std::pin::pin!(Storage::<208>::new(Some(ffi::drop_sound_group_play_info)));
        let sgpi = {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            sgpi_storage.create(|dst| {
                ffi::init_sound_group_play_info(
                    dst,
                    ffi::asset_ref_star(sgr),
                    tmp.create(|dst| {
                        (view::Components::<3>::splat(0.0f32)).store(dst);
                    }),
                );
            })
        };
        *sgpi.add(SOUND_GROUP_PLAY_INFO_FLAGS).cast::<u8>() =
            ((*sgpi.add(SOUND_GROUP_PLAY_INFO_FLAGS).cast::<u8>() as i32) | (K_RELATIVE as i32))
                as u8;
        let audio_handle: i32 = ffi::threaded_sound_create_handle(
            ffi::engine_get_sound(ffi::engine_instance()),
            c_text(c"onUp"),
        ) as i32;
        {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::threaded_sound_play_group(
                ffi::engine_get_sound(ffi::engine_instance()),
                tmp_2.put(audio_handle as u64),
                sgpi,
            );
        }
        true
    }
}

// IMFuncOnClick::IMFuncOnClick
pub(crate) unsafe extern "C" fn initialize_im_func_on_click_im_func_on_click(this: Ptr, func: Ptr) {
    unsafe {
        ffi::as_i_script_function_add_ref(func);
        *this.add(IM_FUNC_ON_CLICK_FUNC).cast::<Ptr>() = func;
    }
}

// IMFuncOnClick::onUp
pub(crate) unsafe extern "C" fn im_func_on_click_on_up(
    this: Ptr,
    _element: Ptr,
    _delta: u64,
    _draw_offset: crate::view::Components<2>,
    _guistate: Ptr,
) -> bool {
    unsafe {
        let ctx: Ptr = ffi::as_i_script_engine_create_context(
            ffi::as_i_script_function_get_engine(*this.add(IM_FUNC_ON_CLICK_FUNC).cast::<Ptr>()),
        );
        ffi::as_i_script_context_prepare(ctx, *this.add(IM_FUNC_ON_CLICK_FUNC).cast::<Ptr>());
        let r: i32 = ffi::as_i_script_context_execute(ctx);
        if r != (AS_EXECUTION_FINISHED as i32) {
            {
                crate::logging::Line::new(ERROR, b"__", b"im_behaviors.cpp", 693)
                    .bytes(b"There was an issue executing an IMFuncOnClick function! Error code: ")
                    .number((r) as i32)
                    .newline();
            }
        }
        ffi::as_i_script_context_release(ctx);
        true
    }
}
