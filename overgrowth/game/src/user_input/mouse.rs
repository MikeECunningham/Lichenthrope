//! UserInput/mouse from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: mouse.cpp
//      Developer: Wolfire Games LLC
//    Description:
//        License: Read below
//-----------------------------------------------------------------------------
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
#[path = "bindings/mouse.rs"]
mod ffi;
use super::devices;
use crate::{Ptr, Storage, array_element, view};

const GRAPHICS_SDL_WINDOW: usize = 184;
const GRAPHICS_WINDOW_DIMS: usize = 1748;
const MOUSE_BUTTON_INPUT_BUFFER_SEQUENCE_COUNTER: usize = 0;
const MOUSE_BUTTON_INPUT_BUFFER: usize = 4;
const MOUSE_BUTTON_INPUT_BUFFER_COUNT: usize = 136;
const MOUSE_POS: usize = 144;
const MOUSE_DELTA: usize = 152;
const MOUSE_WHEEL_DELTA_X: usize = 160;
const MOUSE_WHEEL_DELTA_Y: usize = 164;
const MOUSE_DOUBLE_CLICK_TIMER: usize = 224;
const MOUSE_MOUSE_CLICK_COUNT: usize = 268;
const MOUSE_MOUSE_DOUBLE_CLICK: usize = 168;
const MOUSE_MOUSE_DOWN: usize = 180;
const SDL_WINDOW_MOUSE_CAPTURE: u32 = 16384u32;
const NUM_BUTTONS: u32 = 11u32;
const UP: u32 = 0u32;

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub(crate) struct WindowPointer {
    pub(crate) x: i32,
    pub(crate) y: i32,
    pub(crate) buttons: u32,
    pub(crate) available: bool,
    reserved: [u8; 3],
}

pub(crate) unsafe extern "C" fn read_window_pointer() -> WindowPointer {
    let mut point = WindowPointer::default();
    unsafe {
        let window = *ffi::graphics_instance()
            .add(GRAPHICS_SDL_WINDOW)
            .cast::<Ptr>();
        if window.is_null() {
            return point;
        }
        let x = (&raw mut point.x).cast();
        let y = (&raw mut point.y).cast();
        point.buttons = ffi::sdl_get_mouse_state(x, y);
        if let Some(([px, py], buttons)) = ffi::test_bridge_pointer_state() {
            point.x = px;
            point.y = py;
            point.buttons = buttons;
            point.available = true;
            return point;
        }
        let captured = ffi::sdl_get_window_flags(window) & SDL_WINDOW_MOUSE_CAPTURE != 0;
        point.available = ffi::sdl_get_mouse_focus() == window || captured;
        // winit reports physical coordinates relative to the client even
        // when the pointer is outside during a drag.
        point
    }
}

impl WindowPointer {
    pub(crate) unsafe fn menu_position(self, position: Ptr) -> bool {
        if !self.available {
            return false;
        }
        unsafe {
            let g = ffi::graphics_instance();
            let (mut w, mut h) = (0i32, 0i32);
            ffi::sdl_get_window_size(
                *g.add(GRAPHICS_SDL_WINDOW).cast::<Ptr>(),
                (&raw mut w).cast(),
                (&raw mut h).cast(),
            );
            let dims = g.add(GRAPHICS_WINDOW_DIMS).cast::<[i32; 2]>().read();
            let mut scaled = [0.0; 2];
            if !devices::pointer_position(
                self.x,
                self.y,
                w,
                h,
                dims[0] as f32,
                dims[1] as f32,
                &mut scaled,
            ) {
                return false;
            }
            view::Components(scaled).store(position);
            true
        }
    }
}

// Mouse::Mouse
pub(crate) unsafe extern "C" fn initialize_mouse_mouse(this: Ptr) {
    unsafe {
        *this
            .add(MOUSE_BUTTON_INPUT_BUFFER_SEQUENCE_COUNTER)
            .cast::<u16>() = 0i32 as u16;
        *this.add(MOUSE_BUTTON_INPUT_BUFFER_COUNT).cast::<u64>() = 0i32 as u64;
        {
            let mut i: i32 = 0i32;
            while i < 2i32 {
                {
                    *(array_element::<4>(this.add(MOUSE_POS), i as isize)).cast::<i32>() = 0i32;
                    *(array_element::<4>(this.add(MOUSE_DELTA), i as isize)).cast::<i32>() = 0i32;
                }
                i = i.wrapping_add(1i32);
            }
        }
        *this.add(MOUSE_WHEEL_DELTA_X).cast::<i32>() = 0i32;
        *this.add(MOUSE_WHEEL_DELTA_Y).cast::<i32>() = 0i32;
        {
            let mut i_2: i32 = 0i32;
            while i_2 < (NUM_BUTTONS as i32) {
                {
                    *(array_element::<4>(this.add(MOUSE_DOUBLE_CLICK_TIMER), i_2 as isize))
                        .cast::<i32>() = ffi::sdl_ts_get_ticks() as i32;
                    *(array_element::<4>(this.add(MOUSE_MOUSE_CLICK_COUNT), i_2 as isize))
                        .cast::<i32>() = 0i32;
                    *(array_element::<1>(this.add(MOUSE_MOUSE_DOUBLE_CLICK), i_2 as isize))
                        .cast::<bool>() = false;
                    *(array_element::<4>(this.add(MOUSE_MOUSE_DOWN), i_2 as isize)).cast::<i32>() =
                        UP as i32;
                }
                i_2 = i_2.wrapping_add(1i32);
            }
        }
    }
}

// Mouse::Update
pub(crate) unsafe extern "C" fn mouse_update(this: Ptr) {
    unsafe {
        devices::mouse_frame(
            &mut *(this.add(MOUSE_MOUSE_DOUBLE_CLICK)).cast(),
            &mut *(this.add(MOUSE_MOUSE_DOWN)).cast(),
            &mut *(this.add(MOUSE_DELTA)).cast(),
            &mut *(this.add(MOUSE_WHEEL_DELTA_X)).cast(),
            &mut *(this.add(MOUSE_WHEEL_DELTA_Y)).cast(),
        );
    }
}

// Mouse::MouseWheelEvent
pub(crate) unsafe extern "C" fn mouse_mouse_wheel_event(this: Ptr, x: i32, y: i32) {
    unsafe {
        {
            let place = this.add(MOUSE_WHEEL_DELTA_X);
            *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(x);
        };
        {
            let place = this.add(MOUSE_WHEEL_DELTA_Y);
            *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(y);
        };
    }
}

// Mouse::MouseDownEvent
pub(crate) unsafe extern "C" fn mouse_mouse_down_event(this: Ptr, button: i32) {
    unsafe {
        if (button <= 0i32) || (button > (NUM_BUTTONS as i32)) {
            return;
        }
        ffi::mouse_add_key_code_buffer_item(this, button);
        let i: i32 = button.wrapping_sub(1i32);
        devices::mouse_change(
            true,
            ffi::sdl_ts_get_ticks(),
            &mut *(array_element::<1>(this.add(MOUSE_MOUSE_DOUBLE_CLICK), i as isize)).cast(),
            &mut *(array_element::<4>(this.add(MOUSE_MOUSE_DOWN), i as isize)).cast(),
            &mut *(array_element::<4>(this.add(MOUSE_DOUBLE_CLICK_TIMER), i as isize)).cast(),
            &mut *(array_element::<4>(this.add(MOUSE_MOUSE_CLICK_COUNT), i as isize)).cast(),
        );
    }
}

// Mouse::MouseUpEvent
pub(crate) unsafe extern "C" fn mouse_mouse_up_event(this: Ptr, button: i32) {
    unsafe {
        if (button <= 0i32) || (button > (NUM_BUTTONS as i32)) {
            return;
        }
        let i: i32 = button.wrapping_sub(1i32);
        devices::mouse_change(
            false,
            0i32 as u32,
            &mut *(array_element::<1>(this.add(MOUSE_MOUSE_DOUBLE_CLICK), i as isize)).cast(),
            &mut *(array_element::<4>(this.add(MOUSE_MOUSE_DOWN), i as isize)).cast(),
            &mut *(array_element::<4>(this.add(MOUSE_DOUBLE_CLICK_TIMER), i as isize)).cast(),
            &mut *(array_element::<4>(this.add(MOUSE_MOUSE_CLICK_COUNT), i as isize)).cast(),
        );
    }
}

// Mouse::AddKeyCodeBufferItem
pub(crate) unsafe extern "C" fn mouse_add_key_code_buffer_item(this: Ptr, button: i32) {
    unsafe {
        devices::mouse_record(
            (this.add(MOUSE_BUTTON_INPUT_BUFFER)).cast(),
            &mut *(this.add(MOUSE_BUTTON_INPUT_BUFFER_COUNT)).cast(),
            &mut *(this.add(MOUSE_BUTTON_INPUT_BUFFER_SEQUENCE_COUNTER)).cast(),
            button,
        );
    }
}

// Mouse::GetMouseInputs
pub(crate) unsafe extern "C" fn mouse_get_mouse_inputs(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        let presses_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let presses = presses_storage.create(|dst| {
            ffi::init_vector(dst);
        });
        ffi::vector_resize(
            presses,
            *this.add(MOUSE_BUTTON_INPUT_BUFFER_COUNT).cast::<u64>(),
        );
        {
            let mut i: u32 = 0i32 as u32;
            while (i as u64) < *this.add(MOUSE_BUTTON_INPUT_BUFFER_COUNT).cast::<u64>() {
                {
                    ffi::mouse_press_assign(
                        view::elements::<8>(presses).get(i as u64),
                        array_element::<8>(this.add(MOUSE_BUTTON_INPUT_BUFFER), i as isize),
                    );
                }
                i = i.wrapping_add(1u32);
            }
        }
        ffi::init_vector_2(output, presses);
        output
    }
}
