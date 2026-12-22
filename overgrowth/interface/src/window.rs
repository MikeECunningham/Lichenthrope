// SPDX-License-Identifier: Apache-2.0
use super::*;
const NO_TITLE: i32 = 1;
const NO_RESIZE: i32 = 2;
const NO_MOVE: i32 = 4;
const NO_SCROLLBAR: i32 = 8;
const NO_SCROLL_MOUSE: i32 = 16;
const NO_COLLAPSE: i32 = 32;
const AUTO_RESIZE: i32 = 64;
const NO_BACKGROUND: i32 = 128;
const NO_MOUSE: i32 = 512;
const HORIZONTAL: i32 = 2048;
const NO_FOCUS: i32 = 4096;
const ALWAYS_VERTICAL: i32 = 16384;
const ALWAYS_HORIZONTAL: i32 = 32768;
pub(super) const LINK: i32 = 1 << 17;
pub(super) const NO_NAV: i32 = 1 << 18;

pub struct WindowInfo {
    pub id: u32,
    pub flags: i32,
    pub pos: [f32; 2],
    pub size: [f32; 2],
    pub scroll: [f32; 2],
    pub scroll_max: [f32; 2],
    pub was_active: bool,
    pub clip_rect: [f32; 4],
    pub draw_list: Layer,
    pub nav_rect_rel: [f32; 4],
}
#[derive(Default)]
pub struct WindowOptions {
    pub position: Option<(Pos2, i32, Vec2)>,
    pub size: Option<(Vec2, i32)>,
    pub content: Option<Vec2>,
    pub alpha: Option<f32>,
    pub focus: bool,
    pub collapsed: Option<(bool, i32)>,
    pub constraints: Option<(Vec2, Vec2)>,
    pub smooth_fit: bool,
}
#[derive(Default, PartialEq, Eq, Clone, Copy)]
pub enum WindowKind {
    #[default]
    Regular,
    Child,
    Menu,
    Popup,
    Modal,
    Tooltip,
}
pub(super) struct Window {
    pub info: WindowInfo,
    pub name: Box<str>,
    pub kind: WindowKind,
    pub updated: i32,
    pub first: bool,
    pub appearing: bool,
    pub collapsed: bool,
    pub scale: f32,
    pub parent: Layer,
    // Child panels share the navigation group and stacking of their root.
    pub root: Layer,
    pub depth: usize,
    pub id_depth: usize,
    pub pos: Pos2,
    pub size: Vec2,
    pub origin: Pos2,
    pub inner: Rect,
    pub content: Vec2,
    pub extent: Pos2,
    pub cursor: Pos2,
    pub line_y: f32,
    pub last_rect: Rect,
    pub indent: f32,
    pub columns: Vec<Columns>,
    pub horizontal: bool,
    pub scroll: Vec2,
    pub scroll_max: Vec2,
    pub scroll_request: [Option<f32>; 2],
    pub scrollbars: [bool; 2],
    pub padding: Vec2,
    pub title: f32,
    pub alpha: f32,
    pub border: bool,
    pub constraints: (Vec2, Vec2),
    pub fitted: Vec2,
    pub explicit: Vec2,
    pub child_allocation: Option<Rect>,
}
impl Window {
    fn new(id: u32, name: &str) -> Self {
        Self {
            info: WindowInfo {
                id,
                flags: 0,
                pos: [0.; 2],
                size: [0.; 2],
                scroll: [0.; 2],
                scroll_max: [0.; 2],
                was_active: false,
                clip_rect: [0.; 4],
                draw_list: id,
                nav_rect_rel: [0.; 4],
            },
            name: name.into(),
            kind: WindowKind::Regular,
            updated: -1,
            first: true,
            appearing: true,
            collapsed: false,
            scale: 1.,
            parent: 0,
            root: id,
            depth: 0,
            id_depth: 0,
            pos: pos2(60., 60.),
            size: vec2(320., 180.),
            origin: Pos2::ZERO,
            inner: Rect::NOTHING,
            content: Vec2::ZERO,
            extent: Pos2::ZERO,
            cursor: Pos2::ZERO,
            line_y: 0.,
            last_rect: Rect::NOTHING,
            indent: 0.,
            columns: vec![],
            horizontal: false,
            scroll: Vec2::ZERO,
            scroll_max: Vec2::ZERO,
            scroll_request: [None; 2],
            scrollbars: [false; 2],
            padding: Vec2::ZERO,
            title: 0.,
            alpha: 1.,
            border: false,
            fitted: Vec2::ZERO,
            constraints: (Vec2::splat(1.), Vec2::splat(f32::MAX)),
            explicit: Vec2::ZERO,
            child_allocation: None,
        }
    }
    pub fn bounds(&self) -> Rect {
        Rect::from_min_size(
            self.pos,
            if self.collapsed {
                vec2(self.size.x, self.title)
            } else {
                self.size
            },
        )
    }
    pub fn accepts(&self, cond: i32) -> bool {
        cond <= 1 || cond & 6 != 0 && self.first || cond & 8 != 0 && self.appearing
    }
    pub fn scroll_to(&mut self, axis: usize, x: f32) {
        if axis < 2 {
            self.scroll_request[axis] = Some(x.max(0.));
        }
    }
    fn sync(&mut self) {
        self.info.pos = self.pos.into();
        self.info.size = self.bounds().size().into();
        self.info.scroll = self.scroll.into();
        self.info.scroll_max = self.scroll_max.into();
        self.info.clip_rect = [
            self.inner.min.x,
            self.inner.min.y,
            self.inner.max.x,
            self.inner.max.y,
        ];
    }
}
#[derive(Clone, Copy)]
pub(super) struct Popup {
    pub opened: i32,
    pub id: Layer,
    pub anchor: Pos2,
    pub old_focus: u32,
    pub opening: Pos2,
    pub modal: bool,
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Motion {
    Move,
    Resize,
    Thumb(usize),
}
#[derive(Clone, Copy)]
pub(super) struct Gesture {
    window: u32,
    kind: Motion,
    last: Pos2,
}

impl Interface {
    pub(super) fn w(&self) -> &Window {
        self.windows.get(&self.current()).expect("UI pass active")
    }
    pub(super) fn wm(&mut self) -> &mut Window {
        let id = self.current();
        self.windows.get_mut(&id).expect("UI pass active")
    }
    pub fn window(&self) -> Option<&WindowInfo> {
        self.windows.get(&self.current()).map(|w| &w.info)
    }
    pub fn window_id(&self, which: Option<&str>) -> Layer {
        which.map_or_else(|| self.current(), |s| hash(0, s))
    }
    pub fn scale(&mut self, scale: f32) {
        self.wm().scale = scale.clamp(0.05, 10.)
    }
    pub fn pos(&self) -> Pos2 {
        self.w().pos
    }
    pub fn size(&self) -> Vec2 {
        self.w().bounds().size()
    }
    pub fn collapsed(&self) -> bool {
        self.w().collapsed
    }
    pub fn appearing(&self) -> bool {
        self.w().appearing
    }
    pub fn set_pos(&mut self, id: Layer, value: Pos2, cond: i32) {
        if let Some(w) = self.windows.get_mut(&id).filter(|w| w.accepts(cond)) {
            let delta = value - w.pos;
            w.pos = value;
            w.cursor += delta;
            w.origin += delta;
            w.inner = w.inner.translate(delta);
            w.sync();
        }
    }
    pub fn set_size(&mut self, id: Layer, value: Vec2, cond: i32) {
        if let Some(w) = self.windows.get_mut(&id).filter(|w| w.accepts(cond)) {
            for i in 0..2 {
                if value[i] > 0. {
                    w.size[i] = value[i]
                }
            }
            w.sync();
        }
    }
    pub fn set_collapsed(&mut self, id: Layer, state: bool, cond: i32) {
        if let Some(w) = self.windows.get_mut(&id).filter(|w| w.accepts(cond)) {
            w.collapsed = state;
            w.sync();
        }
    }
    pub fn scroll(&self) -> Vec2 {
        self.w().scroll
    }
    pub fn scroll_max(&self) -> Vec2 {
        self.w().scroll_max
    }
    pub fn set_scroll(&mut self, id: u32, axis: usize, value: f32) {
        if let Some(w) = self.windows.get_mut(&id) {
            w.scroll_to(axis, value);
        }
    }
    pub fn scroll_from(&mut self, y: f32, ratio: f32) {
        let w = self.wm();
        w.scroll_to(1, y + w.scroll.y - w.inner.height() * ratio);
    }
    pub fn hovered(&self, flags: i32) -> bool {
        self.hover_window != 0
            && (flags & 4 != 0
                || self.hover_window == self.current()
                || (flags & 1 != 0 && self.is_family(self.current(), self.hover_window)))
    }
    pub fn focused(&self, flags: i32) -> bool {
        self.focus_window != 0
            && (flags & 4 != 0
                || self.current() == self.focus_window
                || (flags & 1 != 0 && self.is_family(self.current(), self.focus_window)))
    }
    pub(super) fn is_family(&self, id: Layer, mut other: Layer) -> bool {
        for _ in 0..64 {
            if id == other {
                return true;
            }
            if other == 0 {
                return false;
            }
            other = self.windows.get(&other).map_or(0, |w| w.parent);
        }
        false
    }
    pub(super) fn start_root(&mut self, screen: Rect) {
        let root = self
            .windows
            .entry(0)
            .or_insert_with(|| Box::new(Window::new(0, "##root")));
        root.size = screen.size();
        root.pos = screen.min;
        root.inner = screen;
        root.cursor = screen.min;
        root.origin = screen.min;
        root.extent = screen.min;
        root.updated = self.frame;
        root.info.draw_list = BACK;
        root.sync();
        self.stack.push(0);
    }
    pub(super) fn hit(&self, at: Pos2) -> u32 {
        self.windows_order
            .iter()
            .rev()
            .copied()
            .find(|&id| {
                let w = &self.windows[&id];
                w.info.was_active
                    && w.info.flags & NO_MOUSE == 0
                    && w.bounds().contains(at)
                    && (w.parent == 0
                        || self
                            .windows
                            .get(&w.parent)
                            .is_some_and(|p| p.inner.contains(at)))
            })
            .unwrap_or(0)
    }
    pub fn focus(&mut self, id: u32) {
        // A background panel may rebuild or ask for default focus while
        // the player is still steering an open modal or one of its menus.
        if id != 0
            && self
                .popups
                .last()
                .is_some_and(|p| !self.is_family(p.id, id))
        {
            return;
        }
        if self.focus_window != id {
            self.state.nav_id = 0;
            self.focus_window = id;
        }
        if id != 0 && self.windows.contains_key(&id) {
            let root = self.windows[&id].root;
            let mut front = vec![];
            self.windows_order.retain(|&i| {
                if self.windows[&i].root == root {
                    front.push(i);
                    false
                } else {
                    true
                }
            });
            self.windows_order.extend(front);
        }
    }
    pub(super) fn sort_windows(&mut self) {
        let windows = &self.windows;
        self.windows_order.sort_by_key(|id| match windows[id].kind {
            WindowKind::Popup | WindowKind::Modal => 1,
            WindowKind::Tooltip => 2,
            _ => 0,
        })
    }
    pub(super) fn update_scroll(&mut self) {
        let mut id = self.hover_window;
        for _ in 0..32 {
            let Some(w) = self.windows.get_mut(&id) else {
                break;
            };
            if id == 0 || self.input.wheel == 0. {
                break;
            }
            let axis = usize::from(!self.state.io.key_shift && w.scroll_max.y > 0.);
            if w.info.flags & NO_SCROLL_MOUSE == 0 && w.scroll_max[axis] > 0. {
                let distance = (w.inner.size()[axis] * 0.67).clamp(6., 68.) * self.input.wheel;
                w.scroll[axis] = (w.scroll[axis] - distance).clamp(0., w.scroll_max[axis]);
                break;
            }
            id = w.parent;
        }
    }
    pub fn begin(&mut self, name: &str, open: Option<&mut bool>, flags: i32) -> bool {
        self.begin_panel(hash(0, name), name, WindowKind::Regular, open, flags, true)
    }
    pub fn begin_named_child(&mut self, label: &str, size: Vec2, border: bool, flags: i32) -> bool {
        self.open_child(self.id(label), Some(label), size, border, flags)
    }

    pub fn begin_child(&mut self, id: u32, size: Vec2, border: bool, flags: i32) -> bool {
        self.open_child(id, None, size, border, flags)
    }

    fn open_child(
        &mut self,
        id: u32,
        label: Option<&str>,
        size: Vec2,
        border: bool,
        flags: i32,
    ) -> bool {
        let size = self.resolve_size(size, self.available());
        let allocation = Rect::from_min_size(self.cursor(), size.max(Vec2::splat(4.)));
        self.next.position = Some((allocation.min, 1, Vec2::ZERO));
        self.next.size = Some((allocation.size(), 1));
        // Keep the parent path and script label for navigation and inspection.
        // The ID still includes the parent and ID stack. begin_panel only
        // stores the string on creation and children never have a title.
        let path = (!self.windows.contains_key(&id)).then(|| match label {
            Some(key) => format!("{}/{key}_{id:08X}", self.w().name),
            None => format!("{}/{id:08X}", self.w().name),
        });
        let result = self.begin_panel(
            id,
            path.as_deref().unwrap_or_default(),
            WindowKind::Child,
            None,
            flags | NO_TITLE | NO_RESIZE | NO_MOVE | NO_FOCUS,
            border,
        );
        self.wm().child_allocation = Some(allocation);
        result
    }
    pub(super) fn begin_panel(
        &mut self,
        id: Layer,
        name: &str,
        kind: WindowKind,
        mut open: Option<&mut bool>,
        flags: i32,
        border: bool,
    ) -> bool {
        let screen = self.state.io.screen();
        let next = std::mem::take(&mut self.next);
        let parent = if kind == WindowKind::Child {
            self.current()
        } else {
            0
        };
        let root = if parent == 0 { id } else { self.w().root };
        let parent_clip = if parent == 0 { screen } else { self.w().inner };
        let parent_scale = if parent == 0 { 1. } else { self.w().scale };
        let font = self.font();
        let title = if flags & NO_TITLE == 0 {
            self.frame_height()
        } else {
            0.
        };
        let pad = if kind == WindowKind::Child && !border && flags & (1 << 16) == 0 {
            Vec2::ZERO
        } else {
            self.style.pair(2)
        };
        let margin = self.style.var(18);
        let mouse = self.input.mouse[0];
        let at = self.input.at;
        let down = mouse.press.down;
        if !self.windows.contains_key(&id) {
            self.windows_order.push(id);
        }
        let w = self
            .windows
            .entry(id)
            .or_insert_with(|| Box::new(Window::new(id, name)));
        let first_pass = w.updated != self.frame;
        w.appearing = first_pass && w.updated != self.frame - 1;
        w.updated = self.frame;
        w.info.flags = flags;
        w.kind = kind;
        w.parent = parent;
        w.root = root;
        w.border = border;
        w.depth = self.stack.len();
        w.id_depth = self.ids.len();
        let focus = next.focus || (w.appearing && flags & NO_FOCUS == 0);
        if first_pass {
            w.title = title;
            w.padding = pad;
            w.indent = 0.;
            w.columns.clear();
            w.horizontal = kind == WindowKind::Menu;
            if w.first || parent != 0 {
                w.scale = parent_scale;
            }
            let min = if kind == WindowKind::Regular {
                self.style.pair(5)
            } else {
                Vec2::splat(1.)
            };
            w.constraints = next.constraints.unwrap_or((min, Vec2::splat(f32::MAX)));
            w.explicit = next.content.unwrap_or(Vec2::ZERO);
            let mut automatic = [flags & AUTO_RESIZE != 0; 2];
            if let Some((s, _)) = next.size.filter(|(_, c)| w.accepts(*c)) {
                for i in 0..2 {
                    if s[i] > 0. {
                        w.size[i] = s[i];
                        automatic[i] = false
                    } else {
                        automatic[i] = true;
                    }
                }
            }
            for i in 0..2 {
                if automatic[i] && !w.first {
                    w.size[i] =
                        (w.content[i] + 2. * pad[i] + if i == 1 { title } else { 0. }).ceil();
                }
                if next.smooth_fit {
                    let target = if i == 1 {
                        w.size[i].min(screen.height() - 29.)
                    } else {
                        w.size[i]
                    };
                    let diff = target - w.fitted[i];
                    w.fitted[i] += if diff.abs() < 10. { diff } else { diff * 0.1 };
                    w.size[i] = w.fitted[i];
                }
                if w.constraints.0[i] < 0. || w.constraints.1[i] < 0. {
                    w.constraints.0[i] = 1.;
                    w.constraints.1[i] = f32::MAX;
                }
                w.size[i] = w.size[i].clamp(
                    w.constraints.0[i].max(1.),
                    w.constraints.1[i].max(w.constraints.0[i]).max(1.),
                );
            }
            if let Some((p, _, pivot)) = next.position.filter(|(_, c, _)| w.accepts(*c)) {
                w.pos = (p - w.size * pivot).floor();
            }
            if matches!(
                kind,
                WindowKind::Popup | WindowKind::Modal | WindowKind::Tooltip
            ) {
                w.size = w.size.min(screen.size());
                w.pos = w.pos.min(screen.max - w.size).max(screen.min);
            }
            if let Some((state, _)) = next.collapsed.filter(|(_, cond)| w.accepts(*cond)) {
                w.collapsed = state;
            }
            w.first = false;
            let mut bounds = w.bounds();
            if mouse.press.pressed && self.hover_window == id {
                if flags & NO_RESIZE == 0
                    && !w.collapsed
                    && at.x >= bounds.right() - 14.
                    && at.y >= bounds.bottom() - 14.
                {
                    self.gesture = Some(Gesture {
                        window: id,
                        kind: Motion::Resize,
                        last: at,
                    });
                } else if title > 0. && at.y < bounds.top() + title {
                    if open.is_some() && at.x > bounds.right() - title {
                        if let Some(v) = open.as_mut() {
                            **v = false
                        }
                    } else if flags & NO_COLLAPSE == 0
                        && (mouse.double || at.x < bounds.left() + title)
                    {
                        w.collapsed = !w.collapsed;
                    } else if flags & NO_MOVE == 0 {
                        self.gesture = Some(Gesture {
                            window: id,
                            kind: Motion::Move,
                            last: at,
                        });
                    }
                }
            }
            if let Some(gesture) = self.gesture.as_mut().filter(|g| g.window == id && down) {
                let delta = at - gesture.last;
                gesture.last = at;
                match gesture.kind {
                    Motion::Resize => {
                        w.size = (w.size + delta).max(w.constraints.0).min(w.constraints.1)
                    }
                    Motion::Move => {
                        w.pos = (w.pos + delta)
                            .max(pos2(18. - w.size.x, 0.))
                            .min(screen.max - Vec2::splat(18.))
                    }
                    Motion::Thumb(axis) => {
                        let viewport = w.inner.size()[axis].max(1.);
                        let thumb =
                            (viewport * viewport / (viewport + w.scroll_max[axis])).max(12.);
                        w.scroll[axis] = (w.scroll[axis]
                            + delta[axis] * w.scroll_max[axis] / (viewport - thumb).max(1.))
                        .clamp(0., w.scroll_max[axis]);
                    }
                }
            }
            bounds = w.bounds();
            let content = w.content.max(w.explicit);
            let avail = w.size - vec2(0., title) - pad * 2.;
            let vertical = flags & ALWAYS_VERTICAL != 0
                || flags & NO_SCROLLBAR == 0 && content.y > avail.y + 0.9;
            let horizontal = flags & ALWAYS_HORIZONTAL != 0
                || flags & (NO_SCROLLBAR | HORIZONTAL) == HORIZONTAL
                    && content.x > avail.x - if vertical { margin } else { 0. } + 0.9;
            w.scrollbars = [horizontal, vertical];
            w.inner = Rect::from_min_max(
                bounds.min + vec2(0., title),
                bounds.max
                    - vec2(
                        if vertical { margin } else { 0. },
                        if horizontal { margin } else { 0. },
                    ),
            )
            .intersect(parent_clip);
            for axis in 0..2 {
                w.scroll[axis] = w.scroll_request[axis]
                    .take()
                    .unwrap_or(w.scroll[axis])
                    .clamp(0., w.scroll_max[axis]);
            }
            w.origin = w.pos + pad + vec2(0., title) - w.scroll;
            w.cursor = w.origin;
            w.extent = w.origin;
            w.last_rect = Rect::NOTHING;
            w.line_y = w.cursor.y;
            let bg = match kind {
                WindowKind::Child => 3,
                WindowKind::Popup | WindowKind::Tooltip | WindowKind::Modal => 4,
                WindowKind::Menu => 13,
                _ => 2,
            };
            let mut c = self.style.col(bg, 1.);
            if let Some(a) = next.alpha {
                c[3] = a * self.style.alpha;
            }
            w.alpha = c[3];
            self.canvas.clip(id, parent_clip, false);
            let painter = self.canvas.painter(id);
            if kind == WindowKind::Modal {
                painter.rect_filled(screen, 0., self.style.paint(52));
            }
            if flags & NO_BACKGROUND == 0 {
                let rounding = self.style.var(if parent != 0 { 7 } else { 3 });
                painter.rect_filled(bounds, rounding, rgba_float(c));
                let thickness = self.style.var(if parent != 0 { 8 } else { 4 });
                if border && thickness > 0. {
                    painter.rect_stroke(
                        bounds,
                        rounding,
                        Stroke::new(thickness, self.style.paint(5)),
                        StrokeKind::Inside,
                    );
                }
            }
            if title > 0. {
                let title_rect = Rect::from_min_size(bounds.min, vec2(bounds.width(), title));
                painter.rect_filled(
                    title_rect,
                    0.,
                    self.style.paint(if self.focus_window == id || focus {
                        11
                    } else {
                        10
                    }),
                );
                let offset = if flags & NO_COLLAPSE == 0 {
                    painter.text(
                        bounds.min + Vec2::splat(title * 0.5),
                        Align2::CENTER_CENTER,
                        if w.collapsed { "▶" } else { "▼" },
                        font.clone(),
                        self.style.paint(0),
                    );
                    title
                } else {
                    self.style.padding().x
                };
                painter.text(
                    title_rect.left_center() + vec2(offset, 0.),
                    Align2::LEFT_CENTER,
                    shown(name),
                    font.clone(),
                    self.style.paint(0),
                );
                if open.is_some() {
                    painter.text(
                        title_rect.right_center() - vec2(title * 0.5, 0.),
                        Align2::CENTER_CENTER,
                        "×",
                        font,
                        self.style.paint(0),
                    );
                }
            }
            w.sync();
        } else {
            self.canvas.clip(id, parent_clip, false);
        }
        self.canvas.clip(id, w.inner, true);
        self.stack.push(id);
        self.ids.push(id);
        let visible = w.inner.is_positive() && !w.collapsed && open.is_none_or(|v| *v);
        if focus {
            self.focus(id)
        }
        visible
    }
    pub fn end(&mut self) {
        if self.stack.len() <= 1 {
            return;
        }
        let id = self.stack.pop().unwrap();
        self.canvas.pop_clip(id);
        let painter = self.canvas.painter(id);
        let w = self.windows.get_mut(&id).unwrap();
        self.ids.truncate(w.id_depth);
        if !w.collapsed {
            w.content = (w.extent - w.origin).max(w.explicit);
            w.scroll_max = (w.content + w.padding * 2. - w.inner.size()).max(Vec2::ZERO);
            for axis in 0..2 {
                if !w.scrollbars[axis] || !w.inner.is_positive() {
                    continue;
                }
                let dim = w.inner.size()[axis];
                let margin = self.style.var(18);
                let start = if axis == 0 {
                    w.inner.left_bottom()
                } else {
                    w.inner.right_top()
                };
                let size = if axis == 0 {
                    vec2(dim, margin)
                } else {
                    vec2(margin, dim)
                };
                let rail = Rect::from_min_size(start, size);
                let hot = rail.contains(self.input.at) && self.hover_window == id;
                let amount = (dim * dim / (dim + w.scroll_max[axis])).max(12.).min(dim);
                let fraction = w.scroll[axis] / w.scroll_max[axis].max(1.);
                let mut thumb = rail;
                thumb.min[axis] += fraction * (dim - amount);
                thumb.max[axis] = thumb.min[axis] + amount;
                if hot && self.input.mouse[0].press.pressed {
                    self.gesture = Some(Gesture {
                        window: id,
                        kind: Motion::Thumb(axis),
                        last: self.input.at,
                    });
                    if !thumb.contains(self.input.at) {
                        let f = (self.input.at[axis] - start[axis] - amount * 0.5)
                            / (dim - amount).max(1.);
                        w.scroll[axis] = f.clamp(0., 1.) * w.scroll_max[axis];
                    }
                }
                painter.rect_filled(rail, 0., self.style.paint(14));
                painter.rect_filled(
                    thumb.shrink(2.),
                    self.style.var(19),
                    self.style.paint(if hot { 16 } else { 15 }),
                );
            }
            if w.info.flags & NO_RESIZE == 0 {
                let c = w.bounds().max;
                painter.add(egui::Shape::convex_polygon(
                    vec![c - vec2(0., 12.), c, c - vec2(12., 0.)],
                    self.style.paint(30),
                    Stroke::NONE,
                ));
            }
        }
        w.sync();
        let child = w.child_allocation.take();
        self.canvas.pop_clip(id);
        if let Some(rect) = child {
            self.advance(rect);
        }
    }
}
