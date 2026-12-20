// SPDX-License-Identifier: Apache-2.0
//! Physical mouse coordinates for menus, unaccelerated motion for look.
#![forbid(unsafe_code)]
use crate::event::Event;
use winit::{
    event::{MouseButton, MouseScrollDelta},
    window::{CursorGrabMode, Window},
};

#[derive(Default)]
struct Fractions([f64; 2]);
impl Fractions {
    fn take(&mut self, amount: [f64; 2]) -> [i32; 2] {
        std::array::from_fn(|i| {
            self.0[i] += amount[i];
            let n = self.0[i].trunc();
            self.0[i] -= n;
            n as i32
        })
    }
}

pub(crate) struct Pointer {
    pub pos: [i32; 2],
    pub buttons: u32,
    pub visible: bool,
    pub inside: bool,
    pub relative: bool,
    pub confine: bool,
    last: Option<([i32; 2], u32, u8, u8)>,
    wheel: Fractions,
    raw: Fractions,
    absolute: bool,
}
impl Default for Pointer {
    fn default() -> Self {
        Self {
            pos: [0; 2],
            buttons: 0,
            visible: true,
            inside: false,
            relative: false,
            confine: false,
            last: None,
            wheel: Fractions::default(),
            raw: Fractions::default(),
            absolute: false,
        }
    }
}
impl Pointer {
    pub fn update_capture(&mut self, window: &Window, focused: bool) {
        let capture = focused && (self.relative || self.confine);
        window.set_cursor_visible(!focused || (!self.relative && self.visible));
        if capture && self.relative && window.set_cursor_grab(CursorGrabMode::Locked).is_ok() {
            return;
        }
        let _ = window.set_cursor_grab(if capture {
            CursorGrabMode::Confined
        } else {
            CursorGrabMode::None
        });
    }
    pub fn reset(&mut self) {
        self.buttons = 0;
        self.last = None;
        self.inside = false;
        self.clear_delta();
    }
    pub fn clear_delta(&mut self) {
        self.raw = Fractions::default();
        self.absolute = false;
    }
    pub fn scroll(&mut self, delta: MouseScrollDelta) -> Option<Event> {
        let d = self.wheel.take(match delta {
            MouseScrollDelta::LineDelta(x, y) => [x as f64, y as f64],
            MouseScrollDelta::PixelDelta(p) => [p.x / 40., p.y / 40.],
        });
        (d != [0; 2]).then_some(Event::Wheel(d))
    }
    pub fn button(&mut self, which: MouseButton, down: bool, now: u32) -> Option<Event> {
        let index = match which {
            MouseButton::Left => 1,
            MouseButton::Middle => 2,
            MouseButton::Right => 3,
            MouseButton::Back => 4,
            MouseButton::Forward => 5,
            MouseButton::Other(n @ 6..=11) => n as u8,
            _ => return None,
        };
        let mask = 1 << (index - 1);
        if down {
            self.buttons |= mask
        } else {
            self.buttons &= !mask
        }
        let mut clicks = 1;
        if let Some((p, t, b, n)) = self.last {
            if b == index
                && now.wrapping_sub(t) <= 300
                && self.pos[0].abs_diff(p[0]) <= 4
                && self.pos[1].abs_diff(p[1]) <= 4
            {
                clicks = if down { n.saturating_add(1) } else { n };
            }
        }
        if down {
            self.last = Some((self.pos, now, index, clicks));
        }
        Some(Event::Button {
            index,
            down,
            clicks,
            position: self.pos,
        })
    }
    pub fn motion(&mut self, position: [i32; 2]) -> Option<Event> {
        let delta = if self.absolute {
            [position[0] - self.pos[0], position[1] - self.pos[1]]
        } else {
            [0; 2]
        };
        self.pos = position;
        self.absolute = true;
        (!self.relative).then_some(Event::Cursor {
            position,
            delta,
            buttons: self.buttons,
        })
    }
    pub fn raw(&mut self, delta: [f64; 2]) -> Option<Event> {
        if !self.relative {
            return None;
        }
        let delta = self.raw.take(delta);
        (delta != [0; 2]).then_some(Event::Cursor {
            position: self.pos,
            delta,
            buttons: self.buttons,
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_relative_drift_or_double_reporting() {
        let mut p = Pointer::default();
        assert!(p.raw([12., -2.]).is_none());
        assert!(p.motion([220, -2]).is_some());
        assert_eq!(p.pos, [220, -2]);
        p.relative = true;
        assert!(p.motion([40, 50]).is_none());
        assert!(p.raw([0.5, -0.5]).is_none());
        assert!(matches!(
            p.raw([0.5, -0.5]),
            Some(Event::Cursor { delta: [1, -1], .. })
        ));
    }
}
