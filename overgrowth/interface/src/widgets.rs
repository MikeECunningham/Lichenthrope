// SPDX-License-Identifier: Apache-2.0
use super::*;
use egui::{Frame as EditFrame, Id, Painter, TextEdit, UiBuilder};

impl Interface {
    pub fn draw_list(&self) -> Layer {
        self.window().map_or(BACK, |w| w.draw_list)
    }
    fn painter(&self) -> Painter {
        self.canvas.painter(self.draw_list())
    }
    pub fn measure(&self, text: &str, hide_id: bool, wrap: f32) -> Vec2 {
        self.canvas
            .text_size(if hide_id { shown(text) } else { text }, self.font(), wrap)
    }
    fn text_width(&self, label: &str) -> f32 {
        self.measure(label, true, 0.).x
    }
    pub fn label(&mut self, text: &str, custom: Option<Color32>, wrap: bool) {
        let w = if wrap {
            Some(0.)
        } else {
            self.wraps.last().copied()
        };
        let width = match w {
            Some(0.) => self.available().x.max(1.),
            Some(w) if w > 0. => (w - self.local_cursor().x).max(1.),
            _ => 0.,
        };
        let size = self.measure(text, false, width);
        let origin = self.cursor();
        let r = Rect::from_min_size(origin, size);
        if self.submit(0, r, false, false).visible {
            self.canvas.text(
                self.draw_list(),
                origin,
                self.font(),
                custom.unwrap_or_else(|| self.style.paint(0)),
                text,
                width,
                None,
            );
        }
    }
    pub fn bullet(&mut self) {
        let size = self.line_height();
        let pos = self.cursor() + Vec2::splat(size * 0.5);
        self.painter()
            .circle_filled(pos, size * 0.15, self.style.paint(0));
        self.dummy(Vec2::splat(size));
        self.same_line(0., self.style.padding().x);
    }
    pub fn separator(&mut self) {
        let r = Rect::from_min_size(self.cursor(), vec2(self.available().x, 1.));
        self.painter().line_segment(
            [r.left_top(), r.right_top()],
            Stroke::new(1., self.style.paint(27)),
        );
        self.dummy(r.size());
    }
    pub fn focus_border(&self, item: Item) {
        if item.focused && !self.state.nav_disable_highlight {
            self.painter().rect_stroke(
                item.rect.expand(2.),
                self.style.var(12),
                Stroke::new(2., self.style.paint(49)),
                StrokeKind::Inside,
            );
        }
    }
    fn place_text(&self, rect: Rect, text: &str, align: Vec2, col: Color32) {
        if text.is_empty() {
            return;
        }
        let size = self.measure(text, false, 0.);
        let pos = rect.min + (rect.size() - size).max(Vec2::ZERO) * align;
        self.canvas.text(
            self.draw_list(),
            pos.floor(),
            self.font(),
            col,
            text,
            0.,
            Some(rect),
        );
    }
    fn surface(&self, item: Item, style: usize) {
        if !item.visible {
            return;
        }
        let state = if item.active {
            2
        } else if item.hovered || item.focused && !self.state.nav_disable_highlight {
            1
        } else {
            0
        };
        self.painter().rect_filled(
            item.rect,
            self.style.var(12),
            self.style.paint(style + state),
        );
        self.focus_border(item);
    }
    pub fn button(
        &mut self,
        name: &str,
        requested: Vec2,
        invisible: bool,
        small: bool,
        flags: i32,
    ) -> bool {
        let pad = self.style.padding() * vec2(1., if small { 0. } else { 1. });
        let size = self.resolve_size(requested, self.measure(name, true, 0.) + pad * 2.);
        let rect = Rect::from_min_size(self.cursor(), size);
        let item = self.submit(self.id(name), rect, true, flags & 1024 != 0);
        if item.visible && !invisible {
            self.surface(item, 21);
            self.place_text(
                rect.shrink2(pad),
                shown(name),
                self.style.pair(23),
                self.style.paint(0),
            );
        }
        if invisible && flags & 6 != 0 {
            return (1..=2).any(|i| {
                flags & (1 << i) != 0
                    && item.hovered
                    && self.input.mouse[i].press.released
                    && rect.contains(self.input.mouse[i].start)
            });
        }
        if flags & 16 != 0 {
            item.hovered && self.input.mouse[0].press.pressed
                || self.state.nav_activate_id == item.id
        } else {
            item.clicked
        }
    }
    pub fn check(&mut self, name: &str, value: bool, radio: bool) -> bool {
        let side = self.frame_height();
        let inner = self.style.pair(15).x;
        let rect = Rect::from_min_size(
            self.cursor(),
            vec2(side + inner + self.text_width(name), side),
        );
        let item = self.submit(self.id(name), rect, true, false);
        if item.visible
            && !item.disabled
            && !radio
            && let Some(items) = &mut self.checkboxes
        {
            items.push((name.to_owned(), rect));
        }
        if item.visible {
            let square = Rect::from_min_size(rect.min, Vec2::splat(side));
            let p = self.painter();
            let bg = self.style.paint(if item.active {
                9
            } else if item.hovered {
                8
            } else {
                7
            });
            if radio {
                p.circle_filled(square.center(), side * 0.47, bg);
                if value {
                    p.circle_filled(square.center(), side * 0.29, self.style.paint(18));
                }
            } else {
                p.rect_filled(square, self.style.var(12), bg);
                if value {
                    let at = |x, y| rect.min + vec2(x, y) * side;
                    p.add(egui::Shape::line(
                        vec![at(0.2, 0.50), at(0.42, 0.73), at(0.82, 0.24)],
                        Stroke::new(2., self.style.paint(18)),
                    ));
                }
            }
            self.focus_border(item);
            p.text(
                square.right_center() + vec2(inner, 0.),
                Align2::LEFT_CENTER,
                shown(name),
                self.font(),
                self.style.paint(0),
            );
        }
        item.clicked
    }
    pub fn selectable(&mut self, label: &str, selected: bool, flags: i32, size: Vec2) -> bool {
        let size = self.resolve_size(size, vec2(self.available().x, self.line_height()));
        let rect = Rect::from_min_size(self.cursor(), size);
        self.begin_disabled(flags & 8 != 0);
        let item = self.submit(self.id(label), rect, true, false);
        if item.visible {
            if selected || item.hovered || item.active {
                self.surface(item, 24)
            } else {
                self.focus_border(item)
            }
            self.place_text(rect, shown(label), self.style.pair(24), self.style.paint(0));
        }
        self.end_disabled();
        if item.clicked && flags & 1 == 0 && self.current_popup > 0 {
            self.close_popup();
        }
        item.clicked
    }
    pub fn image(
        &mut self,
        tex: u64,
        size: Vec2,
        uv: Rect,
        tint: [f32; 4],
        border: [f32; 4],
        button: Option<i32>,
    ) -> bool {
        let id = button.map_or(0, |_| self.id(tex.to_le_bytes()));
        let pad = match button {
            Some(i) if i < 0 => self.style.padding(),
            Some(i) => Vec2::splat(i as f32),
            None => Vec2::splat(if border[3] > 0. { 1. } else { 0. }),
        };
        let r = Rect::from_min_size(self.cursor(), size + pad * 2.);
        let item = self.submit(id, r, button.is_some(), false);
        if item.visible {
            if button.is_some() {
                self.surface(item, 21);
            }
            let inner = r.shrink2(pad);
            if border[3] > 0. {
                if button.is_some() {
                    self.painter().rect_filled(inner, 0., rgba_float(border));
                } else {
                    self.painter().rect_stroke(
                        r,
                        0.,
                        Stroke::new(1., rgba_float(border)),
                        StrokeKind::Inside,
                    );
                }
            }
            self.canvas
                .image(self.draw_list(), tex, inner, uv, rgba(tint), 0.);
        }
        item.clicked
    }
    pub fn progress(&mut self, amount: f32, size: Vec2, label: Option<&str>) {
        let fill = amount.clamp(0., 1.);
        let size = self.resolve_size(size, vec2(self.item_width(), self.frame_height()));
        let area = Rect::from_min_size(self.cursor(), size);
        if self.submit(0, area, false, false).visible {
            let p = self.painter();
            let r = self.style.var(12);
            p.rect_filled(area, r, self.style.paint(7));
            p.rect_filled(
                Rect::from_min_size(area.min, area.size() * vec2(fill, 1.)),
                r,
                self.style.paint(40),
            );
            let default = format!("{:.0}%", 100. * fill);
            self.place_text(
                area,
                label.unwrap_or(&default),
                Vec2::splat(0.5),
                self.style.paint(0),
            );
        }
    }
    fn side_label(&self, r: Rect, name: &str) {
        let text = shown(name);
        if !text.is_empty() {
            self.painter().text(
                r.right_center() + vec2(self.style.pair(15).x, 0.),
                Align2::LEFT_CENTER,
                text,
                self.font(),
                self.style.paint(0),
            );
        }
    }
    pub fn edit(
        &mut self,
        name: &str,
        text: &mut String,
        limit: usize,
        multiline: Option<Vec2>,
        flags: i32,
    ) -> bool {
        self.editor(name, text, limit, multiline, flags, true)
    }

    /// A return press can open chat. Leave that press available to every
    /// other widget but suppress it in this editor until it is released.
    pub fn chat_line(&mut self, draft: &mut String, opening: bool) -> bool {
        self.editor("##chat", draft, 511, None, 32, !opening)
    }

    fn editor(
        &mut self,
        name: &str,
        text: &mut String,
        limit: usize,
        multiline: Option<Vec2>,
        flags: i32,
        accept_return: bool,
    ) -> bool {
        let key = self.id(name);
        let size = self.resolve_size(
            multiline.unwrap_or(Vec2::ZERO),
            vec2(
                self.item_width(),
                if multiline.is_some() {
                    self.line_height() * 8.
                } else {
                    self.frame_height()
                },
            ),
        );
        let rect = Rect::from_min_size(self.cursor(), size);
        let request = self.focus_in == Some(0);
        let item = self.submit(key, rect, true, false);
        let id = Id::unique(("edit", key));
        // submit already routes confirm to the previously selected item.
        // A newly opened panel can focus its first field during this draw,
        // but the press that opened the panel belongs to the previous menu.
        let focus = request || item.clicked || item.hovered && self.input.mouse[0].press.pressed;
        if focus && !item.disabled {
            self.state.input_text_state = key;
            self.state.active_id = key;
            self.canvas.ctx.memory_mut(|m| m.request_focus(id));
        }
        if !item.visible && self.state.input_text_state != key {
            return false;
        }
        self.surface(item, 7);
        self.side_label(rect, name);
        let inner = rect.shrink2(self.style.padding());
        let mut ui = egui::Ui::new(
            self.canvas.ctx.clone(),
            Id::unique(("editor", key)),
            UiBuilder::new()
                .layer_id(self.painter().layer_id())
                .max_rect(inner),
        );
        ui.set_clip_rect(self.w().inner.intersect(rect));
        let before = text.clone();
        let edit = if multiline.is_some() {
            TextEdit::multiline(text)
        } else {
            TextEdit::singleline(text)
        };
        let edit = if accept_return {
            edit
        } else {
            edit.return_key(None)
        };
        let readonly = flags & (1 << 14) != 0 || item.disabled;
        let response = ui.put(
            inner,
            edit.id(id)
                .frame(EditFrame::NONE)
                .margin(0)
                .font(self.font())
                .text_color(self.style.paint(0))
                .desired_width(inner.width().max(1.))
                .char_limit(limit)
                .password(flags & (1 << 15) != 0)
                .interactive(!readonly),
        );
        if response.has_focus() && !readonly {
            self.state.active_id = key;
            self.state.input_text_state = key;
        }
        if self.state.input_text_state == key && !readonly {
            self.active_editor_drawn = key;
        }
        let enter = accept_return
            && self.state.input_text_state == key
            && (self.input.key(self.state.io.key(13) as i32).pressed
                || self.input.key(self.state.io.key(24) as i32).pressed);
        // The script can focus a second field immediately after a submission.
        // egui exposes this frame's key events to both widgets. The Return
        // that left a name field must not insert a newline in its description.
        if enter && multiline.is_none() {
            self.canvas.ctx.input_mut(|i| {
                i.events.retain(|e| {
                    !matches!(
                        e,
                        egui::Event::Key {
                            key: egui::Key::Enter,
                            pressed: true,
                            ..
                        }
                    )
                });
            });
        }
        if (response.lost_focus() || enter && multiline.is_none())
            && self.state.input_text_state == key
        {
            self.clear_active();
        }
        if text.len() > limit {
            text.truncate(text.floor_char_boundary(limit));
        }
        if *text != before {
            if flags & 4 != 0 {
                text.make_ascii_uppercase()
            }
            text.retain(|ch| match flags {
                f if f & 8 != 0 && ch.is_whitespace() => false,
                f if f & 2 != 0 => ch.is_ascii_hexdigit(),
                f if f & 1 != 0 => ch.is_ascii_digit() || ".-+*/".contains(ch),
                _ => true,
            });
        }
        if flags & 32 != 0 {
            enter
        } else {
            *text != before
        }
    }
    pub fn number(
        &mut self,
        name: &str,
        values: &mut [f64],
        action: Numeric,
        format: &str,
        integral: bool,
    ) -> bool {
        let width = self.item_width();
        let gap = self.style.pair(15).x;
        let cells = values.len().max(1) as f32;
        let cell = ((width - (cells - 1.) * gap) / cells).max(1.);
        let mut edited = false;
        self.push_id(name);
        for (i, value) in values.iter_mut().enumerate() {
            if i > 0 {
                self.same_line(0., gap);
            }
            let id = self.id(i.to_le_bytes());
            let rect = Rect::from_min_size(self.cursor(), vec2(cell, self.frame_height()));
            let item = self.submit(id, rect, true, false);
            let old = *value;
            self.surface(item, 7);
            let key = if item.focused && !self.state.nav_disable_highlight {
                self.input.movement.x as f64
            } else {
                0.
            };
            match action {
                Numeric::Slider { min, max } => {
                    if item.active && self.input.mouse[0].press.down {
                        let fraction = ((self.input.at.x - rect.min.x) / cell).clamp(0., 1.);
                        *value = min + (max - min) * f64::from(fraction);
                    }
                    if key != 0. {
                        *value += key * if integral { 1. } else { (max - min) / 100. }
                    }
                    *value = value.clamp(min.min(max), min.max(max));
                    let f = if min == max {
                        0.
                    } else {
                        ((*value - min) / (max - min)) as f32
                    };
                    let thumb = self.style.var(20).min(cell);
                    self.painter().rect_filled(
                        Rect::from_min_size(
                            rect.min + vec2((cell - thumb) * f, 2.),
                            vec2(thumb, rect.height() - 4.),
                        ),
                        self.style.var(21),
                        self.style.paint(if item.active { 20 } else { 19 }),
                    );
                }
                Numeric::Drag { speed, min, max } => {
                    if item.active && self.input.mouse[0].press.pressed {
                        self.drag_start = Some((id, old));
                    }
                    if item.active
                        && let Some((_, initial)) = self.drag_start.filter(|(k, _)| *k == id)
                    {
                        *value = initial
                            + (self.input.at.x - self.input.mouse[0].start.x) as f64 * speed;
                    }
                    *value += key * speed;
                    if min < max {
                        *value = value.clamp(min, max)
                    }
                }
                Numeric::Input { step, fast } => {
                    let ctx = self.canvas.ctx.clone();
                    let mut ui = egui::Ui::new(
                        ctx,
                        Id::unique(("number", id)),
                        UiBuilder::new()
                            .layer_id(self.painter().layer_id())
                            .max_rect(rect),
                    );
                    ui.set_clip_rect(self.w().inner.intersect(rect));
                    let mut edit =
                        egui::DragValue::new(value).speed(if self.state.io.key_ctrl && fast > 0. {
                            fast
                        } else {
                            step.max(if integral { 1. } else { 0.01 })
                        });
                    if integral {
                        edit = edit.fixed_decimals(0);
                    }
                    let r = ui.put(rect, edit);
                    if r.has_focus() {
                        self.state.input_text_state = id;
                        self.active_editor_drawn = id;
                        self.state.active_id = id;
                    } else if self.state.input_text_state == id {
                        self.clear_active();
                    }
                }
            }
            if integral {
                *value = value.round();
            }
            edited |= *value != old;
            if !matches!(action, Numeric::Input { .. }) && item.visible {
                let text = number_label(*value, format, integral);
                self.place_text(rect, &text, Vec2::splat(0.5), self.style.paint(0));
            }
            if i + 1 == cells as usize {
                self.side_label(rect, name);
            }
        }
        self.pop_id();
        edited
    }
    pub fn color_button(&mut self, name: &str, v: [f32; 4], size: Vec2) -> bool {
        let rect = Rect::from_min_size(
            self.cursor(),
            self.resolve_size(size, Vec2::splat(self.frame_height())),
        );
        let item = self.submit(self.id(name), rect, true, false);
        if item.visible {
            self.painter().rect(
                rect,
                self.style.var(12),
                rgba_float(v),
                Stroke::new(1., self.style.paint(5)),
                StrokeKind::Inside,
            );
            self.focus_border(item);
        }
        item.clicked
    }
    pub fn color_edit(&mut self, name: &str, v: &mut [f32; 4], alpha: bool, picker: bool) -> bool {
        let old = *v;
        let id = self.id(name);
        if !picker {
            if self.color_button(name, *v, Vec2::ZERO) {
                self.palette = Some((id, old));
                self.open_popup(id, self.last.rect.left_bottom());
            }
            self.side_label(self.last.rect, name);
            if !self.begin_popup_id(id, "##colors", 0, None, false) {
                return false;
            }
        }
        let size = vec2(self.item_width().max(100.), self.frame_height() * 5.);
        let rect = Rect::from_min_size(self.cursor(), size);
        let mut ui = egui::Ui::new(
            self.canvas.ctx.clone(),
            Id::unique(("picker", id)),
            UiBuilder::new()
                .layer_id(self.painter().layer_id())
                .max_rect(rect),
        );
        ui.set_clip_rect(self.w().inner);
        let mut hsva = egui::ecolor::Hsva::from_srgba_unmultiplied(rgba(*v).to_le_bytes());
        let mode = if alpha {
            egui::color_picker::Alpha::OnlyBlend
        } else {
            egui::color_picker::Alpha::Opaque
        };
        if egui::color_picker::color_picker_hsva_2d(&mut ui, &mut hsva, mode) {
            *v = unpack(u32::from_le_bytes(hsva.to_srgba_unmultiplied()));
        }
        self.advance(ui.min_rect());
        if !picker {
            if self.button("Revert", Vec2::ZERO, false, false, 0)
                && let Some((_, initial)) = self.palette.filter(|(k, _)| *k == id)
            {
                *v = initial;
            }
            self.same_line(0., -1.);
            if self.button("Done", Vec2::ZERO, false, false, 0) {
                self.close_popup();
            }
            self.end_popup();
        }
        old != *v
    }
    pub fn plot(
        &mut self,
        name: &str,
        values: &[f32],
        overlay: &str,
        minimum: f32,
        maximum: f32,
        size: Vec2,
        bars: bool,
    ) {
        let area = Rect::from_min_size(
            self.cursor(),
            self.resolve_size(size, vec2(self.item_width(), self.frame_height() * 2.)),
        );
        let item = self.submit(self.id(name), area, false, false);
        if !item.visible {
            return;
        }
        self.surface(item, 7);
        let clip = area.shrink2(self.style.padding());
        let p = self.painter().with_clip_rect(clip);
        let min = if minimum >= f32::MAX {
            values.iter().copied().fold(f32::MAX, f32::min)
        } else {
            minimum
        };
        let max = if maximum >= f32::MAX {
            values.iter().copied().fold(f32::MIN, f32::max)
        } else {
            maximum
        };
        let len = values.len().max(1);
        let y = |v: f32| {
            clip.bottom()
                - clip.height() * ((v - min) / (max - min).max(f32::EPSILON)).clamp(0., 1.)
        };
        let dx = clip.width() / len as f32;
        let col = if self.plot_colors.is_empty() {
            self.style.paint(if bars { 40 } else { 38 })
        } else {
            self.style.paint(18)
        };
        if bars {
            for (i, &v) in values.iter().enumerate() {
                let x = clip.left() + dx * i as f32;
                p.rect_filled(
                    Rect::from_two_pos(pos2(x, y(0.)), pos2(x + dx.max(1.), y(v))),
                    0.,
                    col,
                );
            }
        } else {
            let points = values
                .iter()
                .enumerate()
                .map(|(i, v)| pos2(clip.left() + i as f32 * dx, y(*v)))
                .collect();
            p.add(egui::Shape::line(points, Stroke::new(1., col)));
        }
        self.place_text(clip, overlay, vec2(0.5, 0.), self.style.paint(0));
        self.side_label(area, name);
    }
}
#[derive(Clone, Copy)]
pub enum Numeric {
    Slider { min: f64, max: f64 },
    Drag { speed: f64, min: f64, max: f64 },
    Input { step: f64, fast: f64 },
}
fn number_label(value: f64, spec: &str, integer: bool) -> String {
    let Some((pre, suffix)) = spec.split_once('%') else {
        return spec.into();
    };
    let Some((i, kind)) = suffix
        .char_indices()
        .find(|(_, c)| "diufgGeExX".contains(*c))
    else {
        return value.to_string();
    };
    let precision = suffix[..i]
        .split_once('.')
        .and_then(|(_, s)| s.parse::<usize>().ok())
        .unwrap_or(if integer { 0 } else { 3 })
        .min(12);
    let post = suffix[i + 1..].replace("%%", "%");
    let body = match kind {
        'x' => format!("{:x}", value as i64),
        'X' => format!("{:X}", value as i64),
        'd' | 'i' | 'u' => format!("{}", value as i64),
        'e' | 'E' => format!("{value:.precision$e}"),
        _ => format!("{value:.precision$}"),
    };
    format!("{pre}{body}{post}")
}
impl Interface {
    pub fn selection(&self, text: &str) -> Option<(i32, i32, i32)> {
        if self.state.input_text_state == 0 || self.state.input_text_state != self.last.id {
            return None;
        }
        let state =
            egui::TextEdit::load_state(&self.canvas.ctx, egui::Id::unique(("edit", self.last.id)))?;
        let range = state.cursor.char_range()?;
        let byte = |n| text.char_indices().nth(n).map_or(text.len(), |v| v.0) as i32;
        let pos = byte(range.primary.index.into());
        let anchor = byte(range.secondary.index.into());
        Some((pos, pos.min(anchor), pos.max(anchor)))
    }
}
