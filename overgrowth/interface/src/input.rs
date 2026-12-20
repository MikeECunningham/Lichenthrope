// SPDX-License-Identifier: Apache-2.0
use egui::{Event, Key, Modifiers, PointerButton, Pos2, RawInput, Rect, Vec2, pos2, vec2};

/// Fields that are read or set directly by the script host.
pub struct Io {
    pub config_flags: i32,
    pub backend_flags: i32,
    pub display_size: [f32; 2],
    pub delta_time: f32,
    pub key_map: [i32; 32],
    pub font_global_scale: f32,
    pub font_default: usize,
    pub display_framebuffer_scale: [f32; 2],
    pub mouse_draw_cursor: bool,
    pub mouse_pos: [f32; 2],
    pub mouse_down: [bool; 5],
    pub mouse_wheel: f32,
    pub key_ctrl: bool,
    pub key_shift: bool,
    pub key_alt: bool,
    pub key_super: bool,
    pub keys_down: [bool; 512],
    pub nav_inputs: [f32; 20],
    pub nav_inputs_down_duration: [f32; 20],
    pub want_capture_mouse: bool,
    pub want_capture_keyboard: bool,
    pub want_text_input: bool,
    pub text: String,
}
impl Default for Io {
    fn default() -> Self {
        Self {
            config_flags: 3,
            backend_flags: 0,
            display_size: [1280., 720.],
            delta_time: 1. / 60.,
            key_map: [-1; 32],
            font_global_scale: 1.,
            font_default: 1,
            display_framebuffer_scale: [1., 1.],
            mouse_draw_cursor: false,
            mouse_pos: [-f32::MAX; 2],
            mouse_down: [false; 5],
            mouse_wheel: 0.,
            key_ctrl: false,
            key_shift: false,
            key_alt: false,
            key_super: false,
            keys_down: [false; 512],
            nav_inputs: [0.; 20],
            nav_inputs_down_duration: [-1.; 20],
            want_capture_mouse: false,
            want_capture_keyboard: false,
            want_text_input: false,
            text: String::new(),
        }
    }
}
impl Io {
    pub fn screen(&self) -> Rect {
        Rect::from_min_size(
            Pos2::ZERO,
            Vec2::from(self.display_size).max(Vec2::splat(1.)),
        )
    }
    pub fn key(&self, index: usize) -> usize {
        self.key_map.get(index).copied().unwrap_or(-1) as usize
    }
}
#[derive(Clone, Copy)]
pub struct Press {
    pub down: bool,
    pub pressed: bool,
    pub released: bool,
    pub repeated: bool,
    pub held: f32,
}
impl Default for Press {
    fn default() -> Self {
        Self {
            down: false,
            pressed: false,
            released: false,
            repeated: false,
            held: -1.,
        }
    }
}
impl Press {
    pub fn tick(&mut self, down: bool, dt: f32) {
        self.pressed = down && !self.down;
        self.released = !down && self.down;
        self.down = down;
        let prev = self.held;
        self.held = if !down {
            -1.
        } else if self.pressed {
            0.
        } else {
            prev + dt
        };
        let intervals = |time: f32| ((time - 0.36) / 0.09).floor();
        self.repeated = down && self.held >= 0.36 && intervals(prev) < intervals(self.held);
    }
    pub fn hit(&self, repeat: bool) -> bool {
        self.pressed || (repeat && self.repeated)
    }
}
#[derive(Clone, Copy, Default)]
pub struct Mouse {
    pub press: Press,
    pub start: Pos2,
    pub double: bool,
    last: f64,
    pub distance: f32,
}
impl Mouse {
    pub fn tick(&mut self, down: bool, dt: f32, now: f64, at: Pos2) {
        self.press.tick(down, dt);
        self.double = false;
        if self.press.pressed {
            self.double =
                self.last > 0. && now - self.last < 0.30 && self.start.distance_sq(at) < 36.;
            self.start = at;
            self.distance = 0.;
            self.last = if self.double { 0. } else { now };
        } else if down {
            self.distance = self.distance.max(self.start.distance(at));
        }
    }
    pub fn dragging(self, threshold: f32) -> bool {
        self.press.down && self.distance >= if threshold < 0. { 6. } else { threshold }
    }
}
pub struct Input {
    pub keys: [Press; 512],
    pub mouse: [Mouse; 5],
    pub nav: [Press; 20],
    pub at: Pos2,
    pub delta: Vec2,
    pub wheel: f32,
    pub movement: Vec2,
    pub activate: bool,
    pub cancel: bool,
    pub tab: i32,
    pub raw: RawInput,
    pub paste_requested: bool,
    pub cursor: i32,
    pub time: f64,
    pub dt: f32,
}
impl Default for Input {
    fn default() -> Self {
        Self {
            keys: [Press::default(); 512],
            mouse: [Mouse::default(); 5],
            nav: [Press::default(); 20],
            at: Pos2::new(-f32::MAX, -f32::MAX),
            delta: Vec2::ZERO,
            wheel: 0.,
            movement: Vec2::ZERO,
            activate: false,
            cancel: false,
            tab: 0,
            raw: RawInput::default(),
            paste_requested: false,
            cursor: 0,
            time: 0.,
            dt: 1. / 60.,
        }
    }
}
impl Input {
    pub fn key(&self, i: i32) -> Press {
        self.keys.get(i as usize).copied().unwrap_or_default()
    }
    pub fn button(&self, i: i32) -> Mouse {
        self.mouse.get(i as usize).copied().unwrap_or_default()
    }
    pub fn update(&mut self, io: &mut Io) {
        let dt = io.delta_time.clamp(0.00001, 0.25);
        self.dt = dt;
        self.time += dt as f64;
        self.cursor = 0;
        let mods = Modifiers {
            ctrl: io.key_ctrl,
            shift: io.key_shift,
            alt: io.key_alt,
            mac_cmd: io.key_super,
            command: io.key_ctrl || io.key_super,
        };
        let mut events = vec![Event::ModifiersChanged(mods)];
        for (p, k) in self.keys.iter_mut().zip(io.keys_down) {
            p.tick(k, dt);
        }
        let at = pos2(io.mouse_pos[0], io.mouse_pos[1]);
        self.delta = if at.x > -1e8 && self.at.x > -1e8 {
            at - self.at
        } else {
            Vec2::ZERO
        };
        if at != self.at {
            events.push(if at.x > -1e8 {
                Event::PointerMoved(at)
            } else {
                Event::PointerGone
            });
        }
        self.at = at;
        self.wheel = std::mem::take(&mut io.mouse_wheel);
        if self.wheel != 0. {
            events.push(Event::MouseWheel {
                unit: egui::MouseWheelUnit::Line,
                source: egui::MouseWheelSource::Unknown,
                delta: vec2(0., self.wheel),
                modifiers: mods,
                phase: egui::TouchPhase::Move,
            });
        }
        let buttons = [
            PointerButton::Primary,
            PointerButton::Secondary,
            PointerButton::Middle,
            PointerButton::Extra1,
            PointerButton::Extra2,
        ];
        for (i, b) in self.mouse.iter_mut().enumerate() {
            b.tick(io.mouse_down[i], dt, self.time, at);
            if b.press.pressed || b.press.released {
                events.push(Event::PointerButton {
                    pos: at,
                    button: buttons[i],
                    pressed: b.press.down,
                    modifiers: mods,
                });
            }
        }
        for (i, k) in self.nav.iter_mut().enumerate() {
            let amount = std::mem::take(&mut io.nav_inputs[i]);
            k.tick(amount > if k.down { 0.25 } else { 0.55 }, dt);
            io.nav_inputs_down_duration[i] = k.held;
        }
        let mapping = [
            Key::Tab,
            Key::ArrowLeft,
            Key::ArrowRight,
            Key::ArrowUp,
            Key::ArrowDown,
            Key::PageUp,
            Key::PageDown,
            Key::Home,
            Key::End,
            Key::Insert,
            Key::Delete,
            Key::Backspace,
            Key::Space,
            Key::Enter,
            Key::Escape,
            Key::Enter,
            Key::A,
            Key::C,
            Key::V,
            Key::X,
            Key::Y,
            Key::Z,
        ];
        self.paste_requested = false;
        for (i, key) in mapping.into_iter().enumerate().chain([(24, Key::Enter)]) {
            let p = self.key(io.key(i) as i32);
            if p.hit(true) || p.released {
                if mods.command && p.pressed {
                    match key {
                        Key::C => events.push(Event::Copy),
                        Key::X => events.push(Event::Cut),
                        Key::V => self.paste_requested = true,
                        _ => {}
                    }
                }
                events.push(Event::Key {
                    key,
                    physical_key: Some(key),
                    pressed: p.down,
                    repeat: p.repeated,
                    modifiers: mods,
                });
            }
        }
        if !io.text.is_empty() {
            events.push(Event::Text(std::mem::take(&mut io.text)))
        }
        let keyboard = io.config_flags & 1 != 0;
        let pad = io.config_flags & 2 != 0;
        let key = |i| self.keys.get(io.key(i)).copied().unwrap_or_default();
        let held = |i: usize| {
            (keyboard && key(i + 1).hit(true)
                || pad && (self.nav[i + 4].hit(true) || self.nav[i + 8].hit(true)))
                as i32
        };
        self.movement = vec2((held(1) - held(0)) as f32, (held(3) - held(2)) as f32);
        self.tab = if keyboard && key(0).pressed {
            if io.key_shift { -1 } else { 1 }
        } else {
            0
        };
        self.activate = keyboard && (key(13).pressed || key(24).pressed || key(12).pressed)
            || pad && self.nav[0].pressed;
        self.cancel = key(14).pressed || pad && self.nav[1].pressed;
        self.raw = RawInput {
            screen_rect: Some(io.screen()),
            time: Some(self.time),
            predicted_dt: dt,
            events,
            ..Default::default()
        };
    }
}
