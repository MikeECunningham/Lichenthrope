// SPDX-License-Identifier: Apache-2.0
use super::*;
impl Interface {
    pub fn open_popup(&mut self, id: u32, anchor: Pos2) {
        if self
            .popups
            .get(self.current_popup)
            .is_some_and(|p| p.id == id)
        {
            return;
        }
        self.popups.truncate(self.current_popup);
        self.popups.push(Popup {
            opened: self.frame,
            id,
            anchor,
            opening: self.input.at,
            old_focus: self.focus_window,
            modal: false,
        });
    }
    pub fn popup_open(&self, id: u32, flags: i32) -> bool {
        // AnyPopupId ignores the name. AnyPopupLevel searches the whole
        // stack. Inside a modal, the next level represents its child menu.
        let any_id = flags & (1 << 7) != 0;
        if flags & (1 << 8) != 0 {
            self.popups.iter().any(|p| any_id || p.id == id)
        } else {
            self.popups
                .get(self.current_popup)
                .is_some_and(|p| any_id || p.id == id)
        }
    }
    pub fn close_popup(&mut self) {
        let n = self.current_popup.saturating_sub(1);
        if let Some(p) = self.popups.get(n).copied() {
            self.popups.truncate(n);
            self.focus(p.old_focus);
        }
    }
    pub fn opening(&self) -> Pos2 {
        self.popups.last().map_or(self.input.at, |p| p.opening)
    }
    pub(super) fn update_popups(&mut self, clicked: bool) {
        if self.input.cancel && self.popups.last().is_some_and(|p| !p.modal) {
            let p = self.popups.pop().unwrap();
            self.focus(p.old_focus);
        }
        if clicked {
            while let Some(p) = self.popups.last().copied() {
                if self.is_family(p.id, self.hover_window) {
                    break;
                }
                if p.modal {
                    self.hover_window = 0;
                    self.focus(p.id);
                    break;
                }
                self.popups.pop();
                self.hover_window = 0;
                self.focus(p.old_focus);
            }
        }
    }
    pub fn begin_popup_id(
        &mut self,
        id: Layer,
        title: &str,
        flags: i32,
        open: Option<&mut bool>,
        modal: bool,
    ) -> bool {
        if !self.popup_open(id, 0) {
            self.next = WindowOptions::default();
            return false;
        }
        let popup = &mut self.popups[self.current_popup];
        popup.modal = modal;
        let anchor = popup.anchor;
        let kind = if modal {
            WindowKind::Modal
        } else {
            WindowKind::Popup
        };
        if self.next.position.is_none() {
            self.next.position = Some(if modal {
                (self.state.io.screen().center(), 8, Vec2::splat(0.5))
            } else {
                (anchor, 1, Vec2::ZERO)
            });
        }
        let flags = if modal {
            flags | 32
        } else {
            flags | 1 | 2 | 4 | 32 | 64 | 256
        };
        if !self.begin_panel(id, title, kind, open, flags, true) {
            self.end();
            self.popups.truncate(self.current_popup);
            return false;
        }
        self.current_popup += 1;
        true
    }
    pub fn end_popup(&mut self) {
        self.current_popup = self.current_popup.saturating_sub(1);
        self.end();
    }
    pub fn context_id(&self, name: Option<&str>, scope: i32) -> u32 {
        if let Some(s) = name {
            return self.id(s);
        }
        if scope == 0 {
            return self.last.id;
        }
        self.id(if scope == 1 { "##context" } else { "##empty" })
    }
    pub fn context_popup(&mut self, name: Option<&str>, flags: i32, scope: i32) -> bool {
        let id = self.context_id(name, scope);
        let hit = match scope {
            0 => self.last.hovered,
            1 => self.hovered(0) && (flags & 64 == 0 || self.state.hovered_id == 0),
            _ => self.hover_window == 0,
        };
        if hit && self.input.button(flags & 31).press.released {
            self.open_popup(id, self.input.at)
        }
        self.begin_popup_id(id, "##context", 0, None, false)
    }
    pub fn begin_combo(&mut self, label: &str, preview: &str, flags: i32) -> bool {
        let next = std::mem::take(&mut self.next);
        let w = self.item_width().max(18.);
        let area = Rect::from_min_size(self.cursor(), vec2(w, self.frame_height()));
        let id = self.id(label);
        let item = self.submit(id, area, true, false);
        let p = self.canvas.painter(self.current());
        p.rect_filled(
            area,
            self.style.var(12),
            self.style.paint(if item.hovered { 8 } else { 7 }),
        );
        let h = area.height();
        if flags & 32 == 0 {
            let arrow = Rect::from_min_size(area.right_top() - vec2(h, 0.), Vec2::splat(h));
            p.rect_filled(
                arrow,
                self.style.var(12),
                self.style.paint(if item.hovered { 22 } else { 21 }),
            );
            let c = arrow.center();
            let r = h * 0.2;
            p.add(egui::Shape::convex_polygon(
                vec![
                    c - vec2(r, r * 0.5),
                    c + vec2(r, -r * 0.5),
                    c + vec2(0., r * 0.62),
                ],
                self.style.paint(0),
                Stroke::NONE,
            ));
        }
        if flags & 64 == 0 {
            p.with_clip_rect(Rect::from_min_max(area.min, area.max - vec2(h, 0.)))
                .text(
                    area.left_center() + vec2(self.style.padding().x, 0.),
                    Align2::LEFT_CENTER,
                    preview,
                    self.font(),
                    self.style.paint(0),
                );
        }
        self.focus_border(item);
        p.text(
            area.right_center() + vec2(self.style.pair(15).x, 0.),
            Align2::LEFT_CENTER,
            shown(label),
            self.font(),
            self.style.paint(0),
        );
        let popup = hash(id, "##combo");
        if item.clicked {
            self.open_popup(popup, area.left_bottom());
        }
        if !self.popup_open(popup, 0) {
            return false;
        }
        self.next = next;
        let rows = if flags & 2 != 0 {
            4.
        } else if flags & 8 != 0 {
            20.
        } else {
            9.
        };
        let height =
            (self.line_height() + self.style.spacing().y) * rows + self.style.pair(2).y * 2.;
        self.next.constraints.get_or_insert((
            vec2(w, 10.),
            vec2(w.max(260.), height.min(self.state.io.screen().height())),
        ));
        self.next.size.get_or_insert((vec2(w, 0.), 1));
        self.begin_popup_id(popup, "##combo", 0, None, false)
    }
    pub fn pick(
        &mut self,
        label: &str,
        current: &mut i32,
        items: &[String],
        limit: i32,
        list: bool,
    ) -> bool {
        let mut changed = false;
        let rows = if limit <= 0 {
            items.len().min(8)
        } else {
            limit as usize
        };
        let h =
            (self.line_height() + self.style.spacing().y) * rows as f32 + 2. * self.style.pair(2).y;
        let open = if list {
            self.begin_list(label, vec2(self.item_width(), h))
        } else {
            if limit > 0 {
                self.next.constraints = Some((
                    vec2(self.item_width(), 8.),
                    vec2(self.item_width().max(260.), h),
                ))
            }
            self.begin_combo(
                label,
                items.get(*current as usize).map_or("", String::as_str),
                0,
            )
        };
        if open {
            for (index, s) in items.iter().enumerate() {
                self.push_id(index.to_le_bytes());
                let selected = *current == index as i32;
                if self.selectable(s, selected, if list { 1 } else { 0 }, Vec2::ZERO) {
                    *current = index as i32;
                    changed = !selected;
                }
                if selected {
                    self.default_focus();
                }
                self.pop_id();
            }
            if list { self.end() } else { self.end_popup() }
        }
        changed
    }
    pub fn begin_list(&mut self, name: &str, size: Vec2) -> bool {
        let size = self.resolve_size(size, vec2(self.item_width(), self.frame_height() * 7.));
        let result = self.begin_child(self.id(name), size, true, 0);
        if !result {
            self.end();
        }
        result
    }
    pub fn tooltip(&mut self) {
        let p = if self.input.at.x < -1e7 {
            self.last.rect.left_bottom()
        } else {
            self.input.at + vec2(15., 12.)
        };
        self.next.position = Some((p, 1, Vec2::ZERO));
        self.begin_panel(
            TIP,
            "##tooltip",
            WindowKind::Tooltip,
            None,
            1 | 2 | 4 | 8 | 32 | 64 | 256 | 512 | 4096,
            true,
        );
    }
    pub fn begin_main_menu(&mut self) -> bool {
        self.next.position = Some((Pos2::ZERO, 1, Vec2::ZERO));
        self.next.size = Some((vec2(self.state.io.screen().width(), self.frame_height()), 1));
        self.style.push(2, [6., 0.]);
        let show = self.begin_panel(
            hash(0, "##main-menu"),
            "##MainMenuBar",
            WindowKind::Menu,
            None,
            1 | 2 | 4 | 8 | 32 | 256 | 4096,
            false,
        );
        self.style.pop(1);
        if !show {
            self.end();
        }
        show
    }
    pub fn menu_bar(&mut self) -> bool {
        if self.w().info.flags & 1024 == 0 {
            return false;
        }
        self.menu_stack.push((self.cursor(), self.w().horizontal));
        self.wm().horizontal = true;
        true
    }
    pub fn end_bar(&mut self) {
        if let Some((cursor, h)) = self.menu_stack.pop() {
            let height = self.frame_height();
            self.set_cursor(cursor + vec2(0., height));
            self.wm().horizontal = h;
        }
    }
    pub fn menu(&mut self, label: &str, enabled: bool) -> bool {
        let horizontal = self.w().horizontal;
        let id = hash(self.id(label), "##menu");
        self.begin_disabled(!enabled);
        let clicked = self.menu_row(label, if horizontal { "" } else { "›" }, false);
        self.end_disabled();
        let item = self.last;
        if enabled
            && (clicked
                || item.hovered && !self.popups.is_empty() && self.input.delta != Vec2::ZERO)
        {
            self.open_popup(
                id,
                if horizontal {
                    item.rect.left_bottom()
                } else {
                    item.rect.right_top()
                },
            );
        }
        if !self.popup_open(id, 0) {
            return false;
        }
        self.next.size = Some((vec2(235., 0.), 1));
        self.begin_popup_id(id, "##menu", 0, None, false)
    }
    fn menu_row(&mut self, label: &str, shortcut: &str, checked: bool) -> bool {
        let horizontal = self.w().horizontal;
        let width = if horizontal {
            self.measure(label, true, 0.).x + self.style.padding().x * 2.
        } else {
            self.available().x.max(120.)
        };
        let r = Rect::from_min_size(self.cursor(), vec2(width, self.frame_height()));
        let item = self.submit(self.id(label), r, true, false);
        let p = self.canvas.painter(self.current());
        if item.hovered || item.focused && !self.state.nav_disable_highlight {
            p.rect_filled(r, 0., self.style.paint(25));
        }
        let c = self.style.paint(if item.disabled { 1 } else { 0 });
        p.text(
            r.left_center() + vec2(self.style.padding().x, 0.),
            Align2::LEFT_CENTER,
            shown(label),
            self.font(),
            c,
        );
        p.text(
            r.right_center() - vec2(4., 0.),
            Align2::RIGHT_CENTER,
            if checked { "✓" } else { shortcut },
            self.font(),
            c,
        );
        item.clicked
    }
    pub fn menu_item(&mut self, label: &str, shortcut: &str, checked: bool, enabled: bool) -> bool {
        self.begin_disabled(!enabled);
        let clicked = self.menu_row(label, shortcut, checked);
        self.end_disabled();
        if clicked {
            if let Some(first) = self.popups.first().copied() {
                self.focus(first.old_focus);
            }
            self.popups.clear();
        }
        clicked
    }
    pub fn tree(
        &mut self,
        id: u32,
        label: &str,
        flags: i32,
        header: bool,
        close: Option<&mut bool>,
    ) -> bool {
        let leaf = flags & 256 != 0;
        if let Some((open, cond)) = self.next_open.take() {
            if cond <= 1 || !self.open.contains_key(&id) {
                self.open.insert(id, open);
            }
        }
        let mut open = leaf || *self.open.entry(id).or_insert(flags & 32 != 0);
        let r = Rect::from_min_size(self.cursor(), vec2(self.available().x, self.frame_height()));
        let item = self.submit(id, r, true, false);
        if item.clicked {
            if let Some(show) = close.filter(|_| self.input.at.x >= r.max.x - r.height()) {
                *show = false;
            } else if !leaf {
                open = !open;
                self.open.insert(id, open);
            }
        }
        let paint = self.canvas.painter(self.current());
        if header || flags & 3 != 0 || item.hovered {
            paint.rect_filled(
                r,
                self.style.var(12),
                self.style.paint(if item.hovered { 25 } else { 24 }),
            );
        }
        if !leaf || flags & 512 != 0 {
            paint.text(
                r.left_center() + vec2(3., 0.),
                Align2::LEFT_CENTER,
                if flags & 512 != 0 {
                    "•"
                } else if open {
                    "▼"
                } else {
                    "▶"
                },
                self.font(),
                self.style.paint(0),
            );
        }
        paint.text(
            r.left_center() + vec2(self.style.var(16), 0.),
            Align2::LEFT_CENTER,
            shown(label),
            self.font(),
            self.style.paint(0),
        );
        self.focus_border(item);
        if open && !header && flags & 8 == 0 {
            self.tree_push(id);
        }
        open
    }
    pub fn tree_push(&mut self, id: u32) {
        self.ids.push(id);
        self.indent(0., true);
    }
    pub fn tree_pop(&mut self) {
        self.pop_id();
        self.indent(0., false);
    }
    pub fn demo(&mut self, show: &mut bool) {
        self.next.size = Some((vec2(380., 240.), 4));
        if self.begin("Interface inspector", Some(show), 0) {
            self.label(
                &format!(
                    "{} windows  /  {} controls",
                    self.windows_order.len(),
                    self.widgets.len()
                ),
                None,
                false,
            );
            self.label(
                &format!("Pointer  {:.0}, {:.0}", self.input.at.x, self.input.at.y),
                None,
                false,
            );
            self.label(
                &format!("Focused item  {:08x}", self.state.nav_id),
                None,
                false,
            );
            self.progress(
                (self.input.time * 0.2).fract() as f32,
                vec2(-1., 0.),
                Some("Frame clock"),
            );
            if self.button("Close", Vec2::ZERO, false, false, 0) {
                *show = false;
            }
        }
        self.end();
    }
}
