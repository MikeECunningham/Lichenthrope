//! GUI/IMUI/im_element from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: im_element.cpp
//      Developer: Wolfire Games LLC
//    Description: Base class for all AdHoc Gui elements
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
#[path = "bindings/im_element.rs"]
mod ffi;
use crate::{NULL, Ptr, Storage, c_text, copy_bytes, view};

pub(super) const IM_ELEMENT_CONTROLLER: i32 = 56;

pub(super) unsafe extern "C" fn send_mouse_down_to_children(this: Ptr, send: bool) {
    unsafe {
        this.add(IM_ELEMENT_MOUSE_DOWN_FOR_CHILDREN)
            .cast::<bool>()
            .write(send);
    }
}
pub(super) unsafe extern "C" fn send_mouse_over_to_children(this: Ptr, send: bool) {
    unsafe {
        this.add(IM_ELEMENT_MOUSE_OVER_FOR_CHILDREN)
            .cast::<bool>()
            .write(send);
    }
}

const IM_ELEMENT_Z_ORDERING: usize = 112;
pub(super) const IM_ELEMENT_PARENT: usize = 152;
const IM_ELEMENT_OWNER: usize = 160;
const IM_ELEMENT_NUM_BEHAVIORS: usize = 168;
const IM_ELEMENT_SHOW: usize = 320;
const IM_ELEMENT_SHOULD_CLIP: usize = 321;
const IM_ELEMENT_IS_COLOR_EFFECTED: usize = 356;
const IM_ELEMENT_BORDER: usize = 357;
const IM_ELEMENT_BORDER_SIZE: usize = 360;
const IM_ELEMENT_MOUSE_OVER: usize = 380;
const IM_ELEMENT_MOUSE_CLICKING: usize = 381;
const IM_ELEMENT_MOUSE_DOWN_FOR_CHILDREN: usize = 382;
const IM_ELEMENT_MOUSE_OVER_FOR_CHILDREN: usize = 383;
pub(super) const IM_ELEMENT_REF_COUNT: usize = 384;
const IM_ELEMENT_PAUSE_BEHAVIORS: usize = 388;
const IM_ELEMENT_SCRIPT_MOUSE_OVER: usize = 389;
const IM_ELEMENT_NAME: usize = 120;
const IM_ELEMENT_COLOR: usize = 324;
const IM_ELEMENT_EFFECT_COLOR: usize = 340;
const IM_ELEMENT_BORDER_COLOR: usize = 364;
const IM_ELEMENT_DRAW_DISPLACEMENT: usize = 24;
const IM_ELEMENT_PADDING_L: usize = 48;
const IM_ELEMENT_PADDING_U: usize = 40;
const IM_ELEMENT_SIZE: usize = 8;
const IM_ELEMENT_PADDING_R: usize = 52;
const IM_ELEMENT_PADDING_D: usize = 44;
const SCREEN_METRICS_GU_ITO_SCREEN_X_SCALE: usize = 32;
const IM_ELEMENT_LAST_DRAW_OFFSET: usize = 32;
const IM_ELEMENT_UPDATE_BEHAVIORS: usize = 176;
const PAIR_SECOND: usize = 32;
const IM_UPDATE_BEHAVIOR_INITIALIZED: usize = 8;
const IM_ELEMENT_MOUSE_OVER_BEHAVIORS: usize = 224;
const PAIR_SECOND_2: usize = 32;
const IM_ELEMENT_LEFT_MOUSE_CLICK_BEHAVIORS: usize = 272;
const PAIR_SECOND_3: usize = 32;
const PAIR_FIRST: usize = 0;
const GUI_STATE_MOUSE_POSITION: usize = 0;
const GUI_STATE_INHERITED_MOUSE_OVER: usize = 12;
const PAIR_FIRST_2: usize = 0;
const GUI_STATE_LEFT_MOUSE_STATE: usize = 8;
const GUI_STATE_CLICK_HANDLED: usize = 20;
const GUI_STATE_INHERITED_MOUSE_DOWN: usize = 13;
const GUI_STATE_INHERITED_MOUSE_STATE: usize = 16;
const PAIR_FIRST_3: usize = 0;
const IM_ELEMENT_DEFAULT_SIZE: usize = 16;
const ERROR: u32 = 16u32;
const K_MOUSE_STILL_UP: u32 = 2u32;
const K_MOUSE_DOWN: u32 = 1u32;
const K_MOUSE_STILL_DOWN: u32 = 3u32;
const K_MOUSE_UP: u32 = 0u32;
const FATAL: u32 = 32u32;

use crate::view::nodes::{Field, Ordered, Text, Word};
type Behaviors = Ordered<Text, Word>;

const BEHAVIOR_MAPS: [usize; 3] = [
    IM_ELEMENT_UPDATE_BEHAVIORS,
    IM_ELEMENT_MOUSE_OVER_BEHAVIORS,
    IM_ELEMENT_LEFT_MOUSE_CLICK_BEHAVIORS,
];

// IMElement::IMElement
pub(crate) unsafe extern "C" fn initialize_im_element_im_element(this: Ptr, name: Ptr) {
    unsafe {
        this.write_bytes(0, 392);
        this.cast::<*const ()>().write(VIRTUALS);
        for at in [IM_ELEMENT_SIZE, IM_ELEMENT_DEFAULT_SIZE] {
            view::Components::<2>::splat(-1.0).store(this.add(at));
        }
        super::message::initialize_controller(this.add(IM_ELEMENT_CONTROLLER as usize));
        crate::text::empty(this.add(IM_ELEMENT_NAME));
        for at in BEHAVIOR_MAPS {
            Behaviors::init(this.add(at));
        }
        for at in [
            IM_ELEMENT_COLOR,
            IM_ELEMENT_EFFECT_COLOR,
            IM_ELEMENT_BORDER_COLOR,
        ] {
            view::Components::<4>::splat(1.0).store(this.add(at));
        }
        *this.add(IM_ELEMENT_Z_ORDERING).cast::<i32>() = 1i32;
        *this.add(IM_ELEMENT_PARENT).cast::<Ptr>() = NULL;
        *this.add(IM_ELEMENT_OWNER).cast::<Ptr>() = NULL;
        *this.add(IM_ELEMENT_NUM_BEHAVIORS).cast::<i32>() = 0i32;
        *this.add(IM_ELEMENT_SHOW).cast::<bool>() = true;
        *this.add(IM_ELEMENT_SHOULD_CLIP).cast::<bool>() = true;
        *this.add(IM_ELEMENT_IS_COLOR_EFFECTED).cast::<bool>() = false;
        *this.add(IM_ELEMENT_BORDER).cast::<bool>() = false;
        *this.add(IM_ELEMENT_BORDER_SIZE).cast::<f32>() = 1_f32;
        *this.add(IM_ELEMENT_MOUSE_OVER).cast::<bool>() = false;
        *this.add(IM_ELEMENT_MOUSE_CLICKING).cast::<bool>() = false;
        *this.add(IM_ELEMENT_MOUSE_DOWN_FOR_CHILDREN).cast::<bool>() = false;
        *this.add(IM_ELEMENT_MOUSE_OVER_FOR_CHILDREN).cast::<bool>() = false;
        *this.add(IM_ELEMENT_REF_COUNT).cast::<i32>() = 1i32;
        *this.add(IM_ELEMENT_PAUSE_BEHAVIORS).cast::<bool>() = false;
        *this.add(IM_ELEMENT_SCRIPT_MOUSE_OVER).cast::<bool>() = false;
        ffi::basic_string_assign(this.add(IM_ELEMENT_NAME), name);
        ffi::im_element_set_padding(
            this,
            0.0f64 as f32,
            0.0f64 as f32,
            0.0f64 as f32,
            0.0f64 as f32,
        );
        ffi::im_events_register_listener(ffi::global_imevents(), this);
    }
}

// IMElement::AddRef
pub(crate) unsafe extern "C" fn im_element_add_ref(this: Ptr) {
    unsafe {
        // Increase the reference counter
        {
            let place = this.add(IM_ELEMENT_REF_COUNT);
            *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
        };
    }
}

// IMElement::Release
pub(crate) unsafe extern "C" fn im_element_release(this: Ptr) {
    unsafe {
        {
            let place = this.add(IM_ELEMENT_REF_COUNT);
            *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_sub(1i32);
        };
        // Decrease ref count and delete if it reaches 0
        if *this.add(IM_ELEMENT_REF_COUNT).cast::<i32>() == 0i32 {
            {
                let range2: Ptr = ffi::global_deletion_schedule();
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range2).last);
                });
                while view::cursor(begin2) != view::cursor(end2) {
                    {
                        let element: Ptr = *view::cursor(begin2).cast::<Ptr>();
                        {
                            if element == this {
                                return;
                            }
                        }
                    }
                    view::advance_cursor(begin2, 8);
                }
            }
            {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                ffi::vector_push_back(ffi::global_deletion_schedule(), tmp.put(this));
            }
        } else {
            if *this.add(IM_ELEMENT_REF_COUNT).cast::<i32>() < 0i32 {
                {
                    crate::logging::Line::new(ERROR, b"__", b"im_element.cpp", 90)
                        .bytes(b"Negative refcount")
                        .newline();
                }
            }
        }
    }
}

// IMElement::getElementTypeName
pub(crate) unsafe extern "C" fn im_element_get_element_type_name(output: Ptr, _this: Ptr) -> Ptr {
    unsafe {
        ffi::init_basic_string(output, c_text(c"Element"));
        output
    }
}

// IMElement::setOwnerParent
pub(crate) unsafe extern "C" fn im_element_set_owner_parent(this: Ptr, owner: Ptr, parent: Ptr) {
    unsafe {
        *this.add(IM_ELEMENT_OWNER).cast::<Ptr>() = owner;
        *this.add(IM_ELEMENT_PARENT).cast::<Ptr>() = parent;
    }
}

// IMElement::setColor
pub(crate) unsafe extern "C" fn im_element_set_color(
    this: Ptr,
    mut color: crate::view::Components<4>,
) {
    let color = (&raw mut color).cast::<u8>();
    unsafe {
        view::Components::<4>::load(color).store(this.add(IM_ELEMENT_COLOR));
    }
}

// IMElement::getColor
pub(crate) unsafe extern "C" fn im_element_get_color(this: Ptr) -> crate::view::Components<4> {
    unsafe {
        if *this.add(IM_ELEMENT_IS_COLOR_EFFECTED).cast::<bool>() {
            crate::view::Components::<4>::load(this.add(IM_ELEMENT_EFFECT_COLOR))
        } else {
            crate::view::Components::<4>::load(this.add(IM_ELEMENT_COLOR))
        }
    }
}

// IMElement::getBaseColor
pub(crate) unsafe extern "C" fn im_element_get_base_color(this: Ptr) -> crate::view::Components<4> {
    unsafe { crate::view::Components::<4>::load(this.add(IM_ELEMENT_COLOR)) }
}

// IMElement::setEffectColor
pub(crate) unsafe extern "C" fn im_element_set_effect_color(
    this: Ptr,
    mut color: crate::view::Components<4>,
) {
    let color = (&raw mut color).cast::<u8>();
    unsafe {
        *this.add(IM_ELEMENT_IS_COLOR_EFFECTED).cast::<bool>() = true;
        view::Components::<4>::load(color).store(this.add(IM_ELEMENT_EFFECT_COLOR));
    }
}

// IMElement::getEffectColor
pub(crate) unsafe extern "C" fn im_element_get_effect_color(
    this: Ptr,
) -> crate::view::Components<4> {
    unsafe {
        if !(*this.add(IM_ELEMENT_IS_COLOR_EFFECTED).cast::<bool>()) {
            return crate::view::Components::<4>::load(this.add(IM_ELEMENT_COLOR));
        }
        crate::view::Components::<4>::load(this.add(IM_ELEMENT_EFFECT_COLOR))
    }
}

// IMElement::clearColorEffect
pub(crate) unsafe extern "C" fn im_element_clear_color_effect(this: Ptr) {
    unsafe {
        *this.add(IM_ELEMENT_IS_COLOR_EFFECTED).cast::<bool>() = false;
    }
}

// IMElement::setR
pub(crate) unsafe extern "C" fn im_element_set_r(this: Ptr, value: f32) {
    unsafe {
        *this.add(IM_ELEMENT_COLOR).wrapping_add(0).cast::<f32>() = value;
    }
}

// IMElement::getR
pub(crate) unsafe extern "C" fn im_element_get_r(this: Ptr) -> f32 {
    unsafe { *this.add(IM_ELEMENT_COLOR).wrapping_add(0).cast::<f32>() }
}

// IMElement::setG
pub(crate) unsafe extern "C" fn im_element_set_g(this: Ptr, value: f32) {
    unsafe {
        *this.add(IM_ELEMENT_COLOR).wrapping_add(4).cast::<f32>() = value;
    }
}

// IMElement::getG
pub(crate) unsafe extern "C" fn im_element_get_g(this: Ptr) -> f32 {
    unsafe { *this.add(IM_ELEMENT_COLOR).wrapping_add(4).cast::<f32>() }
}

// IMElement::setB
pub(crate) unsafe extern "C" fn im_element_set_b(this: Ptr, value: f32) {
    unsafe {
        *this.add(IM_ELEMENT_COLOR).wrapping_add(8).cast::<f32>() = value;
    }
}

// IMElement::getB
pub(crate) unsafe extern "C" fn im_element_get_b(this: Ptr) -> f32 {
    unsafe { *this.add(IM_ELEMENT_COLOR).wrapping_add(4).cast::<f32>() }
}

// IMElement::setAlpha
pub(crate) unsafe extern "C" fn im_element_set_alpha(this: Ptr, value: f32) {
    unsafe {
        *this.add(IM_ELEMENT_COLOR).wrapping_add(12).cast::<f32>() = value;
    }
}

// IMElement::getAlpha
pub(crate) unsafe extern "C" fn im_element_get_alpha(this: Ptr) -> f32 {
    unsafe { *this.add(IM_ELEMENT_COLOR).wrapping_add(12).cast::<f32>() }
}

// IMElement::setEffectR
pub(crate) unsafe extern "C" fn im_element_set_effect_r(this: Ptr, value: f32) {
    unsafe {
        if !(*this.add(IM_ELEMENT_IS_COLOR_EFFECTED).cast::<bool>()) {
            view::Components::<4>::load(this.add(IM_ELEMENT_COLOR))
                .store(this.add(IM_ELEMENT_EFFECT_COLOR));
        }
        *this.add(IM_ELEMENT_IS_COLOR_EFFECTED).cast::<bool>() = true;
        *this
            .add(IM_ELEMENT_EFFECT_COLOR)
            .wrapping_add(0)
            .cast::<f32>() = value;
    }
}

// IMElement::getEffectR
pub(crate) unsafe extern "C" fn im_element_get_effect_r(this: Ptr) -> f32 {
    unsafe {
        if !(*this.add(IM_ELEMENT_IS_COLOR_EFFECTED).cast::<bool>()) {
            *this.add(IM_ELEMENT_COLOR).wrapping_add(0).cast::<f32>()
        } else {
            *this
                .add(IM_ELEMENT_EFFECT_COLOR)
                .wrapping_add(0)
                .cast::<f32>()
        }
    }
}

// IMElement::clearEffectR
pub(crate) unsafe extern "C" fn im_element_clear_effect_r(this: Ptr) {
    unsafe {
        *this.add(IM_ELEMENT_IS_COLOR_EFFECTED).cast::<bool>() = false;
        *this
            .add(IM_ELEMENT_EFFECT_COLOR)
            .wrapping_add(0)
            .cast::<f32>() = *this.add(IM_ELEMENT_COLOR).wrapping_add(0).cast::<f32>();
    }
}

// IMElement::setEffectG
pub(crate) unsafe extern "C" fn im_element_set_effect_g(this: Ptr, value: f32) {
    unsafe {
        if !(*this.add(IM_ELEMENT_IS_COLOR_EFFECTED).cast::<bool>()) {
            view::Components::<4>::load(this.add(IM_ELEMENT_COLOR))
                .store(this.add(IM_ELEMENT_EFFECT_COLOR));
        }
        *this.add(IM_ELEMENT_IS_COLOR_EFFECTED).cast::<bool>() = true;
        *this
            .add(IM_ELEMENT_EFFECT_COLOR)
            .wrapping_add(4)
            .cast::<f32>() = value;
    }
}

// IMElement::getEffectG
pub(crate) unsafe extern "C" fn im_element_get_effect_g(this: Ptr) -> f32 {
    unsafe {
        if !(*this.add(IM_ELEMENT_IS_COLOR_EFFECTED).cast::<bool>()) {
            *this.add(IM_ELEMENT_COLOR).wrapping_add(4).cast::<f32>()
        } else {
            *this
                .add(IM_ELEMENT_EFFECT_COLOR)
                .wrapping_add(4)
                .cast::<f32>()
        }
    }
}

// IMElement::clearEffectG
pub(crate) unsafe extern "C" fn im_element_clear_effect_g(this: Ptr) {
    unsafe {
        *this.add(IM_ELEMENT_IS_COLOR_EFFECTED).cast::<bool>() = false;
        *this
            .add(IM_ELEMENT_EFFECT_COLOR)
            .wrapping_add(4)
            .cast::<f32>() = *this.add(IM_ELEMENT_COLOR).wrapping_add(4).cast::<f32>();
    }
}

// IMElement::setEffectB
pub(crate) unsafe extern "C" fn im_element_set_effect_b(this: Ptr, value: f32) {
    unsafe {
        if !(*this.add(IM_ELEMENT_IS_COLOR_EFFECTED).cast::<bool>()) {
            view::Components::<4>::load(this.add(IM_ELEMENT_COLOR))
                .store(this.add(IM_ELEMENT_EFFECT_COLOR));
        }
        *this.add(IM_ELEMENT_IS_COLOR_EFFECTED).cast::<bool>() = true;
        *this
            .add(IM_ELEMENT_EFFECT_COLOR)
            .wrapping_add(8)
            .cast::<f32>() = value;
    }
}

// IMElement::getEffectB
pub(crate) unsafe extern "C" fn im_element_get_effect_b(this: Ptr) -> f32 {
    unsafe {
        if !(*this.add(IM_ELEMENT_IS_COLOR_EFFECTED).cast::<bool>()) {
            *this.add(IM_ELEMENT_COLOR).wrapping_add(8).cast::<f32>()
        } else {
            *this
                .add(IM_ELEMENT_EFFECT_COLOR)
                .wrapping_add(8)
                .cast::<f32>()
        }
    }
}

// IMElement::clearEffectB
pub(crate) unsafe extern "C" fn im_element_clear_effect_b(this: Ptr) {
    unsafe {
        *this.add(IM_ELEMENT_IS_COLOR_EFFECTED).cast::<bool>() = false;
        *this
            .add(IM_ELEMENT_EFFECT_COLOR)
            .wrapping_add(8)
            .cast::<f32>() = *this.add(IM_ELEMENT_COLOR).wrapping_add(8).cast::<f32>();
    }
}

// IMElement::setEffectAlpha
pub(crate) unsafe extern "C" fn im_element_set_effect_alpha(this: Ptr, value: f32) {
    unsafe {
        if !(*this.add(IM_ELEMENT_IS_COLOR_EFFECTED).cast::<bool>()) {
            view::Components::<4>::load(this.add(IM_ELEMENT_COLOR))
                .store(this.add(IM_ELEMENT_EFFECT_COLOR));
        }
        *this.add(IM_ELEMENT_IS_COLOR_EFFECTED).cast::<bool>() = true;
        *this
            .add(IM_ELEMENT_EFFECT_COLOR)
            .wrapping_add(12)
            .cast::<f32>() = value;
    }
}

// IMElement::getEffectAlpha
pub(crate) unsafe extern "C" fn im_element_get_effect_alpha(this: Ptr) -> f32 {
    unsafe {
        if !(*this.add(IM_ELEMENT_IS_COLOR_EFFECTED).cast::<bool>()) {
            *this.add(IM_ELEMENT_COLOR).wrapping_add(8).cast::<f32>()
        } else {
            *this
                .add(IM_ELEMENT_EFFECT_COLOR)
                .wrapping_add(8)
                .cast::<f32>()
        }
    }
}

// IMElement::clearEffectAlpha
pub(crate) unsafe extern "C" fn im_element_clear_effect_alpha(this: Ptr) {
    unsafe {
        *this.add(IM_ELEMENT_IS_COLOR_EFFECTED).cast::<bool>() = false;
        view::Components::<4>::load(this.add(IM_ELEMENT_COLOR))
            .store(this.add(IM_ELEMENT_EFFECT_COLOR));
    }
}

// IMElement::showBorder
pub(crate) unsafe extern "C" fn im_element_show_border(this: Ptr, border: bool) {
    unsafe {
        *this.add(IM_ELEMENT_BORDER).cast::<bool>() = border;
    }
}

// IMElement::setBorderSize
pub(crate) unsafe extern "C" fn im_element_set_border_size(this: Ptr, border_size: f32) {
    unsafe {
        *this.add(IM_ELEMENT_BORDER_SIZE).cast::<f32>() = border_size;
    }
}

// IMElement::setBorderColor
pub(crate) unsafe extern "C" fn im_element_set_border_color(
    this: Ptr,
    mut color: crate::view::Components<4>,
) {
    let color = (&raw mut color).cast::<u8>();
    unsafe {
        view::Components::<4>::load(color).store(this.add(IM_ELEMENT_BORDER_COLOR));
    }
}

// IMElement::getBorderColor
pub(crate) unsafe extern "C" fn im_element_get_border_color(
    this: Ptr,
) -> crate::view::Components<4> {
    unsafe { crate::view::Components::<4>::load(this.add(IM_ELEMENT_BORDER_COLOR)) }
}

// IMElement::setBorderR
pub(crate) unsafe extern "C" fn im_element_set_border_r(this: Ptr, value: f32) {
    unsafe {
        *this
            .add(IM_ELEMENT_BORDER_COLOR)
            .wrapping_add(0)
            .cast::<f32>() = value;
    }
}

// IMElement::getBorderR
pub(crate) unsafe extern "C" fn im_element_get_border_r(this: Ptr) -> f32 {
    unsafe {
        *this
            .add(IM_ELEMENT_BORDER_COLOR)
            .wrapping_add(0)
            .cast::<f32>()
    }
}

// IMElement::setBorderG
pub(crate) unsafe extern "C" fn im_element_set_border_g(this: Ptr, value: f32) {
    unsafe {
        *this
            .add(IM_ELEMENT_BORDER_COLOR)
            .wrapping_add(4)
            .cast::<f32>() = value;
    }
}

// IMElement::getBorderG
pub(crate) unsafe extern "C" fn im_element_get_border_g(this: Ptr) -> f32 {
    unsafe {
        *this
            .add(IM_ELEMENT_BORDER_COLOR)
            .wrapping_add(4)
            .cast::<f32>()
    }
}

// IMElement::setBorderB
pub(crate) unsafe extern "C" fn im_element_set_border_b(this: Ptr, value: f32) {
    unsafe {
        *this
            .add(IM_ELEMENT_BORDER_COLOR)
            .wrapping_add(8)
            .cast::<f32>() = value;
    }
}

// IMElement::getBorderB
pub(crate) unsafe extern "C" fn im_element_get_border_b(this: Ptr) -> f32 {
    unsafe {
        *this
            .add(IM_ELEMENT_BORDER_COLOR)
            .wrapping_add(4)
            .cast::<f32>()
    }
}

// IMElement::setBorderAlpha
pub(crate) unsafe extern "C" fn im_element_set_border_alpha(this: Ptr, value: f32) {
    unsafe {
        *this
            .add(IM_ELEMENT_BORDER_COLOR)
            .wrapping_add(12)
            .cast::<f32>() = value;
    }
}

// IMElement::getBorderAlpha
pub(crate) unsafe extern "C" fn im_element_get_border_alpha(this: Ptr) -> f32 {
    unsafe {
        *this
            .add(IM_ELEMENT_BORDER_COLOR)
            .wrapping_add(12)
            .cast::<f32>()
    }
}

// IMElement::setZOrdering
pub(crate) unsafe extern "C" fn im_element_set_z_ordering(this: Ptr, z: i32) {
    unsafe {
        *this.add(IM_ELEMENT_Z_ORDERING).cast::<i32>() = z;
    }
}

// IMElement::getZOrdering
pub(crate) unsafe extern "C" fn im_element_get_z_ordering(this: Ptr) -> i32 {
    unsafe { *this.add(IM_ELEMENT_Z_ORDERING).cast::<i32>() }
}

// IMElement::renderAbove
pub(crate) unsafe extern "C" fn im_element_render_above(this: Ptr, element: Ptr) {
    unsafe {
        ffi::im_element_set_z_ordering(
            this,
            ffi::im_element_get_z_ordering(element).wrapping_add(1i32),
        );
        ffi::im_element_release(element);
    }
}

// IMElement::renderBelow
pub(crate) unsafe extern "C" fn im_element_render_below(this: Ptr, element: Ptr) {
    unsafe {
        let mut min_z: i32 = 0i32;
        // See if we're a root container
        if *this.add(IM_ELEMENT_PARENT).cast::<Ptr>() != NULL {
            // not a root
            min_z = ffi::im_element_get_z_ordering(*this.add(IM_ELEMENT_PARENT).cast::<Ptr>());
        } else {
            // we're a root
            min_z = 1i32;
        }
        // set the z ordering, respecting the derived minimum
        {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            ffi::im_element_set_z_ordering(
                this,
                *(ffi::std_max(
                    (&raw mut min_z).cast::<u8>(),
                    tmp.put(ffi::im_element_get_z_ordering(element).wrapping_sub(1i32)),
                ))
                .cast::<i32>(),
            );
        }
        ffi::im_element_release(element);
    }
}

// IMElement::setVisible
pub(crate) unsafe extern "C" fn im_element_set_visible(this: Ptr, show: bool) {
    unsafe {
        *this.add(IM_ELEMENT_SHOW).cast::<bool>() = show;
    }
}

// IMElement::setClip
pub(crate) unsafe extern "C" fn im_element_set_clip(this: Ptr, clip: bool) {
    unsafe {
        *this.add(IM_ELEMENT_SHOULD_CLIP).cast::<bool>() = clip;
    }
}

// IMElement::render
pub(crate) unsafe extern "C" fn im_element_render(
    this: Ptr,
    mut draw_offset: crate::view::Components<2>,
    mut current_clip_pos: crate::view::Components<2>,
    mut current_clip_size: crate::view::Components<2>,
) {
    let draw_offset = (&raw mut draw_offset).cast::<u8>();
    let current_clip_pos = (&raw mut current_clip_pos).cast::<u8>();
    let current_clip_size = (&raw mut current_clip_size).cast::<u8>();
    unsafe {
        // see if we're visible
        if !(*this.add(IM_ELEMENT_SHOW).cast::<bool>()) {
            return;
        }
        // See if we're supposed to draw a border
        if *this.add(IM_ELEMENT_BORDER).cast::<bool>() {
            let border_corner_ul_storage = std::pin::pin!(Storage::<8>::new(None));
            let border_corner_ul = {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                border_corner_ul_storage.create(|dst| {
                    ffi::vec2_add(
                        dst,
                        tmp_3.create(|dst| {
                            ffi::vec2_add(
                                dst,
                                tmp.create(|dst| {
                                    ffi::vec2_add(
                                        dst,
                                        draw_offset,
                                        this.add(IM_ELEMENT_DRAW_DISPLACEMENT),
                                    );
                                }),
                                tmp_2.create(|dst| {
                                    (view::Components::<2>([2_f32, 2_f32])).store(dst);
                                }),
                            );
                        }),
                        tmp_4.create(|dst| {
                            (view::Components::<2>([
                                *this.add(IM_ELEMENT_PADDING_L).cast::<f32>(),
                                *this.add(IM_ELEMENT_PADDING_U).cast::<f32>(),
                            ]))
                            .store(dst);
                        }),
                    );
                })
            };
            let border_corner_lr_storage = std::pin::pin!(Storage::<8>::new(None));
            let border_corner_lr = {
                let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_9 = std::pin::pin!(Storage::<8>::new(None));
                border_corner_lr_storage.create(|dst| {
                    ffi::vec2_add(
                        dst,
                        tmp_8.create(|dst| {
                            ffi::vec2_sub(
                                dst,
                                tmp_6.create(|dst| {
                                    ffi::vec2_add(
                                        dst,
                                        tmp_5.create(|dst| {
                                            ffi::vec2_add(
                                                dst,
                                                draw_offset,
                                                this.add(IM_ELEMENT_DRAW_DISPLACEMENT),
                                            );
                                        }),
                                        this.add(IM_ELEMENT_SIZE),
                                    );
                                }),
                                tmp_7.create(|dst| {
                                    (view::Components::<2>([1_f32, 1_f32])).store(dst);
                                }),
                            );
                        }),
                        tmp_9.create(|dst| {
                            (view::Components::<2>([
                                *this.add(IM_ELEMENT_PADDING_R).cast::<f32>(),
                                *this.add(IM_ELEMENT_PADDING_D).cast::<f32>(),
                            ]))
                            .store(dst);
                        }),
                    );
                })
            };
            let screen_corner_ul_storage = std::pin::pin!(Storage::<8>::new(None));
            let screen_corner_ul = {
                let tmp_10 = std::pin::pin!(Storage::<8>::new(None));
                screen_corner_ul_storage.create(|dst| {
                    ffi::screen_metrics_gui_to_screen(
                        ffi::global_screen_metrics(),
                        crate::view::Components::<2>::load(tmp_10.create(|dst| {
                            copy_bytes(border_corner_ul, dst, 8);
                        })),
                    )
                    .store(dst);
                })
            };
            let screen_corner_lr_storage = std::pin::pin!(Storage::<8>::new(None));
            let screen_corner_lr = {
                let tmp_11 = std::pin::pin!(Storage::<8>::new(None));
                screen_corner_lr_storage.create(|dst| {
                    ffi::screen_metrics_gui_to_screen(
                        ffi::global_screen_metrics(),
                        crate::view::Components::<2>::load(tmp_11.create(|dst| {
                            copy_bytes(border_corner_lr, dst, 8);
                        })),
                    )
                    .store(dst);
                })
            };
            // figure out the thickness in screen pixels (minimum 1)
            let thickness: f32 = {
                crate::math::scalar::maximum::<f32>(
                    *this.add(IM_ELEMENT_BORDER_SIZE).cast::<f32>()
                        * *ffi::global_screen_metrics()
                            .add(SCREEN_METRICS_GU_ITO_SCREEN_X_SCALE)
                            .cast::<f32>(),
                    1.0f32,
                )
            };
            {
                let tmp_14 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_15 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_16 = std::pin::pin!(Storage::<16>::new(None));
                let tmp_17 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_18 = std::pin::pin!(Storage::<8>::new(None));
                ffi::imgui_draw_box(
                    *this.add(IM_ELEMENT_OWNER).cast::<Ptr>(),
                    crate::view::Components::<2>::load(tmp_14.create(|dst| {
                        copy_bytes(screen_corner_ul, dst, 8);
                    })),
                    crate::view::Components::<2>::load(tmp_15.create(|dst| {
                        (view::Components::<2>([
                            (*screen_corner_lr.wrapping_add(0).cast::<f32>()
                                - *screen_corner_ul.wrapping_add(0).cast::<f32>()),
                            thickness,
                        ]))
                        .store(dst);
                    })),
                    crate::view::Components::<4>::load(tmp_16.create(|dst| {
                        copy_bytes(this.add(IM_ELEMENT_BORDER_COLOR), dst, 16);
                    })),
                    (*this.add(IM_ELEMENT_Z_ORDERING).cast::<i32>()).wrapping_add(1i32),
                    *this.add(IM_ELEMENT_SHOULD_CLIP).cast::<bool>(),
                    crate::view::Components::<2>::load(tmp_17.create(|dst| {
                        copy_bytes(current_clip_pos, dst, 8);
                    })),
                    crate::view::Components::<2>::load(tmp_18.create(|dst| {
                        copy_bytes(current_clip_size, dst, 8);
                    })),
                );
            }
            {
                let tmp_19 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_20 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_21 = std::pin::pin!(Storage::<16>::new(None));
                let tmp_22 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_23 = std::pin::pin!(Storage::<8>::new(None));
                ffi::imgui_draw_box(
                    *this.add(IM_ELEMENT_OWNER).cast::<Ptr>(),
                    crate::view::Components::<2>::load(tmp_19.create(|dst| {
                        (view::Components::<2>([
                            *screen_corner_ul.wrapping_add(0).cast::<f32>(),
                            (*screen_corner_lr.wrapping_add(4).cast::<f32>() - thickness),
                        ]))
                        .store(dst);
                    })),
                    crate::view::Components::<2>::load(tmp_20.create(|dst| {
                        (view::Components::<2>([
                            (*screen_corner_lr.wrapping_add(0).cast::<f32>()
                                - *screen_corner_ul.wrapping_add(0).cast::<f32>()),
                            thickness,
                        ]))
                        .store(dst);
                    })),
                    crate::view::Components::<4>::load(tmp_21.create(|dst| {
                        copy_bytes(this.add(IM_ELEMENT_BORDER_COLOR), dst, 16);
                    })),
                    (*this.add(IM_ELEMENT_Z_ORDERING).cast::<i32>()).wrapping_add(1i32),
                    *this.add(IM_ELEMENT_SHOULD_CLIP).cast::<bool>(),
                    crate::view::Components::<2>::load(tmp_22.create(|dst| {
                        copy_bytes(current_clip_pos, dst, 8);
                    })),
                    crate::view::Components::<2>::load(tmp_23.create(|dst| {
                        copy_bytes(current_clip_size, dst, 8);
                    })),
                );
            }
            {
                let tmp_24 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_25 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_26 = std::pin::pin!(Storage::<16>::new(None));
                let tmp_27 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_28 = std::pin::pin!(Storage::<8>::new(None));
                ffi::imgui_draw_box(
                    *this.add(IM_ELEMENT_OWNER).cast::<Ptr>(),
                    crate::view::Components::<2>::load(tmp_24.create(|dst| {
                        (view::Components::<2>([
                            *screen_corner_ul.wrapping_add(0).cast::<f32>(),
                            (*screen_corner_ul.wrapping_add(4).cast::<f32>() + thickness),
                        ]))
                        .store(dst);
                    })),
                    crate::view::Components::<2>::load(tmp_25.create(|dst| {
                        (view::Components::<2>([
                            thickness,
                            ((*screen_corner_lr.wrapping_add(4).cast::<f32>()
                                - *screen_corner_ul.wrapping_add(4).cast::<f32>())
                                - (2_f32 * thickness)),
                        ]))
                        .store(dst);
                    })),
                    crate::view::Components::<4>::load(tmp_26.create(|dst| {
                        copy_bytes(this.add(IM_ELEMENT_BORDER_COLOR), dst, 16);
                    })),
                    (*this.add(IM_ELEMENT_Z_ORDERING).cast::<i32>()).wrapping_add(1i32),
                    *this.add(IM_ELEMENT_SHOULD_CLIP).cast::<bool>(),
                    crate::view::Components::<2>::load(tmp_27.create(|dst| {
                        copy_bytes(current_clip_pos, dst, 8);
                    })),
                    crate::view::Components::<2>::load(tmp_28.create(|dst| {
                        copy_bytes(current_clip_size, dst, 8);
                    })),
                );
            }
            {
                let tmp_29 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_30 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_31 = std::pin::pin!(Storage::<16>::new(None));
                let tmp_32 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_33 = std::pin::pin!(Storage::<8>::new(None));
                ffi::imgui_draw_box(
                    *this.add(IM_ELEMENT_OWNER).cast::<Ptr>(),
                    crate::view::Components::<2>::load(tmp_29.create(|dst| {
                        (view::Components::<2>([
                            (*screen_corner_lr.wrapping_add(0).cast::<f32>() - thickness),
                            (*screen_corner_ul.wrapping_add(4).cast::<f32>() + thickness),
                        ]))
                        .store(dst);
                    })),
                    crate::view::Components::<2>::load(tmp_30.create(|dst| {
                        (view::Components::<2>([
                            thickness,
                            ((*screen_corner_lr.wrapping_add(4).cast::<f32>()
                                - *screen_corner_ul.wrapping_add(4).cast::<f32>())
                                - (2_f32 * thickness)),
                        ]))
                        .store(dst);
                    })),
                    crate::view::Components::<4>::load(tmp_31.create(|dst| {
                        copy_bytes(this.add(IM_ELEMENT_BORDER_COLOR), dst, 16);
                    })),
                    (*this.add(IM_ELEMENT_Z_ORDERING).cast::<i32>()).wrapping_add(1i32),
                    *this.add(IM_ELEMENT_SHOULD_CLIP).cast::<bool>(),
                    crate::view::Components::<2>::load(tmp_32.create(|dst| {
                        copy_bytes(current_clip_pos, dst, 8);
                    })),
                    crate::view::Components::<2>::load(tmp_33.create(|dst| {
                        copy_bytes(current_clip_size, dst, 8);
                    })),
                );
            }
        }
    }
}

// IMElement::getScreenPosition
pub(crate) unsafe extern "C" fn im_element_get_screen_position(
    this: Ptr,
) -> crate::view::Components<2> {
    unsafe {
        let gui_render_pos_storage = std::pin::pin!(Storage::<8>::new(None));
        let gui_render_pos = {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            gui_render_pos_storage.create(|dst| {
                ffi::vec2_add(
                    dst,
                    tmp_2.create(|dst| {
                        ffi::vec2_add(
                            dst,
                            this.add(IM_ELEMENT_LAST_DRAW_OFFSET),
                            tmp.create(|dst| {
                                (view::Components::<2>([
                                    *this.add(IM_ELEMENT_PADDING_L).cast::<f32>(),
                                    *this.add(IM_ELEMENT_PADDING_U).cast::<f32>(),
                                ]))
                                .store(dst);
                            }),
                        );
                    }),
                    this.add(IM_ELEMENT_DRAW_DISPLACEMENT),
                );
            })
        };
        let screen_render_pos_storage = std::pin::pin!(Storage::<8>::new(None));
        let screen_render_pos = {
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            screen_render_pos_storage.create(|dst| {
                ffi::screen_metrics_gui_to_screen(
                    ffi::global_screen_metrics(),
                    crate::view::Components::<2>::load(tmp_3.create(|dst| {
                        copy_bytes(gui_render_pos, dst, 8);
                    })),
                )
                .store(dst);
            })
        };
        view::Components::<2>([
            *screen_render_pos.wrapping_add(0).cast::<f32>(),
            *screen_render_pos.wrapping_add(4).cast::<f32>(),
        ])
    }
}

// IMElement::pointInElement
pub(crate) unsafe extern "C" fn im_element_point_in_element(
    this: Ptr,
    mut draw_offset: crate::view::Components<2>,
    mut point: crate::view::Components<2>,
) -> bool {
    let draw_offset = (&raw mut draw_offset).cast::<u8>();
    let point = (&raw mut point).cast::<u8>();
    unsafe {
        let ul_storage = std::pin::pin!(Storage::<8>::new(None));
        let ul = ul_storage.create(|dst| {
            ffi::vec2_add(dst, draw_offset, this.add(IM_ELEMENT_DRAW_DISPLACEMENT));
        });
        let lr_storage = std::pin::pin!(Storage::<8>::new(None));
        let lr = lr_storage.create(|dst| {
            ffi::vec2_add(dst, ul, this.add(IM_ELEMENT_SIZE));
        });
        (((*ul.wrapping_add(0).cast::<f32>() <= *point.wrapping_add(0).cast::<f32>())
            && (*ul.wrapping_add(4).cast::<f32>() <= *point.wrapping_add(4).cast::<f32>()))
            && (*lr.wrapping_add(0).cast::<f32>() > *point.wrapping_add(0).cast::<f32>()))
            && (*lr.wrapping_add(4).cast::<f32>() > *point.wrapping_add(4).cast::<f32>())
    }
}

// IMElement::addUpdateBehavior
pub(crate) unsafe extern "C" fn im_element_add_update_behavior(
    this: Ptr,
    behavior: Ptr,
    behavior_name: Ptr,
) {
    unsafe {
        let b_name_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let b_name = b_name_storage.create(|dst| {
            ffi::init_basic_string_2(dst, behavior_name);
        });
        // if they haven't given us a name, generate one
        if ffi::std_equal(b_name, c_text(c"")) {
            let oss_storage =
                std::pin::pin!(Storage::<376>::new(Some(ffi::drop_basic_ostringstream)));
            let oss = oss_storage.create(|dst| {
                ffi::init_basic_ostringstream(dst);
            });
            ffi::basic_ostream_append(
                ffi::std_append(oss, c_text(c"behavior")),
                *this.add(IM_ELEMENT_NUM_BEHAVIORS).cast::<i32>(),
            );
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::basic_string_assign_2(
                    b_name,
                    tmp.create(|dst| {
                        ffi::basic_ostringstream_str(dst, oss);
                    }),
                );
            }
        } else {
            if {
                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different(
                    tmp_2.create(|dst| {
                        ffi::map_find(dst, this.add(IM_ELEMENT_UPDATE_BEHAVIORS), b_name);
                    }),
                    tmp_3.create(|dst| {
                        ffi::map_end(dst, this.add(IM_ELEMENT_UPDATE_BEHAVIORS));
                    }),
                )
            } {
                ffi::im_element_remove_update_behavior(this, b_name);
            }
        }
        // add a reference as we're storing it
        ffi::im_update_behavior_add_ref(behavior);
        *(ffi::map_at(this.add(IM_ELEMENT_UPDATE_BEHAVIORS), b_name)).cast::<Ptr>() = behavior;
        // get rid of the reference we were given
        ffi::im_update_behavior_release(behavior);
    }
}

// IMElement::removeUpdateBehavior
pub(crate) unsafe extern "C" fn im_element_remove_update_behavior(
    this: Ptr,
    behavior_name: Ptr,
) -> bool {
    unsafe {
        // see if there is already a behavior with this name
        let it_storage = std::pin::pin!(Storage::<8>::new(None));
        let it = it_storage.create(|dst| {
            ffi::map_find(dst, this.add(IM_ELEMENT_UPDATE_BEHAVIORS), behavior_name);
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different(
                it,
                tmp.create(|dst| {
                    ffi::map_end(dst, this.add(IM_ELEMENT_UPDATE_BEHAVIORS));
                }),
            )
        } {
            // if so clean it up if its been initialized
            let updater: Ptr = *ffi::rb_tree_iterator_get(it).add(PAIR_SECOND).cast::<Ptr>();
            if *updater.add(IM_UPDATE_BEHAVIOR_INITIALIZED).cast::<bool>() {
                ffi::im_update_behavior_clean_up(updater, this);
            }
            // and remove it, deref it
            ffi::im_update_behavior_release(updater);
            {
                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                tmp_3.create(|dst| {
                    ffi::map_erase(
                        dst,
                        this.add(IM_ELEMENT_UPDATE_BEHAVIORS),
                        tmp_2.create(|dst| {
                            copy_bytes(it, dst, 8);
                        }),
                    );
                });
            }
            true
        } else {
            // Let the caller know
            false
        }
    }
}

// IMElement::hasUpdateBehavior
pub(crate) unsafe extern "C" fn im_element_has_update_behavior(
    this: Ptr,
    behavior_name: Ptr,
) -> bool {
    unsafe {
        let it_storage = std::pin::pin!(Storage::<8>::new(None));
        let it = it_storage.create(|dst| {
            ffi::map_find(dst, this.add(IM_ELEMENT_UPDATE_BEHAVIORS), behavior_name);
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different(
                it,
                tmp.create(|dst| {
                    ffi::map_end(dst, this.add(IM_ELEMENT_UPDATE_BEHAVIORS));
                }),
            )
        } {
            true
        } else {
            // Let the caller know
            false
        }
    }
}

// IMElement::clearUpdateBehaviors
pub(crate) unsafe extern "C" fn im_element_clear_update_behaviors(this: Ptr) {
    unsafe {
        // iterate through all the behaviors and clean them up
        {
            let range1: Ptr = this.add(IM_ELEMENT_UPDATE_BEHAVIORS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::map_begin(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::map_end(dst, range1);
            });
            while ffi::std_different(begin1, end1) {
                {
                    let update_behavior: Ptr = ffi::rb_tree_iterator_star(begin1);
                    {
                        let updater: Ptr = *update_behavior.add(PAIR_SECOND).cast::<Ptr>();
                        ffi::im_update_behavior_clean_up(updater, this);
                        ffi::im_update_behavior_release(updater);
                    }
                }
                ffi::rb_tree_iterator_next(begin1);
            }
        }
        ffi::map_clear(this.add(IM_ELEMENT_UPDATE_BEHAVIORS));
    }
}

// IMElement::addMouseOverBehavior
pub(crate) unsafe extern "C" fn im_element_add_mouse_over_behavior(
    this: Ptr,
    behavior: Ptr,
    behavior_name: Ptr,
) {
    unsafe {
        let b_name_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let b_name = b_name_storage.create(|dst| {
            ffi::init_basic_string_2(dst, behavior_name);
        });
        // if they haven't given us a name, generate one
        if ffi::std_equal(b_name, c_text(c"")) {
            let oss_storage =
                std::pin::pin!(Storage::<376>::new(Some(ffi::drop_basic_ostringstream)));
            let oss = oss_storage.create(|dst| {
                ffi::init_basic_ostringstream(dst);
            });
            ffi::basic_ostream_append(
                ffi::std_append(oss, c_text(c"behavior")),
                *this.add(IM_ELEMENT_NUM_BEHAVIORS).cast::<i32>(),
            );
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::basic_string_assign_2(
                    b_name,
                    tmp.create(|dst| {
                        ffi::basic_ostringstream_str(dst, oss);
                    }),
                );
            }
            {
                let place = this.add(IM_ELEMENT_NUM_BEHAVIORS);
                *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
            };
        } else {
            if {
                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different_2(
                    tmp_2.create(|dst| {
                        ffi::map_find_2(dst, this.add(IM_ELEMENT_MOUSE_OVER_BEHAVIORS), b_name);
                    }),
                    tmp_3.create(|dst| {
                        ffi::map_end_2(dst, this.add(IM_ELEMENT_MOUSE_OVER_BEHAVIORS));
                    }),
                )
            } {
                // Remove old behavior with this name (if any)
                ffi::im_element_remove_mouse_over_behavior(this, b_name);
            }
        }
        // add a reference as we're storing it
        ffi::im_mouse_over_behavior_add_ref(behavior);
        *(ffi::map_at_2(this.add(IM_ELEMENT_MOUSE_OVER_BEHAVIORS), b_name)).cast::<Ptr>() =
            behavior;
        // get rid of the reference we were given
        ffi::im_mouse_over_behavior_release(behavior);
    }
}

// IMElement::removeMouseOverBehavior
pub(crate) unsafe extern "C" fn im_element_remove_mouse_over_behavior(
    this: Ptr,
    behavior_name: Ptr,
) -> bool {
    unsafe {
        // see if there is already a behavior with this name
        let it_storage = std::pin::pin!(Storage::<8>::new(None));
        let it = it_storage.create(|dst| {
            ffi::map_find_2(
                dst,
                this.add(IM_ELEMENT_MOUSE_OVER_BEHAVIORS),
                behavior_name,
            );
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different_2(
                it,
                tmp.create(|dst| {
                    ffi::map_end_2(dst, this.add(IM_ELEMENT_MOUSE_OVER_BEHAVIORS));
                }),
            )
        } {
            // if so clean it up
            let updater: Ptr = *ffi::rb_tree_iterator_get_2(it)
                .add(PAIR_SECOND_2)
                .cast::<Ptr>();
            ffi::im_mouse_over_behavior_clean_up(updater, this);
            // and remove/deref it
            ffi::im_mouse_over_behavior_release(updater);
            {
                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                tmp_3.create(|dst| {
                    ffi::map_erase_2(
                        dst,
                        this.add(IM_ELEMENT_MOUSE_OVER_BEHAVIORS),
                        tmp_2.create(|dst| {
                            copy_bytes(it, dst, 8);
                        }),
                    );
                });
            }
            true
        } else {
            // Let the caller know
            false
        }
    }
}

// IMElement::clearMouseOverBehaviors
pub(crate) unsafe extern "C" fn im_element_clear_mouse_over_behaviors(this: Ptr) {
    unsafe {
        // iterate through all the behaviors and clean them up
        {
            let range1: Ptr = this.add(IM_ELEMENT_MOUSE_OVER_BEHAVIORS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::map_begin_2(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::map_end_2(dst, range1);
            });
            while ffi::std_different_2(begin1, end1) {
                {
                    let mouse_over_behavior: Ptr = ffi::rb_tree_iterator_star_2(begin1);
                    {
                        let updater: Ptr = *mouse_over_behavior.add(PAIR_SECOND_2).cast::<Ptr>();
                        ffi::im_mouse_over_behavior_release(updater);
                        ffi::im_mouse_over_behavior_clean_up(updater, this);
                    }
                }
                ffi::rb_tree_iterator_next_2(begin1);
            }
        }
        ffi::map_clear_2(this.add(IM_ELEMENT_MOUSE_OVER_BEHAVIORS));
    }
}

// IMElement::addLeftMouseClickBehavior
pub(crate) unsafe extern "C" fn im_element_add_left_mouse_click_behavior(
    this: Ptr,
    behavior: Ptr,
    behavior_name: Ptr,
) {
    unsafe {
        let b_name_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let b_name = b_name_storage.create(|dst| {
            ffi::init_basic_string_2(dst, behavior_name);
        });
        // if they haven't given us a name, generate one
        if ffi::std_equal(b_name, c_text(c"")) {
            let oss_storage =
                std::pin::pin!(Storage::<376>::new(Some(ffi::drop_basic_ostringstream)));
            let oss = oss_storage.create(|dst| {
                ffi::init_basic_ostringstream(dst);
            });
            ffi::basic_ostream_append(
                ffi::std_append(oss, c_text(c"behavior")),
                *this.add(IM_ELEMENT_NUM_BEHAVIORS).cast::<i32>(),
            );
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::basic_string_assign_2(
                    b_name,
                    tmp.create(|dst| {
                        ffi::basic_ostringstream_str(dst, oss);
                    }),
                );
            }
            {
                let place = this.add(IM_ELEMENT_NUM_BEHAVIORS);
                *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
            };
        } else {
            if {
                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different_3(
                    tmp_2.create(|dst| {
                        ffi::map_find_3(
                            dst,
                            this.add(IM_ELEMENT_LEFT_MOUSE_CLICK_BEHAVIORS),
                            b_name,
                        );
                    }),
                    tmp_3.create(|dst| {
                        ffi::map_end_3(dst, this.add(IM_ELEMENT_LEFT_MOUSE_CLICK_BEHAVIORS));
                    }),
                )
            } {
                ffi::im_element_remove_left_mouse_click_behavior(this, b_name);
            }
        }
        // add a reference as we're storing it
        ffi::im_mouse_click_behavior_add_ref(behavior);
        *(ffi::map_at_3(this.add(IM_ELEMENT_LEFT_MOUSE_CLICK_BEHAVIORS), b_name)).cast::<Ptr>() =
            behavior;
        // get rid of the reference we were given
        ffi::im_mouse_click_behavior_release(behavior);
    }
}

// IMElement::removeLeftMouseClickBehavior
pub(crate) unsafe extern "C" fn im_element_remove_left_mouse_click_behavior(
    this: Ptr,
    behavior_name: Ptr,
) -> bool {
    unsafe {
        // see if there is already a behavior with this name
        let it_storage = std::pin::pin!(Storage::<8>::new(None));
        let it = it_storage.create(|dst| {
            ffi::map_find_3(
                dst,
                this.add(IM_ELEMENT_LEFT_MOUSE_CLICK_BEHAVIORS),
                behavior_name,
            );
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different_3(
                it,
                tmp.create(|dst| {
                    ffi::map_end_3(dst, this.add(IM_ELEMENT_LEFT_MOUSE_CLICK_BEHAVIORS));
                }),
            )
        } {
            // if so clean it up
            let updater: Ptr = *ffi::rb_tree_iterator_get_3(it)
                .add(PAIR_SECOND_3)
                .cast::<Ptr>();
            ffi::im_mouse_click_behavior_clean_up(updater, this);
            // and remove/deref it
            ffi::im_mouse_click_behavior_release(updater);
            {
                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                tmp_3.create(|dst| {
                    ffi::map_erase_3(
                        dst,
                        this.add(IM_ELEMENT_LEFT_MOUSE_CLICK_BEHAVIORS),
                        tmp_2.create(|dst| {
                            copy_bytes(it, dst, 8);
                        }),
                    );
                });
            }
            true
        } else {
            // Let the caller know
            false
        }
    }
}

// IMElement::clearLeftMouseClickBehaviors
pub(crate) unsafe extern "C" fn im_element_clear_left_mouse_click_behaviors(this: Ptr) {
    unsafe {
        // iterate through all the behaviors and clean them up
        {
            let range1: Ptr = this.add(IM_ELEMENT_LEFT_MOUSE_CLICK_BEHAVIORS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::map_begin_3(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::map_end_3(dst, range1);
            });
            while ffi::std_different_3(begin1, end1) {
                {
                    let left_mouse_click_behavior: Ptr = ffi::rb_tree_iterator_star_3(begin1);
                    {
                        let updater: Ptr =
                            *left_mouse_click_behavior.add(PAIR_SECOND_3).cast::<Ptr>();
                        ffi::im_mouse_click_behavior_clean_up(updater, this);
                        ffi::im_mouse_click_behavior_release(updater);
                    }
                }
                ffi::rb_tree_iterator_next_3(begin1);
            }
        }
        ffi::map_clear_3(this.add(IM_ELEMENT_LEFT_MOUSE_CLICK_BEHAVIORS));
    }
}

// IMElement::update
pub(crate) unsafe extern "C" fn im_element_update(
    this: Ptr,
    delta: u64,
    mut draw_offset: crate::view::Components<2>,
    guistate: Ptr,
) {
    let draw_offset = (&raw mut draw_offset).cast::<u8>();
    unsafe {
        // Update behaviors
        if !(*this.add(IM_ELEMENT_PAUSE_BEHAVIORS).cast::<bool>()) {
            let remove_list_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
            let remove_list = remove_list_storage.create(|dst| {
                ffi::init_vector(dst);
            });
            {
                let range2: Ptr = this.add(IM_ELEMENT_UPDATE_BEHAVIORS);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    ffi::map_begin(dst, range2);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    ffi::map_end(dst, range2);
                });
                while ffi::std_different(begin2, end2) {
                    'body_1: {
                        let update_behavior: Ptr = ffi::rb_tree_iterator_star(begin2);
                        {
                            let updater: Ptr = *update_behavior.add(PAIR_SECOND).cast::<Ptr>();
                            // See if this behavior has been initialized
                            if !(*updater.add(IM_UPDATE_BEHAVIOR_INITIALIZED).cast::<bool>()) {
                                if {
                                    let tmp = std::pin::pin!(Storage::<8>::new(None));
                                    !(ffi::im_update_behavior_initialize(
                                        updater,
                                        this,
                                        delta,
                                        tmp.create(|dst| {
                                            copy_bytes(draw_offset, dst, 8);
                                        }),
                                        guistate,
                                    ))
                                } {
                                    // If the behavior has indicated it should not begin remove it
                                    ffi::vector_push_back_2(
                                        remove_list,
                                        update_behavior.add(PAIR_FIRST),
                                    );
                                    break 'body_1;
                                } else {
                                    *updater.add(IM_UPDATE_BEHAVIOR_INITIALIZED).cast::<bool>() =
                                        true;
                                }
                            }
                            if {
                                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                                !(ffi::im_update_behavior_update(
                                    updater,
                                    this,
                                    delta,
                                    tmp_2.create(|dst| {
                                        copy_bytes(draw_offset, dst, 8);
                                    }),
                                    guistate,
                                ))
                            } {
                                // If the behavior has indicated it is done
                                ffi::vector_push_back_2(
                                    remove_list,
                                    update_behavior.add(PAIR_FIRST),
                                );
                            }
                        }
                    }
                    ffi::rb_tree_iterator_next(begin2);
                }
            }
            let rmit_storage = std::pin::pin!(Storage::<8>::new(None));
            let rmit = rmit_storage.create(|dst| {
                ffi::init_normal_iterator(dst);
            });
            {
                {
                    let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::normal_iterator_assign(
                        rmit,
                        tmp_3.create(|dst| {
                            view::set_pointer(dst, view::elements::<32>(remove_list).first);
                        }),
                    );
                }
                while {
                    let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                    view::cursor(rmit)
                        != view::cursor(tmp_5.create(|dst| {
                            view::set_pointer(dst, view::elements::<32>(remove_list).last);
                        }))
                } {
                    {
                        ffi::im_element_remove_update_behavior(this, view::cursor(rmit));
                    }
                    {
                        let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                        tmp_4.create(|dst| {
                            ffi::normal_iterator_next(dst, rmit, 0i32);
                        });
                    }
                }
            }
            view::Components::<2>::load(draw_offset).store(this.add(IM_ELEMENT_LAST_DRAW_OFFSET));
        }
        if {
            let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
            (*this.add(IM_ELEMENT_SCRIPT_MOUSE_OVER).cast::<bool>()
                || (ffi::im_element_point_in_element(
                    this,
                    tmp_6.create(|dst| {
                        copy_bytes(draw_offset, dst, 8);
                    }),
                    tmp_7.create(|dst| {
                        copy_bytes(guistate.add(GUI_STATE_MOUSE_POSITION), dst, 8);
                    }),
                ) || *guistate.add(GUI_STATE_INHERITED_MOUSE_OVER).cast::<bool>()))
                && !(*this.add(IM_ELEMENT_PAUSE_BEHAVIORS).cast::<bool>())
        } {
            if *this.add(IM_ELEMENT_MOUSE_OVER_FOR_CHILDREN).cast::<bool>() {
                *guistate.add(GUI_STATE_INHERITED_MOUSE_OVER).cast::<bool>() = true;
            }
            if !(*this.add(IM_ELEMENT_MOUSE_OVER).cast::<bool>()) {
                *this.add(IM_ELEMENT_MOUSE_OVER).cast::<bool>() = true;
                // Update behaviors
                {
                    let range3: Ptr = this.add(IM_ELEMENT_MOUSE_OVER_BEHAVIORS);
                    let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                    let begin3 = begin3_storage.create(|dst| {
                        ffi::map_begin_2(dst, range3);
                    });
                    let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                    let end3 = end3_storage.create(|dst| {
                        ffi::map_end_2(dst, range3);
                    });
                    while ffi::std_different_2(begin3, end3) {
                        {
                            let mouse_over_behavior: Ptr = ffi::rb_tree_iterator_star_2(begin3);
                            {
                                let behavior: Ptr =
                                    *mouse_over_behavior.add(PAIR_SECOND_2).cast::<Ptr>();
                                {
                                    let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
                                    ffi::im_mouse_over_behavior_on_start(
                                        behavior,
                                        this,
                                        delta,
                                        tmp_8.create(|dst| {
                                            copy_bytes(draw_offset, dst, 8);
                                        }),
                                        guistate,
                                    );
                                }
                            }
                        }
                        ffi::rb_tree_iterator_next_2(begin3);
                    }
                }
            } else {
                // Update behaviors
                {
                    let range3_2: Ptr = this.add(IM_ELEMENT_MOUSE_OVER_BEHAVIORS);
                    let begin3_2_storage = std::pin::pin!(Storage::<8>::new(None));
                    let begin3_2 = begin3_2_storage.create(|dst| {
                        ffi::map_begin_2(dst, range3_2);
                    });
                    let end3_2_storage = std::pin::pin!(Storage::<8>::new(None));
                    let end3_2 = end3_2_storage.create(|dst| {
                        ffi::map_end_2(dst, range3_2);
                    });
                    while ffi::std_different_2(begin3_2, end3_2) {
                        {
                            let mouse_over_behavior_2: Ptr = ffi::rb_tree_iterator_star_2(begin3_2);
                            {
                                let behavior_2: Ptr =
                                    *mouse_over_behavior_2.add(PAIR_SECOND_2).cast::<Ptr>();
                                {
                                    let tmp_9 = std::pin::pin!(Storage::<8>::new(None));
                                    ffi::im_mouse_over_behavior_on_continue(
                                        behavior_2,
                                        this,
                                        delta,
                                        tmp_9.create(|dst| {
                                            copy_bytes(draw_offset, dst, 8);
                                        }),
                                        guistate,
                                    );
                                }
                            }
                        }
                        ffi::rb_tree_iterator_next_2(begin3_2);
                    }
                }
            }
        } else {
            // See if this is an 'exit'
            if *this.add(IM_ELEMENT_MOUSE_OVER).cast::<bool>() {
                let remove_list_2_storage =
                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
                let remove_list_2 = remove_list_2_storage.create(|dst| {
                    ffi::init_vector(dst);
                });
                {
                    let range3_3: Ptr = this.add(IM_ELEMENT_MOUSE_OVER_BEHAVIORS);
                    let begin3_3_storage = std::pin::pin!(Storage::<8>::new(None));
                    let begin3_3 = begin3_3_storage.create(|dst| {
                        ffi::map_begin_2(dst, range3_3);
                    });
                    let end3_3_storage = std::pin::pin!(Storage::<8>::new(None));
                    let end3_3 = end3_3_storage.create(|dst| {
                        ffi::map_end_2(dst, range3_3);
                    });
                    while ffi::std_different_2(begin3_3, end3_3) {
                        {
                            let mouse_over_behavior_3: Ptr = ffi::rb_tree_iterator_star_2(begin3_3);
                            {
                                let behavior_3: Ptr =
                                    *mouse_over_behavior_3.add(PAIR_SECOND_2).cast::<Ptr>();
                                if {
                                    let tmp_10 = std::pin::pin!(Storage::<8>::new(None));
                                    !(ffi::im_mouse_over_behavior_on_finish(
                                        behavior_3,
                                        this,
                                        delta,
                                        tmp_10.create(|dst| {
                                            copy_bytes(draw_offset, dst, 8);
                                        }),
                                        guistate,
                                    ))
                                } {
                                    // If the behavior has indicated it is done
                                    ffi::vector_push_back_2(
                                        remove_list_2,
                                        mouse_over_behavior_3.add(PAIR_FIRST_2),
                                    );
                                }
                            }
                        }
                        ffi::rb_tree_iterator_next_2(begin3_3);
                    }
                }
                *this.add(IM_ELEMENT_MOUSE_OVER).cast::<bool>() = false;
                let rm_it_storage = std::pin::pin!(Storage::<8>::new(None));
                let rm_it = rm_it_storage.create(|dst| {
                    ffi::init_normal_iterator(dst);
                });
                {
                    {
                        let tmp_11 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::normal_iterator_assign(
                            rm_it,
                            tmp_11.create(|dst| {
                                view::set_pointer(dst, view::elements::<32>(remove_list_2).first);
                            }),
                        );
                    }
                    while {
                        let tmp_13 = std::pin::pin!(Storage::<8>::new(None));
                        view::cursor(rm_it)
                            != view::cursor(tmp_13.create(|dst| {
                                view::set_pointer(dst, view::elements::<32>(remove_list_2).last);
                            }))
                    } {
                        {
                            ffi::im_element_remove_mouse_over_behavior(this, view::cursor(rm_it));
                        }
                        {
                            let tmp_12 = std::pin::pin!(Storage::<8>::new(None));
                            tmp_12.create(|dst| {
                                ffi::normal_iterator_next(dst, rm_it, 0i32);
                            });
                        }
                    }
                }
            }
        }
        if *this.add(IM_ELEMENT_MOUSE_CLICKING).cast::<bool>()
            && ((*guistate.add(GUI_STATE_LEFT_MOUSE_STATE).cast::<u32>() as i32)
                == (K_MOUSE_STILL_UP as i32))
        {
            *this.add(IM_ELEMENT_MOUSE_CLICKING).cast::<bool>() = false;
        }
        // Mouse click status
        if {
            let tmp_14 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_15 = std::pin::pin!(Storage::<8>::new(None));
            !(*this.add(IM_ELEMENT_PAUSE_BEHAVIORS).cast::<bool>())
                && (!(*guistate.add(GUI_STATE_CLICK_HANDLED).cast::<bool>())
                    && (ffi::im_element_point_in_element(
                        this,
                        tmp_14.create(|dst| {
                            copy_bytes(draw_offset, dst, 8);
                        }),
                        tmp_15.create(|dst| {
                            copy_bytes(guistate.add(GUI_STATE_MOUSE_POSITION), dst, 8);
                        }),
                    ) || *guistate.add(GUI_STATE_INHERITED_MOUSE_DOWN).cast::<bool>()))
        } {
            let mut effective_state: u32 = *guistate.add(GUI_STATE_LEFT_MOUSE_STATE).cast::<u32>();
            // See if we have an override from our parent
            if *guistate.add(GUI_STATE_INHERITED_MOUSE_DOWN).cast::<bool>() {
                effective_state = *guistate.add(GUI_STATE_INHERITED_MOUSE_STATE).cast::<u32>();
            }
            {
                match effective_state as i32 {
                    key if key == (K_MOUSE_DOWN as i32) => {
                        {
                            if *this.add(IM_ELEMENT_MOUSE_DOWN_FOR_CHILDREN).cast::<bool>() {
                                *guistate.add(GUI_STATE_INHERITED_MOUSE_DOWN).cast::<bool>() = true;
                            }
                            *this.add(IM_ELEMENT_MOUSE_CLICKING).cast::<bool>() = true;
                            let remove_list_3_storage =
                                std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
                            let remove_list_3 = remove_list_3_storage.create(|dst| {
                                ffi::init_vector(dst);
                            });
                            // Update behaviors
                            {
                                let range3_4: Ptr = this.add(IM_ELEMENT_LEFT_MOUSE_CLICK_BEHAVIORS);
                                let begin3_4_storage = std::pin::pin!(Storage::<8>::new(None));
                                let begin3_4 = begin3_4_storage.create(|dst| {
                                    ffi::map_begin_3(dst, range3_4);
                                });
                                let end3_4_storage = std::pin::pin!(Storage::<8>::new(None));
                                let end3_4 = end3_4_storage.create(|dst| {
                                    ffi::map_end_3(dst, range3_4);
                                });
                                while ffi::std_different_3(begin3_4, end3_4) {
                                    {
                                        let left_mouse_click_behavior: Ptr =
                                            ffi::rb_tree_iterator_star_3(begin3_4);
                                        {
                                            *guistate.add(GUI_STATE_CLICK_HANDLED).cast::<bool>() =
                                                true;
                                            let behavior_4: Ptr = *left_mouse_click_behavior
                                                .add(PAIR_SECOND_3)
                                                .cast::<Ptr>();
                                            if {
                                                let tmp_16 =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                !(ffi::im_mouse_click_behavior_on_down(
                                                    behavior_4,
                                                    this,
                                                    delta,
                                                    tmp_16.create(|dst| {
                                                        copy_bytes(draw_offset, dst, 8);
                                                    }),
                                                    guistate,
                                                ))
                                            } {
                                                // If the behavior has indicated it is done
                                                ffi::vector_push_back_2(
                                                    remove_list_3,
                                                    left_mouse_click_behavior.add(PAIR_FIRST_3),
                                                );
                                            }
                                        }
                                    }
                                    ffi::rb_tree_iterator_next_3(begin3_4);
                                }
                            }
                            let rm_it_2_storage = std::pin::pin!(Storage::<8>::new(None));
                            let rm_it_2 = rm_it_2_storage.create(|dst| {
                                ffi::init_normal_iterator(dst);
                            });
                            {
                                {
                                    let tmp_17 = std::pin::pin!(Storage::<8>::new(None));
                                    ffi::normal_iterator_assign(
                                        rm_it_2,
                                        tmp_17.create(|dst| {
                                            view::set_pointer(
                                                dst,
                                                view::elements::<32>(remove_list_3).first,
                                            );
                                        }),
                                    );
                                }
                                while {
                                    let tmp_19 = std::pin::pin!(Storage::<8>::new(None));
                                    view::cursor(rm_it_2)
                                        != view::cursor(tmp_19.create(|dst| {
                                            view::set_pointer(
                                                dst,
                                                view::elements::<32>(remove_list_3).last,
                                            );
                                        }))
                                } {
                                    {
                                        ffi::im_element_remove_left_mouse_click_behavior(
                                            this,
                                            view::cursor(rm_it_2),
                                        );
                                    }
                                    {
                                        let tmp_18 = std::pin::pin!(Storage::<8>::new(None));
                                        tmp_18.create(|dst| {
                                            ffi::normal_iterator_next(dst, rm_it_2, 0i32);
                                        });
                                    }
                                }
                            }
                        }
                    }
                    key if key == (K_MOUSE_STILL_DOWN as i32) => {
                        {
                            if *this.add(IM_ELEMENT_MOUSE_DOWN_FOR_CHILDREN).cast::<bool>() {
                                *guistate.add(GUI_STATE_INHERITED_MOUSE_DOWN).cast::<bool>() = true;
                            }
                            let remove_list_4_storage =
                                std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
                            let remove_list_4 = remove_list_4_storage.create(|dst| {
                                ffi::init_vector(dst);
                            });
                            {
                                let range3_5: Ptr = this.add(IM_ELEMENT_LEFT_MOUSE_CLICK_BEHAVIORS);
                                let begin3_5_storage = std::pin::pin!(Storage::<8>::new(None));
                                let begin3_5 = begin3_5_storage.create(|dst| {
                                    ffi::map_begin_3(dst, range3_5);
                                });
                                let end3_5_storage = std::pin::pin!(Storage::<8>::new(None));
                                let end3_5 = end3_5_storage.create(|dst| {
                                    ffi::map_end_3(dst, range3_5);
                                });
                                while ffi::std_different_3(begin3_5, end3_5) {
                                    {
                                        let left_mouse_click_behavior_2: Ptr =
                                            ffi::rb_tree_iterator_star_3(begin3_5);
                                        {
                                            *guistate.add(GUI_STATE_CLICK_HANDLED).cast::<bool>() =
                                                true;
                                            let behavior_5: Ptr = *left_mouse_click_behavior_2
                                                .add(PAIR_SECOND_3)
                                                .cast::<Ptr>();
                                            if {
                                                let tmp_20 =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                !(ffi::im_mouse_click_behavior_on_still_down(
                                                    behavior_5,
                                                    this,
                                                    delta,
                                                    tmp_20.create(|dst| {
                                                        copy_bytes(draw_offset, dst, 8);
                                                    }),
                                                    guistate,
                                                ))
                                            } {
                                                // If the behavior has indicated it is done
                                                ffi::vector_push_back_2(
                                                    remove_list_4,
                                                    left_mouse_click_behavior_2.add(PAIR_FIRST_3),
                                                );
                                            }
                                        }
                                    }
                                    ffi::rb_tree_iterator_next_3(begin3_5);
                                }
                            }
                            let rm_it_3_storage = std::pin::pin!(Storage::<8>::new(None));
                            let rm_it_3 = rm_it_3_storage.create(|dst| {
                                ffi::init_normal_iterator(dst);
                            });
                            {
                                {
                                    let tmp_21 = std::pin::pin!(Storage::<8>::new(None));
                                    ffi::normal_iterator_assign(
                                        rm_it_3,
                                        tmp_21.create(|dst| {
                                            view::set_pointer(
                                                dst,
                                                view::elements::<32>(remove_list_4).first,
                                            );
                                        }),
                                    );
                                }
                                while {
                                    let tmp_23 = std::pin::pin!(Storage::<8>::new(None));
                                    view::cursor(rm_it_3)
                                        != view::cursor(tmp_23.create(|dst| {
                                            view::set_pointer(
                                                dst,
                                                view::elements::<32>(remove_list_4).last,
                                            );
                                        }))
                                } {
                                    {
                                        ffi::im_element_remove_left_mouse_click_behavior(
                                            this,
                                            view::cursor(rm_it_3),
                                        );
                                    }
                                    {
                                        let tmp_22 = std::pin::pin!(Storage::<8>::new(None));
                                        tmp_22.create(|dst| {
                                            ffi::normal_iterator_next(dst, rm_it_3, 0i32);
                                        });
                                    }
                                }
                            }
                        }
                    }
                    key if key == (K_MOUSE_UP as i32) => {
                        {
                            if *this.add(IM_ELEMENT_MOUSE_CLICKING).cast::<bool>() {
                                {
                                    let range4: Ptr =
                                        this.add(IM_ELEMENT_LEFT_MOUSE_CLICK_BEHAVIORS);
                                    let begin4_storage = std::pin::pin!(Storage::<8>::new(None));
                                    let begin4 = begin4_storage.create(|dst| {
                                        ffi::map_begin_3(dst, range4);
                                    });
                                    let end4_storage = std::pin::pin!(Storage::<8>::new(None));
                                    let end4 = end4_storage.create(|dst| {
                                        ffi::map_end_3(dst, range4);
                                    });
                                    while ffi::std_different_3(begin4, end4) {
                                        {
                                            let left_mouse_click_behavior_3: Ptr =
                                                ffi::rb_tree_iterator_star_3(begin4);
                                            {
                                                *guistate
                                                    .add(GUI_STATE_CLICK_HANDLED)
                                                    .cast::<bool>() = true;
                                                let behavior_6: Ptr = *left_mouse_click_behavior_3
                                                    .add(PAIR_SECOND_3)
                                                    .cast::<Ptr>();
                                                if {
                                                    let tmp_24 =
                                                        std::pin::pin!(Storage::<8>::new(None));
                                                    !(ffi::im_mouse_click_behavior_on_up(
                                                        behavior_6,
                                                        this,
                                                        delta,
                                                        tmp_24.create(|dst| {
                                                            copy_bytes(draw_offset, dst, 8);
                                                        }),
                                                        guistate,
                                                    ))
                                                } {
                                                    // If the behavior has indicated it is done
                                                    ffi::im_element_remove_left_mouse_click_behavior(
                                                    this,
                                                     left_mouse_click_behavior_3.add(PAIR_FIRST_3)
                                                );
                                                }
                                            }
                                        }
                                        ffi::rb_tree_iterator_next_3(begin4);
                                    }
                                }
                            }
                            *this.add(IM_ELEMENT_MOUSE_CLICKING).cast::<bool>() = false;
                            // Consider this no longer hovering
                            *this.add(IM_ELEMENT_MOUSE_OVER).cast::<bool>() = false;
                            {
                                let remove_list_5_storage =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
                                let remove_list_5 = remove_list_5_storage.create(|dst| {
                                    ffi::init_vector(dst);
                                });
                                {
                                    let range4_2: Ptr = this.add(IM_ELEMENT_MOUSE_OVER_BEHAVIORS);
                                    let begin4_2_storage = std::pin::pin!(Storage::<8>::new(None));
                                    let begin4_2 = begin4_2_storage.create(|dst| {
                                        ffi::map_begin_2(dst, range4_2);
                                    });
                                    let end4_2_storage = std::pin::pin!(Storage::<8>::new(None));
                                    let end4_2 = end4_2_storage.create(|dst| {
                                        ffi::map_end_2(dst, range4_2);
                                    });
                                    while ffi::std_different_2(begin4_2, end4_2) {
                                        {
                                            let mouse_over_behavior_4: Ptr =
                                                ffi::rb_tree_iterator_star_2(begin4_2);
                                            {
                                                *guistate
                                                    .add(GUI_STATE_CLICK_HANDLED)
                                                    .cast::<bool>() = true;
                                                let behavior_7: Ptr = *mouse_over_behavior_4
                                                    .add(PAIR_SECOND_2)
                                                    .cast::<Ptr>();
                                                if {
                                                    let tmp_25 =
                                                        std::pin::pin!(Storage::<8>::new(None));
                                                    !(ffi::im_mouse_over_behavior_on_finish(
                                                        behavior_7,
                                                        this,
                                                        delta,
                                                        tmp_25.create(|dst| {
                                                            copy_bytes(draw_offset, dst, 8);
                                                        }),
                                                        guistate,
                                                    ))
                                                } {
                                                    // If the behavior has indicated it is done
                                                    ffi::vector_push_back_2(
                                                        remove_list_5,
                                                        mouse_over_behavior_4.add(PAIR_FIRST_2),
                                                    );
                                                }
                                            }
                                        }
                                        ffi::rb_tree_iterator_next_2(begin4_2);
                                    }
                                }
                                let rm_it_4_storage = std::pin::pin!(Storage::<8>::new(None));
                                let rm_it_4 = rm_it_4_storage.create(|dst| {
                                    ffi::init_normal_iterator(dst);
                                });
                                {
                                    {
                                        let tmp_26 = std::pin::pin!(Storage::<8>::new(None));
                                        ffi::normal_iterator_assign(
                                            rm_it_4,
                                            tmp_26.create(|dst| {
                                                view::set_pointer(
                                                    dst,
                                                    view::elements::<32>(remove_list_5).first,
                                                );
                                            }),
                                        );
                                    }
                                    while {
                                        let tmp_28 = std::pin::pin!(Storage::<8>::new(None));
                                        view::cursor(rm_it_4)
                                            != view::cursor(tmp_28.create(|dst| {
                                                view::set_pointer(
                                                    dst,
                                                    view::elements::<32>(remove_list_5).last,
                                                );
                                            }))
                                    } {
                                        {
                                            ffi::im_element_remove_mouse_over_behavior(
                                                this,
                                                view::cursor(rm_it_4),
                                            );
                                        }
                                        {
                                            let tmp_27 = std::pin::pin!(Storage::<8>::new(None));
                                            tmp_27.create(|dst| {
                                                ffi::normal_iterator_next(dst, rm_it_4, 0i32);
                                            });
                                        }
                                    }
                                }
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
    }
}

// IMElement::onRelayout
pub(crate) unsafe extern "C" fn im_element_on_relayout(this: Ptr) {
    unsafe {
        if *this.add(IM_ELEMENT_OWNER).cast::<Ptr>() != NULL {
            ffi::imgui_on_relayout(*this.add(IM_ELEMENT_OWNER).cast::<Ptr>());
        }
    }
}

// IMElement::onError
pub(crate) unsafe extern "C" fn im_element_on_error(this: Ptr, new_error: Ptr) {
    unsafe {
        if *this.add(IM_ELEMENT_OWNER).cast::<Ptr>() != NULL {
            ffi::imgui_report_error(*this.add(IM_ELEMENT_OWNER).cast::<Ptr>(), new_error);
        }
    }
}

// IMElement::doRelayout
pub(crate) unsafe extern "C" fn im_element_do_relayout(_this: Ptr) {
    {}
}

// IMElement::doScreenResize
pub(crate) unsafe extern "C" fn im_element_do_screen_resize(_this: Ptr) {
    {}
}

// IMElement::setName
pub(crate) unsafe extern "C" fn im_element_set_name(this: Ptr, name: Ptr) {
    unsafe {
        ffi::basic_string_assign(this.add(IM_ELEMENT_NAME), name);
    }
}

// IMElement::getName
pub(crate) unsafe extern "C" fn im_element_get_name(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        ffi::init_basic_string_2(output, this.add(IM_ELEMENT_NAME));
        output
    }
}

// IMElement::setPadding
pub(crate) unsafe extern "C" fn im_element_set_padding(this: Ptr, u: f32, d: f32, l: f32, r: f32) {
    unsafe {
        if u != *ffi::global_undefinedsize().cast::<f32>() {
            *this.add(IM_ELEMENT_PADDING_U).cast::<f32>() = u;
        }
        if d != *ffi::global_undefinedsize().cast::<f32>() {
            *this.add(IM_ELEMENT_PADDING_D).cast::<f32>() = d;
        }
        if l != *ffi::global_undefinedsize().cast::<f32>() {
            *this.add(IM_ELEMENT_PADDING_L).cast::<f32>() = l;
        }
        if r != *ffi::global_undefinedsize().cast::<f32>() {
            *this.add(IM_ELEMENT_PADDING_R).cast::<f32>() = r;
        }
        ffi::im_element_on_relayout(this);
    }
}

// IMElement::setPaddingU
pub(crate) unsafe extern "C" fn im_element_set_padding_u(this: Ptr, padding_size: f32) {
    unsafe {
        *this.add(IM_ELEMENT_PADDING_U).cast::<f32>() = padding_size;
        ffi::im_element_on_relayout(this);
    }
}

// IMElement::setPaddingD
pub(crate) unsafe extern "C" fn im_element_set_padding_d(this: Ptr, padding_size: f32) {
    unsafe {
        *this.add(IM_ELEMENT_PADDING_D).cast::<f32>() = padding_size;
        ffi::im_element_on_relayout(this);
    }
}

// IMElement::setPaddingL
pub(crate) unsafe extern "C" fn im_element_set_padding_l(this: Ptr, padding_size: f32) {
    unsafe {
        *this.add(IM_ELEMENT_PADDING_L).cast::<f32>() = padding_size;
        ffi::im_element_on_relayout(this);
    }
}

// IMElement::setPaddingR
pub(crate) unsafe extern "C" fn im_element_set_padding_r(this: Ptr, padding_size: f32) {
    unsafe {
        *this.add(IM_ELEMENT_PADDING_R).cast::<f32>() = padding_size;
        ffi::im_element_on_relayout(this);
    }
}

// IMElement::setDisplacement
pub(crate) unsafe extern "C" fn im_element_set_displacement(
    this: Ptr,
    mut new_displacement: crate::view::Components<2>,
) {
    let new_displacement = (&raw mut new_displacement).cast::<u8>();
    unsafe {
        view::Components::<2>::load(new_displacement).store(this.add(IM_ELEMENT_DRAW_DISPLACEMENT));
    }
}

// IMElement::setDisplacementX
pub(crate) unsafe extern "C" fn im_element_set_displacement_x(this: Ptr, new_displacement: f32) {
    unsafe {
        *this
            .add(IM_ELEMENT_DRAW_DISPLACEMENT)
            .wrapping_add(0)
            .cast::<f32>() = new_displacement;
    }
}

// IMElement::setDisplacementY
pub(crate) unsafe extern "C" fn im_element_set_displacement_y(this: Ptr, new_displacement: f32) {
    unsafe {
        *this
            .add(IM_ELEMENT_DRAW_DISPLACEMENT)
            .wrapping_add(4)
            .cast::<f32>() = new_displacement;
    }
}

// IMElement::getDisplacement
pub(crate) unsafe extern "C" fn im_element_get_displacement(
    this: Ptr,
    _new_displacement: crate::view::Components<2>,
) -> crate::view::Components<2> {
    unsafe { crate::view::Components::<2>::load(this.add(IM_ELEMENT_DRAW_DISPLACEMENT)) }
}

// IMElement::getDisplacementX
pub(crate) unsafe extern "C" fn im_element_get_displacement_x(this: Ptr) -> f32 {
    unsafe {
        *this
            .add(IM_ELEMENT_DRAW_DISPLACEMENT)
            .wrapping_add(0)
            .cast::<f32>()
    }
}

// IMElement::getDisplacementY
pub(crate) unsafe extern "C" fn im_element_get_displacement_y(this: Ptr) -> f32 {
    unsafe {
        *this
            .add(IM_ELEMENT_DRAW_DISPLACEMENT)
            .wrapping_add(4)
            .cast::<f32>()
    }
}

// IMElement::setDefaultSize
pub(crate) unsafe extern "C" fn im_element_set_default_size(
    this: Ptr,
    mut new_default: crate::view::Components<2>,
) {
    let new_default = (&raw mut new_default).cast::<u8>();
    unsafe {
        view::Components::<2>::load(new_default).store(this.add(IM_ELEMENT_DEFAULT_SIZE));
    }
}

// IMElement::getDefaultSize
pub(crate) unsafe extern "C" fn im_element_get_default_size(
    this: Ptr,
) -> crate::view::Components<2> {
    unsafe { crate::view::Components::<2>::load(this.add(IM_ELEMENT_DEFAULT_SIZE)) }
}

// IMElement::onChildResize
pub(crate) unsafe extern "C" fn im_element_on_child_resize(_this: Ptr, child: Ptr) {
    unsafe {
        // nothing to do in the base class
        ffi::im_element_release(child);
    }
}

// IMElement::onParentResize
pub(crate) unsafe extern "C" fn im_element_on_parent_resize(_this: Ptr) {
    {}
}

// IMElement::setSize
pub(crate) unsafe extern "C" fn im_element_set_size(
    this: Ptr,
    mut size: crate::view::Components<2>,
) {
    let size = (&raw mut size).cast::<u8>();
    unsafe {
        let old_size_storage = std::pin::pin!(Storage::<8>::new(None));
        let old_size = old_size_storage.create(|dst| {
            copy_bytes(this.add(IM_ELEMENT_SIZE), dst, 8);
        });
        view::Components::<2>::load(size).store(this.add(IM_ELEMENT_SIZE));
        {
            let place = this.add(IM_ELEMENT_SIZE).wrapping_add(0);
            *place.cast::<f32>() = *place.cast::<f32>()
                + (*this.add(IM_ELEMENT_PADDING_L).cast::<f32>()
                    + *this.add(IM_ELEMENT_PADDING_R).cast::<f32>());
        };
        {
            let place = this.add(IM_ELEMENT_SIZE).wrapping_add(4);
            *place.cast::<f32>() = *place.cast::<f32>()
                + (*this.add(IM_ELEMENT_PADDING_U).cast::<f32>()
                    + *this.add(IM_ELEMENT_PADDING_D).cast::<f32>());
        };
        // make sure the size has actually changed
        if (*this.add(IM_ELEMENT_SIZE).wrapping_add(0).cast::<f32>()
            != *old_size.wrapping_add(0).cast::<f32>())
            || (*this.add(IM_ELEMENT_SIZE).wrapping_add(4).cast::<f32>()
                != *old_size.wrapping_add(4).cast::<f32>())
        {
            // Signal that something has changed
            ffi::im_element_on_relayout(this);
        }
    }
}

// IMElement::setSizeX
pub(crate) unsafe extern "C" fn im_element_set_size_x(this: Ptr, x: f32) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::im_element_set_size(
                this,
                tmp.create(|dst| {
                    (view::Components::<2>([
                        x,
                        *this.add(IM_ELEMENT_SIZE).wrapping_add(4).cast::<f32>(),
                    ]))
                    .store(dst);
                }),
            );
        }
    }
}

// IMElement::setSizeY
pub(crate) unsafe extern "C" fn im_element_set_size_y(this: Ptr, y: f32) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::im_element_set_size(
                this,
                tmp.create(|dst| {
                    (view::Components::<2>([
                        *this.add(IM_ELEMENT_SIZE).wrapping_add(0).cast::<f32>(),
                        y,
                    ]))
                    .store(dst);
                }),
            );
        }
    }
}

// IMElement::getSize
pub(crate) unsafe extern "C" fn im_element_get_size(this: Ptr) -> crate::view::Components<2> {
    unsafe { crate::view::Components::<2>::load(this.add(IM_ELEMENT_SIZE)) }
}

// IMElement::getSizeX
pub(crate) unsafe extern "C" fn im_element_get_size_x(this: Ptr) -> f32 {
    unsafe { *this.add(IM_ELEMENT_SIZE).wrapping_add(0).cast::<f32>() }
}

// IMElement::getSizeY
pub(crate) unsafe extern "C" fn im_element_get_size_y(this: Ptr) -> f32 {
    unsafe { *this.add(IM_ELEMENT_SIZE).wrapping_add(4).cast::<f32>() }
}

// IMElement::sendMessage
pub(crate) unsafe extern "C" fn im_element_send_message(this: Ptr, the_message: Ptr) {
    unsafe {
        if *this.add(IM_ELEMENT_OWNER).cast::<Ptr>() != NULL {
            // receiveMessage releases the message for us
            ffi::imgui_receive_message(*this.add(IM_ELEMENT_OWNER).cast::<Ptr>(), the_message);
        } else {
            crate::gui::imui::message::release_message(the_message);
        }
    }
}

// IMElement::findElement
pub(crate) unsafe extern "C" fn im_element_find_element(this: Ptr, element_name: Ptr) -> Ptr {
    unsafe {
        // Check if this is the droid we're looking for
        if ffi::std_equal_2(this.add(IM_ELEMENT_NAME), element_name) {
            ffi::im_element_add_ref(this);
            this
        } else {
            NULL
        }
    }
}

// IMElement::clense
pub(crate) unsafe extern "C" fn im_element_clense(this: Ptr) {
    unsafe {
        *this.add(IM_ELEMENT_OWNER).cast::<Ptr>() = NULL;
        *this.add(IM_ELEMENT_PARENT).cast::<Ptr>() = NULL;
        ffi::map_clear(this.add(IM_ELEMENT_UPDATE_BEHAVIORS));
        ffi::map_clear_2(this.add(IM_ELEMENT_MOUSE_OVER_BEHAVIORS));
        ffi::map_clear_3(this.add(IM_ELEMENT_LEFT_MOUSE_CLICK_BEHAVIORS));
    }
}

// IMElement::setPauseBehaviors
pub(crate) unsafe extern "C" fn im_element_set_pause_behaviors(this: Ptr, pause: bool) {
    unsafe {
        *this.add(IM_ELEMENT_PAUSE_BEHAVIORS).cast::<bool>() = pause;
    }
}

// IMElement::isMouseOver
pub(crate) unsafe extern "C" fn im_element_is_mouse_over(this: Ptr) -> bool {
    unsafe { *this.add(IM_ELEMENT_MOUSE_OVER).cast::<bool>() }
}

// IMElement::setScriptMouseOver
pub(crate) unsafe extern "C" fn im_element_set_script_mouse_over(this: Ptr, mouse_over: bool) {
    unsafe {
        *this.add(IM_ELEMENT_SCRIPT_MOUSE_OVER).cast::<bool>() = mouse_over;
    }
}

// IMElement::~IMElement
pub(crate) unsafe extern "C" fn destroy_im_element_im_element(this: Ptr) {
    unsafe {
        this.cast::<*const ()>().write(VIRTUALS);
        if !(*this.add(IM_ELEMENT_REF_COUNT).cast::<i32>() == 0i32) {
            {
                crate::logging::Line::new(FATAL, b"__", b"im_element.cpp", 1576)
                    .bytes(b"Failed assert \x22refCount == 0\x22")
                    .newline();
            }
        }
        {
            let range1: Ptr = this.add(IM_ELEMENT_UPDATE_BEHAVIORS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::map_begin(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::map_end(dst, range1);
            });
            while ffi::std_different(begin1, end1) {
                {
                    let update_behavior: Ptr = ffi::rb_tree_iterator_star(begin1);
                    {
                        ffi::im_update_behavior_release(
                            *update_behavior.add(PAIR_SECOND).cast::<Ptr>(),
                        );
                    }
                }
                ffi::rb_tree_iterator_next(begin1);
            }
        }
        ffi::map_clear(this.add(IM_ELEMENT_UPDATE_BEHAVIORS));
        {
            let range1_2: Ptr = this.add(IM_ELEMENT_MOUSE_OVER_BEHAVIORS);
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                ffi::map_begin_2(dst, range1_2);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                ffi::map_end_2(dst, range1_2);
            });
            while ffi::std_different_2(begin1_2, end1_2) {
                {
                    let mouse_over_behavior: Ptr = ffi::rb_tree_iterator_star_2(begin1_2);
                    {
                        ffi::im_mouse_over_behavior_release(
                            *mouse_over_behavior.add(PAIR_SECOND_2).cast::<Ptr>(),
                        );
                    }
                }
                ffi::rb_tree_iterator_next_2(begin1_2);
            }
        }
        ffi::map_clear_2(this.add(IM_ELEMENT_MOUSE_OVER_BEHAVIORS));
        {
            let range1_3: Ptr = this.add(IM_ELEMENT_LEFT_MOUSE_CLICK_BEHAVIORS);
            let begin1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_3 = begin1_3_storage.create(|dst| {
                ffi::map_begin_3(dst, range1_3);
            });
            let end1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_3 = end1_3_storage.create(|dst| {
                ffi::map_end_3(dst, range1_3);
            });
            while ffi::std_different_3(begin1_3, end1_3) {
                {
                    let left_mouse_click_behavior: Ptr = ffi::rb_tree_iterator_star_3(begin1_3);
                    {
                        ffi::im_mouse_click_behavior_release(
                            *left_mouse_click_behavior.add(PAIR_SECOND_3).cast::<Ptr>(),
                        );
                    }
                }
                ffi::rb_tree_iterator_next_3(begin1_3);
            }
        }
        ffi::map_clear_3(this.add(IM_ELEMENT_LEFT_MOUSE_CLICK_BEHAVIORS));
        ffi::im_events_de_register_listener(ffi::global_imevents(), this);
        ffi::im_events_trigger_destroyed(ffi::global_imevents(), this);
        for at in BEHAVIOR_MAPS.into_iter().rev() {
            Behaviors::release(this.add(at));
        }
        crate::text::destroy(this.add(IM_ELEMENT_NAME));
        super::message::release_controller(this.add(IM_ELEMENT_CONTROLLER as usize));
        super::im_events::listener::initialize(this);
    }
}

// IMElement::DestroyQueuedIMElements
pub(crate) unsafe extern "C" fn im_element_destroy_queued_im_elements() {
    unsafe {
        while !(view::elements::<8>(ffi::global_deletion_schedule()).is_empty()) {
            let mut element: Ptr = *(view::elements::<8>(ffi::global_deletion_schedule())
                .get(0i32 as u64))
            .cast::<Ptr>();
            if element != NULL {
                ffi::delete_im_element(element);
                element = NULL;
            }
            {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                tmp_3.create(|dst| {
                    ffi::vector_erase(
                        dst,
                        ffi::global_deletion_schedule(),
                        tmp_2.create(|dst| {
                            ffi::init_normal_iterator_2(
                                dst,
                                tmp.create(|dst| {
                                    view::set_pointer(
                                        dst,
                                        view::elements::<8>(ffi::global_deletion_schedule()).first,
                                    );
                                }),
                            );
                        }),
                    );
                });
            }
        }
    }
}

// IMElement::DestroyedIMElement
pub(crate) unsafe extern "C" fn im_element_destroyed_im_element(this: Ptr, element: Ptr) {
    unsafe {
        if element == *this.add(IM_ELEMENT_PARENT).cast::<Ptr>() {
            *this.add(IM_ELEMENT_PARENT).cast::<Ptr>() = NULL;
        }
    }
}

// IMElement::DestroyedIMGUI
pub(crate) unsafe extern "C" fn im_element_destroyed_imgui(this: Ptr, imgui: Ptr) {
    unsafe {
        if *this.add(IM_ELEMENT_OWNER).cast::<Ptr>() == imgui {
            *this.add(IM_ELEMENT_OWNER).cast::<Ptr>() = NULL;
        }
    }
}

unsafe extern "C" fn delete_element(this: Ptr) {
    unsafe {
        destroy_im_element_im_element(this);
        view::allocations::delete_scalar::<392>(this)
    }
}

// Copy the inherited dispatch table at compile time. Widgets override only
// the operations they specialize and retain IMElement's remaining behavior.
pub(super) const fn methods() -> [*const (); 95] {
    let mut out = [std::ptr::null(); 95];
    let mut i = 0;
    while i < out.len() {
        out[i] = TABLE.0[i + 2];
        i += 1;
    }
    out
}

crate::class::derived_class!("9IMElement","15IMEventListener";
    im_element_destroyed_im_element,
    im_element_destroyed_imgui,
    im_element_get_element_type_name,
    im_element_set_owner_parent,
    im_element_set_color,
    im_element_get_color,
    im_element_get_base_color,
    im_element_set_effect_color,
    im_element_get_effect_color,
    im_element_clear_color_effect,
    im_element_set_r,
    im_element_get_r,
    im_element_set_g,
    im_element_get_g,
    im_element_set_b,
    im_element_get_b,
    im_element_set_alpha,
    im_element_get_alpha,
    im_element_set_effect_r,
    im_element_get_effect_r,
    im_element_clear_effect_r,
    im_element_set_effect_g,
    im_element_get_effect_g,
    im_element_clear_effect_g,
    im_element_set_effect_b,
    im_element_get_effect_b,
    im_element_clear_effect_b,
    im_element_set_effect_alpha,
    im_element_get_effect_alpha,
    im_element_clear_effect_alpha,
    im_element_show_border,
    im_element_set_border_size,
    im_element_set_border_color,
    im_element_get_border_color,
    im_element_set_border_r,
    im_element_get_border_r,
    im_element_set_border_g,
    im_element_get_border_g,
    im_element_set_border_b,
    im_element_get_border_b,
    im_element_set_border_alpha,
    im_element_get_border_alpha,
    im_element_set_z_ordering,
    im_element_get_z_ordering,
    im_element_render_above,
    im_element_render_below,
    im_element_set_visible,
    im_element_set_clip,
    im_element_render,
    im_element_get_screen_position,
    im_element_point_in_element,
    im_element_add_update_behavior,
    im_element_remove_update_behavior,
    im_element_has_update_behavior,
    im_element_clear_update_behaviors,
    im_element_add_mouse_over_behavior,
    im_element_remove_mouse_over_behavior,
    im_element_clear_mouse_over_behaviors,
    im_element_add_left_mouse_click_behavior,
    im_element_remove_left_mouse_click_behavior,
    im_element_clear_left_mouse_click_behaviors,
    im_element_update,
    im_element_on_relayout,
    im_element_on_error,
    im_element_do_relayout,
    im_element_do_screen_resize,
    im_element_set_name,
    im_element_get_name,
    im_element_set_padding,
    im_element_set_padding_u,
    im_element_set_padding_d,
    im_element_set_padding_l,
    im_element_set_padding_r,
    im_element_set_displacement,
    im_element_set_displacement_x,
    im_element_set_displacement_y,
    im_element_get_displacement,
    im_element_get_displacement_x,
    im_element_get_displacement_y,
    im_element_set_default_size,
    im_element_get_default_size,
    im_element_on_child_resize,
    im_element_on_parent_resize,
    im_element_set_size,
    im_element_set_size_x,
    im_element_set_size_y,
    im_element_get_size,
    im_element_get_size_x,
    im_element_get_size_y,
    im_element_send_message,
    im_element_find_element,
    im_element_clense,
    im_element_set_pause_behaviors,
    destroy_im_element_im_element,
    delete_element);

pub(super) unsafe fn initialize_unnamed(this: Ptr) {
    let empty = std::pin::pin!(Storage::<32>::new(Some(crate::text::destroy)));
    unsafe {
        initialize_im_element_im_element(this, empty.create(|p| crate::text::empty(p)));
    }
}
