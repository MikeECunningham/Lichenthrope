// SPDX-License-Identifier: Apache-2.0
//! Immediate user interfaces for the script interpreter, editor and overlays.
//! The renderer consumes plain indexed meshes. The UI never owns a GPU object.
#![forbid(unsafe_code)]
mod device;
mod input;
pub use device::{Device, MenuFrame};
mod style;
pub use egui::{self, Color32, Pos2, Rect, Vec2, pos2, vec2};
pub use input::{Input, Io};
pub use style::{NAMES, Style, color, rgba, rgba_float, unpack};
mod canvas;
pub use canvas::{Batch, Canvas, Draw, Frame, Layer, TextureUpdate, Vertex};
mod layout;
mod panels;
mod widgets;
mod window;
pub use canvas::{BACK, FRONT, TIP};
use egui::{Align2, FontId, Stroke, StrokeKind};
use layout::Columns;
use std::collections::HashMap;
use window::{Gesture, Popup, Window, WindowKind};
pub use window::{WindowInfo, WindowOptions};

pub fn hash(seed: u32, label: impl AsRef<[u8]>) -> u32 {
    let data = label.as_ref();
    let start = data.windows(3).rposition(|b| b == b"###").unwrap_or(0);
    let n = data[start..].iter().fold(seed ^ 0x811c9dc5, |h, b| {
        (h ^ u32::from(*b)).wrapping_mul(0x01000193)
    });
    n.clamp(1, 0xffff_ff00)
}
pub fn shown(s: &str) -> &str {
    s.split_once("##").map_or(s, |p| p.0)
}

#[derive(Default)]
pub struct State {
    pub io: Io,
    pub within_frame_scope: bool,
    pub nav_disable_highlight: bool,
    pub nav_disable_mouse_hover: bool,
    pub nav_input_source: i32,
    pub nav_id: u32,
    pub nav_activate_id: u32,
    pub active_id: u32,
    pub hovered_id: u32,
    pub input_text_state: u32,
    pub last_item_data: u32,
}
#[derive(Clone, Copy, Debug)]
struct Target {
    id: u32,
    window: Layer,
    rect: Rect,
}
#[derive(Clone, Copy, Debug)]
pub struct Item {
    pub id: u32,
    pub rect: Rect,
    pub hovered: bool,
    pub active: bool,
    pub focused: bool,
    pub visible: bool,
    pub clicked: bool,
    pub disabled: bool,
    pub window: Layer,
}
impl Default for Item {
    fn default() -> Self {
        Self {
            id: 0,
            rect: Rect::NOTHING,
            hovered: false,
            active: false,
            focused: false,
            visible: false,
            clicked: false,
            disabled: false,
            window: 0,
        }
    }
}
#[derive(Default)]
pub struct Interface {
    pending: device::Pending,
    pub state: State,
    pub input: Input,
    pub style: Style,
    pub canvas: Canvas,
    pub next: WindowOptions,
    pub last: Item,
    pub frame: i32,
    pub fonts: Vec<usize>,
    pub widths: Vec<f32>,
    pub wraps: Vec<f32>,
    pub next_open: Option<(bool, i32)>,
    pub plot_colors: Vec<i32>,
    pub color_options: i32,
    windows: HashMap<Layer, Box<Window>>,
    pub checkboxes: Option<Vec<(String, Rect)>>,
    windows_order: Vec<Layer>,
    stack: Vec<Layer>,
    ids: Vec<u32>,
    widgets: Vec<Target>,
    groups: Vec<(Pos2, Rect, f32)>,
    disabled: Vec<bool>,
    item_flags: Vec<i32>,
    focus_window: Layer,
    switching_to: Option<Layer>,
    hover_window: Layer,
    focus_in: Option<i32>,
    gesture: Option<Gesture>,
    popups: Vec<Popup>,
    current_popup: usize,
    open: HashMap<u32, bool>,
    drag_start: Option<(u32, f64)>,
    palette: Option<(u32, [f32; 4])>,
    menu_stack: Vec<(Pos2, bool)>,
    force_mouse: Option<bool>,
    force_keyboard: Option<bool>,
    active_editor_drawn: u32,
}
impl Interface {
    /// Resolve focus only while the panel still belongs to this frame.
    pub fn focused_panel(&self) -> Option<(&WindowInfo, &[u8])> {
        let w = self.windows.get(&self.focus_window)?;
        (w.info.id != 0 && w.info.was_active).then_some((&w.info, w.name.as_bytes()))
    }
    pub fn panels(&self) -> impl Iterator<Item = (&WindowInfo, &[u8])> {
        self.windows_order
            .iter()
            .filter_map(|id| self.windows.get(id))
            .filter(|w| w.info.was_active)
            .map(|w| (&w.info, w.name.as_bytes()))
    }
    pub fn current(&self) -> Layer {
        self.stack.last().copied().unwrap_or(0)
    }
    pub fn font_handle(&self) -> usize {
        self.fonts
            .last()
            .copied()
            .unwrap_or(self.state.io.font_default.max(1))
    }
    pub fn font(&self) -> FontId {
        let mut face = self.canvas.font(self.font_handle(), 0.);
        face.size = (face.size
            * self.state.io.font_global_scale
            * self.windows.get(&self.current()).map_or(1., |w| w.scale))
        .clamp(1., 256.);
        face
    }
    pub fn line_height(&self) -> f32 {
        self.font().size
    }
    pub fn frame_height(&self) -> f32 {
        self.line_height() + 2. * self.style.padding().y
    }
    pub fn push_id(&mut self, key: impl AsRef<[u8]>) {
        self.ids.push(self.id(key))
    }
    pub fn pop_id(&mut self) {
        self.ids.pop();
    }
    pub fn id(&self, key: impl AsRef<[u8]>) -> u32 {
        hash(self.ids.last().copied().unwrap_or(self.current()), key)
    }
    pub fn mouse_capture(&mut self, on: bool) {
        self.force_mouse = Some(on)
    }
    pub fn keyboard_capture(&mut self, on: bool) {
        self.force_keyboard = Some(on)
    }
    pub fn clear_active(&mut self) {
        self.state.active_id = 0;
        self.state.input_text_state = 0;
        self.state.io.want_text_input = false;
        self.drag_start = None;
        self.gesture = None;
        self.canvas.ctx.memory_mut(|m| m.stop_text_input());
    }
    pub fn cancel_navigation(&mut self) {
        self.switching_to = None;
        self.input.movement = Vec2::ZERO;
        self.input.tab = 0;
    }
    pub fn new_frame(&mut self, paste: impl FnOnce() -> String) {
        if self.state.within_frame_scope {
            self.end_frame()
        }
        self.frame = self.frame.saturating_add(1);
        self.input.update(&mut self.state.io);
        if self.input.paste_requested {
            self.input.raw.events.push(egui::Event::Paste(paste()))
        }
        let screen = self.state.io.screen();
        self.canvas
            .begin(screen, std::mem::take(&mut self.input.raw));
        self.state.within_frame_scope = true;
        self.state.nav_activate_id = 0;
        self.state.hovered_id = 0;
        self.state.last_item_data = 0;
        self.last = Item::default();
        self.next = WindowOptions::default();
        self.focus_in = None;
        self.active_editor_drawn = 0;
        self.hover_window = self.hit(self.input.at);
        let clicked = self.input.mouse.iter().any(|p| p.press.pressed);
        if clicked || self.input.delta.length_sq() > 0.5 {
            self.state.nav_disable_mouse_hover = false;
            self.state.nav_disable_highlight = true;
        }
        if clicked {
            self.switching_to = None;
            let top = self.hover_window;
            self.focus(top);
            if self.state.input_text_state != 0 {
                let id = self.state.input_text_state;
                if !self
                    .widgets
                    .iter()
                    .any(|w| w.id == id && w.window == top && w.rect.contains(self.input.at))
                {
                    self.clear_active()
                }
            }
        }
        if self.input.cancel && self.state.input_text_state != 0 {
            self.clear_active();
            self.input.cancel = false;
        }
        self.update_popups(clicked);
        self.update_scroll();
        self.navigate();
        self.widgets.clear();
        if let Some(items) = &mut self.checkboxes {
            items.clear();
        }
        self.stack.clear();
        self.ids.clear();
        self.current_popup = 0;
        self.start_root(screen);
    }
    pub fn end_frame(&mut self) {
        if !self.state.within_frame_scope {
            return;
        }
        while self.stack.len() > 1 {
            self.end()
        }
        self.stack.clear();
        self.ids.clear();
        self.groups.clear();
        self.menu_stack.clear();
        self.state.within_frame_scope = false;
        // A popup or an entire window may disappear without submitting its
        // editor again. Release capture independently of button events.
        let active = self.state.input_text_state;
        if active != 0 && active != self.active_editor_drawn {
            self.state.input_text_state = 0;
            if self.state.active_id == active {
                self.state.active_id = 0;
            }
            self.canvas.ctx.memory_mut(|m| m.stop_text_input());
        }
        if self.input.mouse[0].press.released || !self.input.mouse[0].press.down {
            if self.state.input_text_state == 0 {
                self.state.active_id = 0;
            }
            self.gesture = None;
            self.drag_start = None;
        }
        // A host can close another player's editor without a local key
        // or mouse event. A focus target in the old editor must then stop
        // swallowing input. An explicitly opened popup gets one frame to
        // submit its window, since some panels open it after the Begin call.
        if let Some(i) = self.popups.iter().position(|p| {
            p.opened < self.frame
                && !self
                    .windows
                    .get(&p.id)
                    .is_some_and(|w| w.updated == self.frame)
        }) {
            let previous = self.popups[i].old_focus;
            self.popups.truncate(i);
            self.focus(previous);
        }
        if self.focus_window != 0
            && !self
                .windows
                .get(&self.focus_window)
                .is_some_and(|w| w.updated == self.frame)
        {
            self.focus(0);
        }
        if self.state.nav_id != 0
            && !self
                .widgets
                .iter()
                .any(|target| target.window == self.focus_window && target.id == self.state.nav_id)
        {
            self.state.nav_id = 0;
            self.state.nav_activate_id = 0;
        }
        if self.hover_window != 0
            && !self
                .windows
                .get(&self.hover_window)
                .is_some_and(|w| w.updated == self.frame)
        {
            self.hover_window = 0;
        }
        let mouse = self.hover_window != 0 || self.state.active_id != 0 || !self.popups.is_empty();
        self.state.io.want_capture_mouse = self.force_mouse.take().unwrap_or(mouse);
        let typing = self.state.input_text_state != 0;
        self.state.io.want_capture_keyboard = self.force_keyboard.take().unwrap_or(
            typing
                || !self.popups.is_empty()
                || self.state.nav_id != 0 && !self.state.nav_disable_highlight,
        );
        self.state.io.want_text_input = typing;
        let mut layer_ids = Vec::with_capacity(self.windows_order.len() + 2);
        layer_ids.push(0);
        self.sort_windows();
        for &id in &self.windows_order {
            let w = self.windows.get_mut(&id).unwrap();
            w.info.was_active = w.updated == self.frame;
            if w.info.was_active {
                layer_ids.push(id);
            }
        }
        if let Some(id) = self.switching_to {
            let window = &self.windows[&id];
            if window.info.was_active {
                self.canvas.painter(FRONT).rect_stroke(
                    window.bounds(),
                    2.,
                    Stroke::new(3., self.style.paint(49)),
                    StrokeKind::Inside,
                );
            } else {
                self.switching_to = None;
            }
        }
        self.canvas.finish(&layer_ids);
    }
}
pub use widgets::Numeric;
#[cfg(test)]
mod tests;
