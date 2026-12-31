// SPDX-License-Identifier: Apache-2.0
use super::*;
use window::{LINK, NO_NAV};

pub(super) struct Group {
    start: Pos2,
    end: Pos2,
    indent: f32,
    line_y: f32,
    last_rect: Rect,
}

pub(super) struct Columns {
    pub widths: Vec<f32>,
    pub headers: Vec<String>,
    pub index: usize,
    pub base: Pos2,
    pub row_y: f32,
    pub bottom: f32,
    pub flags: i32,
    pub height: f32,
    pub row_count: usize,
    pub initialized: bool,
}
impl Columns {
    pub fn new(n: usize, size: f32, base: Pos2, flags: i32) -> Self {
        Self {
            widths: vec![size / n as f32; n],
            headers: vec![],
            index: 0,
            base,
            row_y: base.y,
            bottom: base.y,
            flags,
            height: 0.,
            row_count: 0,
            initialized: false,
        }
    }
    fn left(&self, index: usize) -> f32 {
        self.base.x
            + self.widths[..index.min(self.widths.len())]
                .iter()
                .sum::<f32>()
    }
    fn x(&self) -> f32 {
        self.left(self.index)
    }
    fn right(&self) -> f32 {
        self.x() + self.widths[self.index]
    }
}
impl Interface {
    pub fn cursor(&self) -> Pos2 {
        self.w().cursor
    }
    pub fn local_cursor(&self) -> Vec2 {
        let w = self.w();
        w.cursor - w.pos + w.scroll
    }
    pub fn local_start(&self) -> Vec2 {
        let w = self.w();
        w.origin - w.pos + w.scroll
    }
    pub fn window_min(&self) -> Vec2 {
        self.w().inner.min - self.pos() + self.w().padding - self.w().scroll
    }
    pub fn window_max(&self) -> Vec2 {
        self.w().inner.max - self.pos() - self.w().padding - self.w().scroll
    }
    pub fn available(&self) -> Vec2 {
        let w = self.w();
        let mut end = w.inner.max - w.padding;
        for i in 0..2 {
            if w.explicit[i] > 0. {
                end[i] = w.origin[i] + w.explicit[i];
            }
        }
        if let Some(c) = w.columns.last() {
            end.x = c.right() - self.style.pair(17).x;
        }
        (end - w.cursor).max(Vec2::ZERO)
    }
    pub fn set_cursor(&mut self, pos: Pos2) {
        let w = self.wm();
        w.cursor = pos;
        w.line_y = pos.y;
    }
    pub fn set_local(&mut self, pos: Vec2) {
        self.set_cursor(self.pos() + pos - self.scroll())
    }
    pub fn resolve_size(&self, requested: Vec2, default: Vec2) -> Vec2 {
        let available = self.available();
        let mut size = requested;
        for i in 0..2 {
            size[i] = if size[i] < 0. {
                (available[i] + size[i]).max(4.)
            } else if size[i] == 0. {
                default[i]
            } else {
                size[i]
            };
        }
        size
    }
    pub fn item_width(&self) -> f32 {
        let avail = self.available().x;
        let width = self.widths.last().copied().unwrap_or(0.);
        if width < 0. {
            (avail + width).max(1.)
        } else if width == 0. {
            (self.size().x * 0.65).min(avail).max(1.)
        } else {
            width
        }
    }
    pub fn item_height(&self) -> f32 {
        self.last.rect.height().max(0.)
    }
    pub(crate) fn advance(&mut self, r: Rect) {
        let gap = self.style.spacing();
        let cell = self.style.pair(17);
        let w = self.wm();
        w.extent = w.extent.max(r.max);
        let mut x = w.origin.x;
        if let Some(col) = w.columns.last_mut() {
            col.bottom = col.bottom.max(r.max.y + cell.y);
            x = col.x() + cell.x;
        }
        let bottom = if w.line_y == r.min.y {
            w.last_rect.max.y.max(r.max.y)
        } else {
            r.max.y
        };
        w.last_rect = r;
        w.last_rect.max.y = bottom;
        if w.horizontal {
            w.cursor = pos2(r.max.x + gap.x, r.min.y)
        } else {
            w.cursor = pos2(x + w.indent, bottom + gap.y);
        }
        if let Some(group) = self.groups.last_mut() {
            group.end = group.end.max(r.max);
        }
    }
    pub fn same_line(&mut self, offset: f32, spacing: f32) {
        let gap = if spacing >= 0. {
            spacing
        } else if offset > 0. {
            0.
        } else {
            self.style.spacing().x
        };
        let w = self.wm();
        if !w.last_rect.is_positive() && !w.last_rect.min.x.is_finite() {
            return;
        }
        let x = if offset > 0. {
            w.origin.x + offset + gap
        } else {
            w.last_rect.max.x + gap
        };
        w.cursor = pos2(x, w.last_rect.min.y);
        w.line_y = w.cursor.y;
    }
    pub fn dummy(&mut self, size: Vec2) {
        let r = Rect::from_min_size(self.cursor(), size);
        self.submit(0, r, false, false);
    }
    pub fn new_line(&mut self) {
        let h = self.line_height();
        let gap = self.style.spacing().y;
        let w = self.wm();
        w.cursor = pos2(
            w.origin.x + w.indent,
            (w.cursor.y + h).max(w.last_rect.max.y) + gap,
        );
        w.line_y = w.cursor.y;
    }
    pub fn align_text(&mut self) {
        let h = self.style.padding().y;
        self.wm().cursor.y += h;
    }
    pub fn indent(&mut self, d: f32, add: bool) {
        let d = if d == 0. { self.style.var(16) } else { d };
        let w = self.wm();
        let n = if add {
            w.indent + d
        } else {
            (w.indent - d).max(0.)
        };
        w.cursor.x += n - w.indent;
        w.indent = n;
    }
    pub fn begin_group(&mut self) {
        // A group occupies one item on the outer line. Its first item
        // must not inherit the height of a previous SameLine sibling.
        let w = self.w();
        self.groups.push(Group {
            start: w.cursor,
            end: w.cursor,
            indent: w.indent,
            line_y: w.line_y,
            last_rect: w.last_rect,
        });
        let w = self.wm();
        w.indent = (w.cursor.x - w.origin.x).max(0.);
        w.line_y = w.cursor.y;
        w.last_rect = Rect::NOTHING;
    }
    pub fn end_group(&mut self) {
        if let Some(group) = self.groups.pop() {
            let w = self.wm();
            w.indent = group.indent;
            w.line_y = group.line_y;
            w.last_rect = group.last_rect;
            let rect = Rect::from_min_max(group.start, group.end);
            self.last.rect = rect;
            self.last.visible = rect.intersects(self.w().inner);
            self.last.hovered = self.hovered(0) && rect.contains(self.input.at);
            self.advance(rect);
        }
    }
    pub fn push_flag(&mut self, flag: i32, on: bool) {
        let current = self.item_flags.last().copied().unwrap_or(0);
        self.item_flags
            .push(if on { current | flag } else { current & !flag });
    }
    pub fn pop_flag(&mut self) {
        self.item_flags.pop();
    }
    pub fn begin_disabled(&mut self, disabled: bool) {
        let prev = self.disabled.last().copied().unwrap_or(false);
        if !prev && disabled {
            self.style
                .push(0, [self.style.alpha * self.style.var(1), 0.]);
        }
        self.disabled.push(disabled || prev);
    }
    pub fn end_disabled(&mut self) {
        if self.disabled.pop() == Some(true) && !self.disabled.last().copied().unwrap_or(false) {
            self.style.pop(1)
        }
    }
    pub fn is_disabled(&self) -> bool {
        self.disabled.last().copied().unwrap_or(false)
            || self.item_flags.last().copied().unwrap_or(0) & 4 != 0
    }
    pub fn focus_here(&mut self, offset: i32) {
        if offset < 0 {
            if let Some(t) = self
                .widgets
                .iter()
                .rev()
                .nth((-1 - offset) as usize)
                .copied()
            {
                self.focus_target(t);
            }
        } else {
            self.focus_in = Some(offset);
        }
    }
    pub fn default_focus(&mut self) {
        if self.last.id != 0
            && !self.last.disabled
            && self.w().appearing
            && (self.state.nav_id == 0 || self.focus_window == self.current())
        {
            self.focus_target(Target {
                id: self.last.id,
                window: self.last.window,
                rect: self.last.rect,
            });
        }
    }
    fn focus_target(&mut self, t: Target) {
        if self.focus_window != t.window {
            self.focus(t.window);
            if self.focus_window != t.window {
                return;
            }
        }
        self.state.nav_id = t.id;
        if let Some(w) = self.windows.get_mut(&t.window) {
            let local = t.rect.translate(-w.pos.to_vec2());
            w.info.nav_rect_rel = [local.min.x, local.min.y, local.max.x, local.max.y];
            for i in 0..2 {
                let low = t.rect.min[i] - w.inner.min[i];
                let high = t.rect.max[i] - w.inner.max[i];
                if low < 0. {
                    w.scroll_to(i, w.scroll[i] + low - w.padding[i]);
                } else if high > 0. {
                    w.scroll_to(i, w.scroll[i] + high + w.padding[i]);
                }
            }
        }
    }
    /// Current preview while the controller's menu-window button is held.
    pub fn windowing_target(&self) -> Option<&[u8]> {
        self.switching_to
            .map(|id| self.windows[&id].name.as_bytes())
    }

    fn visible_target(&self, item: Target) -> bool {
        item.rect
            .intersect(self.windows[&item.window].inner)
            .is_positive()
    }

    // Cycle in UI submission order. Using window z order here would change
    // the next destination every time focus moves. Skip labels, empty panels
    // and controls outside their scrolling child.
    fn switch_pane(&mut self) -> bool {
        let held = self.input.nav[3];
        if !held.down && self.switching_to.is_none() {
            return false;
        }
        let Some(from) = self.windows.get(&self.focus_window).map(|w| w.root) else {
            self.switching_to = None;
            return false;
        };
        if !self.popups.is_empty()
            || self.input.cancel
            || self.windows[&from].info.flags & LINK == 0
        {
            self.switching_to = None;
            return false;
        }
        if held.pressed {
            self.switching_to = Some(from);
        }
        let Some(id) = self.switching_to else {
            return false;
        };
        let step = i32::from(self.input.nav[13].pressed) - i32::from(self.input.nav[12].pressed);
        if step != 0 {
            let mut panes = Vec::new();
            for &item in &self.widgets {
                let root = self.windows[&item.window].root;
                if self.windows[&root].info.flags & LINK != 0
                    && !panes.contains(&root)
                    && self.visible_target(item)
                {
                    panes.push(root);
                }
            }
            if let Some(at) = panes.iter().position(|&pane| pane == id) {
                let next = (at as i32 + step).rem_euclid(panes.len() as i32) as usize;
                self.switching_to = Some(panes[next]);
            }
        }
        self.state.nav_input_source = 3;
        self.state.nav_disable_highlight = false;
        self.state.nav_disable_mouse_hover = true;
        if !held.down
            && let Some(destination) = self.switching_to.take()
            && destination != from
            && let Some(item) =
                self.widgets.iter().copied().find(|&t| {
                    self.windows[&t.window].root == destination && self.visible_target(t)
                })
        {
            self.focus_target(item);
        }
        true
    }

    pub(super) fn navigate(&mut self) {
        let motion = self.input.movement;
        let tab = self.input.tab;
        if self.state.input_text_state != 0 || self.widgets.is_empty() {
            self.switching_to = None;
            return;
        }
        if self.switch_pane() {
            return;
        }
        if motion == Vec2::ZERO && tab == 0 && !self.input.activate {
            return;
        }
        self.state.nav_input_source = if self.input.nav.iter().any(|p| p.hit(true)) {
            3
        } else {
            2
        };
        self.state.nav_disable_mouse_hover = true;
        self.state.nav_disable_highlight = false;
        let selected = self
            .widgets
            .iter()
            .position(|w| w.id == self.state.nav_id && w.window == self.focus_window);
        let choose = |t: &Target| {
            if let Some(p) = self.popups.last() {
                return self.is_family(p.id, t.window);
            }
            let Some(from) = self.windows.get(&self.focus_window) else {
                return true;
            };
            let to = self.windows[&t.window].root;
            self.focus_window == 0
                || from.root == to
                || (self.windows[&from.root].info.flags & self.windows[&to].info.flags & LINK != 0
                    && self.visible_target(*t))
        };
        let target = if let Some(n) = selected {
            let current = self.widgets[n];
            if tab != 0 {
                let len = self.widgets.len();
                (1..=len)
                    .map(|d| {
                        if tab > 0 {
                            (n + d) % len
                        } else {
                            (n + len - d) % len
                        }
                    })
                    .map(|i| self.widgets[i])
                    .find(choose)
            } else if motion != Vec2::ZERO {
                let origin = self.windows[&current.window].root;
                self.widgets
                    .iter()
                    .copied()
                    .filter(choose)
                    .filter(|c| c.id != current.id || c.window != current.window)
                    .filter_map(|c| {
                        let panel = self.windows[&c.window].root;
                        if origin == panel {
                            // Keep scrolling within the current pane until its edge.
                            return navigation_cost(current.rect, c.rect, motion)
                                .map(|cost| (false, cost, c));
                        }
                        let from = self.windows[&origin].bounds();
                        let to = self.windows[&panel].bounds();
                        let axis = usize::from(motion.y.abs() > motion.x.abs());
                        if (motion[axis] > 0. && to.min[axis] < from.max[axis])
                            || (motion[axis] < 0. && to.max[axis] > from.min[axis])
                        {
                            return None;
                        }
                        let clipped = c.rect.intersect(self.windows[&c.window].inner);
                        navigation_cost(current.rect, clipped, motion).map(|cost| (true, cost, c))
                    })
                    .min_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.total_cmp(&b.1)))
                    .map(|(_, _, c)| c)
            } else {
                Some(current)
            }
        } else {
            self.widgets
                .iter()
                .copied()
                .find(choose)
                .or_else(|| self.widgets.first().copied())
        };
        if let Some(t) = target {
            self.focus_target(t);
            if self.input.activate && selected.is_some() {
                self.state.nav_activate_id = t.id;
            }
        }
    }
    pub fn submit(&mut self, id: u32, rect: Rect, interactive: bool, repeat: bool) -> Item {
        let window = self.current();
        let flags = self.w().info.flags;
        let item_flags = self.item_flags.last().copied().unwrap_or(0);
        let disabled = self.is_disabled();
        // The editor bar is drawn above scripted menus. It must not be
        // the first navigation target for a pad press in the game below.
        // A click or explicit focus on the bar still enables navigation.
        let nav = interactive
            && !disabled
            && flags & NO_NAV == 0
            && item_flags & 8 == 0
            && (self.w().kind != WindowKind::Menu || self.focus_window == window);
        let target = Target { id, window, rect };
        if nav {
            self.widgets.push(target);
            if let Some(n) = self.focus_in {
                if n == 0 {
                    self.focus_target(target);
                    self.focus_in = None;
                } else {
                    self.focus_in = Some(n - 1);
                }
            } else if self.state.nav_id == 0
                && self.focus_window == window
                && !self.state.nav_disable_highlight
            {
                self.focus_target(target);
            }
        }
        let visible = rect.intersects(self.w().inner) && self.w().inner.is_positive();
        let at = self.input.at;
        let hover = visible
            && (self.state.hovered_id == 0 || self.state.hovered_id == id || !interactive)
            && !disabled
            && !self.state.nav_disable_mouse_hover
            && self.hover_window == window
            && rect.contains(at)
            && self.w().inner.contains(at)
            && self.gesture.is_none();
        let mouse = self.input.mouse[0].press;
        if hover && interactive {
            self.state.hovered_id = id;
            if mouse.pressed {
                self.state.active_id = id;
                if nav {
                    self.focus_target(target)
                }
                self.state.nav_input_source = 1;
            }
        }
        let active = interactive && id == self.state.active_id;
        let repeated = active && hover && (repeat || item_flags & 2 != 0) && mouse.repeated;
        let clicked = interactive
            && !disabled
            && (active && hover && mouse.released
                || repeated
                || self.state.nav_activate_id == id && self.focus_window == window);
        if active && mouse.released && self.state.input_text_state != id {
            self.state.active_id = 0;
        }
        let focused = nav && self.state.nav_id == id && self.focus_window == window;
        self.state.last_item_data = id;
        self.last = Item {
            id,
            window,
            rect,
            disabled,
            clicked,
            hovered: hover,
            focused,
            visible,
            active: active && !mouse.released,
        };
        self.advance(rect);
        self.last
    }
    pub fn is_hovered(&self, flags: i32) -> bool {
        self.last.hovered
            || flags & (1 << 7) != 0
                && self.last.disabled
                && self.hovered(0)
                && self.last.rect.contains(self.input.at)
    }
    pub fn mouse_in(&self, rect: Rect, clipped: bool) -> bool {
        rect.contains(self.input.at) && (!clipped || self.w().inner.contains(self.input.at))
    }
    pub fn visible(&self, r: Rect) -> bool {
        r.intersects(self.w().inner)
    }
    pub fn start_columns(&mut self, n: i32, size: Vec2, flags: i32) -> bool {
        if !(1..=512).contains(&n) {
            return false;
        }
        let width = self.resolve_size(size, self.available()).x;
        let c = Columns::new(n as usize, width, self.cursor(), flags);
        self.wm().columns.push(c);
        true
    }
    pub fn legacy_columns(&mut self, n: i32, border: bool) {
        if !self.w().columns.is_empty() {
            self.end_columns();
        }
        if n > 1 {
            self.start_columns(n, Vec2::ZERO, if border { 1 << 9 } else { 0 });
            self.next_cell(Some(0));
        }
    }
    pub fn setup_column(&mut self, name: &str, flags: i32, width: f32) {
        if let Some(c) = self.wm().columns.last_mut() {
            let idx = c.headers.len();
            if idx >= c.widths.len() {
                return;
            }
            c.headers.push(name.to_string());
            if width > 0. && flags & 8 == 0 {
                let diff = c.widths[idx] - width;
                c.widths[idx] = width;
                let remaining = c.widths.len() - idx - 1;
                if remaining > 0 {
                    for w in &mut c.widths[idx + 1..] {
                        *w = (*w + diff / remaining as f32).max(1.);
                    }
                }
            }
        }
    }
    pub fn headers(&mut self) {
        if let Some(c) = self.w().columns.last() {
            let headers = c.headers.clone();
            self.next_row(0.);
            for name in headers {
                self.next_cell(None);
                self.label(&name, None, false);
            }
        }
    }
    pub fn column(&self) -> i32 {
        self.w().columns.last().map_or(0, |c| c.index as i32)
    }
    pub fn column_count(&self) -> i32 {
        self.w().columns.last().map_or(1, |c| c.widths.len() as i32)
    }
    pub fn column_size(&self, index: i32, offset: bool) -> f32 {
        let Some(c) = self.w().columns.last() else {
            return self.available().x;
        };
        let i = if index < 0 { c.index } else { index as usize };
        if offset {
            c.left(i) - self.pos().x
        } else {
            c.widths.get(i).copied().unwrap_or_default()
        }
    }
    pub fn set_column(&mut self, index: i32, value: f32, offset: bool) {
        let pos = self.pos().x;
        let Some(c) = self.wm().columns.last_mut() else {
            return;
        };
        let i = if index < 0 { c.index } else { index as usize };
        if offset && i > 0 && i <= c.widths.len() {
            c.widths[i - 1] = (value + pos - c.left(i - 1)).max(1.);
        } else if !offset && i < c.widths.len() {
            c.widths[i] = value.max(1.);
        }
    }
    pub fn next_row(&mut self, h: f32) {
        let Some(c) = self.wm().columns.last_mut() else {
            return;
        };
        c.row_y = c.bottom.max(c.row_y + c.height);
        c.height = h;
        c.index = 0;
        c.initialized = false;
        c.row_count += 1;
        if c.flags & 64 != 0 && c.row_count % 2 == 0 {
            self.row_color(0, rgba(self.style.col(46, 1.)), -1);
        }
    }
    pub fn row_color(&self, target: i32, col: u32, index: i32) {
        let Some(c) = self.w().columns.last() else {
            return;
        };
        let (a, b) = if target == 3 {
            let n = if index < 0 { c.index } else { index as usize };
            (c.left(n), c.left(n + 1))
        } else {
            (c.base.x, c.left(c.widths.len()))
        };
        let area = Rect::from_min_max(
            pos2(a, c.row_y),
            pos2(b, c.bottom.max(c.row_y + self.frame_height().max(c.height))),
        );
        self.canvas
            .painter(self.current())
            .rect_filled(area, 0., color(col));
    }
    pub fn next_cell(&mut self, column: Option<i32>) -> bool {
        let cell = self.style.pair(17);
        let Some(c) = self.w().columns.last() else {
            return false;
        };
        let mut n = column.map_or(if c.initialized { c.index + 1 } else { 0 }, |v| v as usize);
        if n >= c.widths.len() {
            if column.is_some() {
                return false;
            }
            self.next_row(0.);
            n = 0;
        }
        let w = self.wm();
        let c = w.columns.last_mut().unwrap();
        c.index = n;
        c.initialized = true;
        w.cursor = pos2(c.x() + cell.x, c.row_y + cell.y);
        w.line_y = w.cursor.y;
        w.last_rect = Rect::NOTHING;
        w.inner.intersects(Rect::from_min_size(
            w.cursor,
            vec2(c.widths[c.index], c.height.max(16.)),
        ))
    }
    pub fn end_columns(&mut self) {
        let Some(c) = self.wm().columns.pop() else {
            return;
        };
        let rect = Rect::from_min_max(
            c.base,
            pos2(c.left(c.widths.len()), c.bottom.max(c.row_y + c.height)),
        );
        if c.flags & 0x780 != 0 {
            let painter = self.canvas.painter(self.current());
            for i in 1..c.widths.len() {
                painter.line_segment(
                    [pos2(c.left(i), c.base.y), pos2(c.left(i), rect.max.y)],
                    Stroke::new(1., self.style.paint(44)),
                );
            }
        }
        self.advance(rect);
    }
}
fn navigation_cost(from: Rect, to: Rect, direction: Vec2) -> Option<f32> {
    let axis = usize::from(direction.y.abs() > direction.x.abs());
    let other = 1 - axis;
    let delta = to.center() - from.center();
    let forward = delta[axis] * direction[axis].signum();
    if forward < 0.25 {
        return None;
    }
    let gap = (from.min[other] - to.max[other])
        .max(to.min[other] - from.max[other])
        .max(0.);
    let advance = (from.min[axis] - to.max[axis])
        .max(to.min[axis] - from.max[axis])
        .max(0.);
    Some(advance + gap * 3.5 + delta[other].abs() * 0.30 + forward * 0.05)
}

impl Interface {
    /// Bounds of the visible rows in a fixed-height list.
    pub fn clip_rows(&self, count: i32, height: f32) -> (i32, i32) {
        let count = count.max(0);
        if height <= 0. {
            return (0, count);
        }
        let a = self.w().inner;
        let y = self.cursor().y;
        let start = (((a.min.y - y) / height).floor() as i32).clamp(0, count);
        let end = (((a.max.y - y) / height).ceil() as i32).clamp(start, count);
        (start, end)
    }
    pub fn allow_overlap(&mut self) {
        if self.state.hovered_id == self.last.id {
            self.state.hovered_id = 0;
        }
    }
}
