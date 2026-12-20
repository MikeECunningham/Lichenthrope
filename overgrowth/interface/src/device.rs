// SPDX-License-Identifier: Apache-2.0
//! A single frame of menu input. Keep a short press that began and ended
//! between frames. Pending events and source history belong to this UI.
use super::Interface;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Device {
    #[default]
    Mouse,
    Keyboard,
    Controller,
}

#[derive(Default)]
pub(super) struct Pending {
    buttons: [bool; 3],
    wheel: f32,
    previous: Option<(i32, Device)>,
    tick: Option<u32>,
}

#[derive(Default)]
pub struct MenuFrame {
    pub size: [i32; 2],
    pub pixels: [i32; 2],
    pub tick_ms: u32,
    pub pointer: Option<[f32; 2]>,
    pub buttons: [bool; 3],
    pub blocked: bool,
    pub ignored: bool,
    pub seat: i32,
    pub device: Device,
    pub navigation: [f32; 16],
    pub scroll: f32,
}

impl Interface {
    pub fn pressed(&mut self, button: usize) {
        if let Some(b) = self.pending.buttons.get_mut(button) {
            *b = true;
        }
    }
    pub fn wheel(&mut self, steps: i32) {
        self.pending.wheel += steps as f32;
    }
    pub fn release_input(&mut self) {
        self.pending = Pending::default();
        let io = &mut self.state.io;
        io.keys_down.fill(false);
        io.mouse_down.fill(false);
        io.key_ctrl = false;
        io.key_shift = false;
        io.key_alt = false;
        io.key_super = false;
        io.nav_inputs.fill(0.);
        io.text.clear();
    }
    fn change_source(&mut self, seat: i32, device: Device) {
        let previous = self.pending.previous.replace((seat, device));
        if previous == Some((seat, device)) {
            return;
        }
        if matches!(previous, Some((_, Device::Keyboard))) && device != Device::Keyboard {
            self.state.io.keys_down.fill(false);
        }
        self.cancel_navigation();
        self.state.io.nav_inputs_down_duration.fill(-1.);
        self.state.nav_disable_mouse_hover = device != Device::Mouse;
        self.state.nav_disable_highlight = device == Device::Mouse;
        // Pointer motion must not discard a text editor or its draft.
        if self.state.active_id != 0 && self.state.active_id != self.state.input_text_state {
            self.clear_active()
        }
    }
    fn scroll_focused(&mut self, step: f32) {
        let mut id = self.focus_window;
        for _ in 0..self.windows.len() {
            if id == 0 {
                break;
            }
            let Some(window) = self.windows.get_mut(&id) else {
                break;
            };
            if window.scroll_max.y > 0. {
                if window.info.was_active && window.info.flags & (512 | (1 << 18) | (1 << 19)) == 0
                {
                    window.scroll.y = (window.scroll.y + step).clamp(0., window.scroll_max.y);
                }
                break;
            }
            id = window.parent;
        }
    }
    pub fn prepare_input(&mut self, next: MenuFrame) {
        if !next.ignored {
            self.change_source(next.seat, next.device);
        }
        let io = &mut self.state.io;
        io.display_size = next.size.map(|v| v as f32);
        io.display_framebuffer_scale = std::array::from_fn(|i| {
            if next.size[i] > 0 {
                next.pixels[i] as f32 / next.size[i] as f32
            } else {
                0.
            }
        });
        io.delta_time = self
            .pending
            .tick
            .replace(next.tick_ms)
            .map(|last| next.tick_ms.wrapping_sub(last))
            .filter(|&dt| dt > 0)
            .map_or(1. / 60., |ms| ms as f32 * 0.001);
        let pointer_allowed = !next.blocked && !next.ignored;
        let pressed = std::mem::take(&mut self.pending.buttons);
        for (i, button) in pressed.into_iter().enumerate() {
            io.mouse_down[i] = pointer_allowed && (button || next.buttons[i]);
        }
        io.mouse_pos = next
            .pointer
            .filter(|_| pointer_allowed)
            .unwrap_or([-f32::MAX; 2]);
        io.mouse_wheel = std::mem::take(&mut self.pending.wheel);
        if next.blocked {
            io.mouse_wheel = 0.;
        }
        io.config_flags = (io.config_flags & !1) | i32::from(next.device == Device::Keyboard);
        io.backend_flags &= !1;
        io.nav_inputs.fill(0.);
        if !next.ignored && next.device != Device::Mouse {
            io.backend_flags |= i32::from(next.device == Device::Controller);
            io.nav_inputs[..16].copy_from_slice(&next.navigation);
            let step = next.scroll * io.delta_time.min(0.1) * 640.;
            if step != 0. {
                self.scroll_focused(step);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn focus_handoff_preserves_a_draft_and_clears_unrelated_activation() {
        let mut ui = Interface::default();
        ui.state.active_id = 43;
        ui.state.input_text_state = 43;
        ui.prepare_input(MenuFrame {
            device: Device::Keyboard,
            ..Default::default()
        });
        ui.state.io.keys_down[48] = true;
        ui.prepare_input(MenuFrame::default());
        assert_eq!(ui.state.active_id, 43);
        assert!(!ui.state.io.keys_down[48]);
        ui.state.active_id = 17;
        ui.prepare_input(MenuFrame {
            device: Device::Controller,
            ..Default::default()
        });
        assert_eq!(ui.state.active_id, 0);
        assert!(ui.state.nav_disable_mouse_hover);
    }
    #[test]
    fn short_press_and_blocked_pointer_never_leak_to_the_next_frame() {
        let mut ui = Interface::default();
        ui.pressed(0);
        ui.prepare_input(MenuFrame {
            tick_ms: u32::MAX - 5,
            ..Default::default()
        });
        assert!(ui.state.io.mouse_down[0]);
        ui.wheel(1);
        ui.pressed(1);
        ui.prepare_input(MenuFrame {
            tick_ms: 4,
            blocked: true,
            pointer: Some([1., 2.]),
            ..Default::default()
        });
        assert!((ui.state.io.delta_time - 0.01).abs() < 0.0001);
        assert!(!ui.state.io.mouse_down.iter().any(|d| *d));
        assert_eq!(ui.state.io.mouse_wheel, 0.);
        assert_eq!(ui.state.io.mouse_pos, [-f32::MAX; 2]);
        ui.prepare_input(MenuFrame::default());
        assert!(!ui.state.io.mouse_down[1]);
    }
}
