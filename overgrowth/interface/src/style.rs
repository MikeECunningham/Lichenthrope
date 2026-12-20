// SPDX-License-Identifier: Apache-2.0
//! Style indices are part of the game's script API. Keep them independent
//! of egui's theme so mod scripts don't change when the renderer is updated.
use egui::{Color32, Vec2, vec2};
use std::ffi::CStr;
pub const NAMES: [&CStr; 55] = [
    c"Text",
    c"TextDisabled",
    c"WindowBg",
    c"ChildBg",
    c"PopupBg",
    c"Border",
    c"BorderShadow",
    c"FrameBg",
    c"FrameBgHovered",
    c"FrameBgActive",
    c"TitleBg",
    c"TitleBgActive",
    c"TitleBgCollapsed",
    c"MenuBarBg",
    c"ScrollbarBg",
    c"ScrollbarGrab",
    c"ScrollbarGrabHovered",
    c"ScrollbarGrabActive",
    c"CheckMark",
    c"SliderGrab",
    c"SliderGrabActive",
    c"Button",
    c"ButtonHovered",
    c"ButtonActive",
    c"Header",
    c"HeaderHovered",
    c"HeaderActive",
    c"Separator",
    c"SeparatorHovered",
    c"SeparatorActive",
    c"ResizeGrip",
    c"ResizeGripHovered",
    c"ResizeGripActive",
    c"Tab",
    c"TabHovered",
    c"TabActive",
    c"TabUnfocused",
    c"TabUnfocusedActive",
    c"PlotLines",
    c"PlotLinesHovered",
    c"PlotHistogram",
    c"PlotHistogramHovered",
    c"TableHeaderBg",
    c"TableBorderStrong",
    c"TableBorderLight",
    c"TableRowBg",
    c"TableRowBgAlt",
    c"TextSelectedBg",
    c"DragDropTarget",
    c"NavHighlight",
    c"NavWindowingHighlight",
    c"NavWindowingDimBg",
    c"ModalWindowDimBg",
    c"Overline",
    c"Focus",
];
pub fn rgba(v: [f32; 4]) -> u32 {
    u32::from_le_bytes(v.map(|c| (c * 255.).round() as u8))
}
pub fn unpack(v: u32) -> [f32; 4] {
    v.to_le_bytes().map(|c| c as f32 / 255.)
}
pub fn color(v: u32) -> Color32 {
    let [r, g, b, a] = v.to_le_bytes();
    Color32::from_rgba_unmultiplied(r, g, b, a)
}
pub fn rgba_float(v: [f32; 4]) -> Color32 {
    color(rgba(v))
}
pub struct Style {
    pub alpha: f32,
    pub colors: [[f32; 4]; NAMES.len()],
    vars: [[f32; 2]; 25],
    colors_stack: Vec<(usize, [f32; 4])>,
    vars_stack: Vec<(usize, [f32; 2])>,
}
impl Default for Style {
    fn default() -> Self {
        // The neutral editor theme is deliberately separate from the menus.
        // The lobby, pause menu and shop provide their own colors.
        let colors: [u32; 55] = [
            0xf1f4f7ff, 0x88929cff, 0x111820f4, 0x00000000, 0x101820fb, 0x6476899e, 0x00000000,
            0x29425cb0, 0x3879a9c0, 0x4487bcf0, 0x10141aff, 0x1c3e5aff, 0x10141abc, 0x1e2226ff,
            0x080e1790, 0x536071ff, 0x748095ff, 0x8caccbff, 0x5ec3f4ff, 0x488ac6ff, 0x57b4e4ff,
            0x367eb67a, 0x338cd6fb, 0x236ca7ff, 0x3778bb70, 0x4893cfd0, 0x3a91d6ff, 0x71829d8a,
            0x3781cfff, 0x228ceaff, 0x3889d65f, 0x4a9ce3bc, 0x52bcf5ff, 0x163452ff, 0x3376abff,
            0x276094ff, 0x15283bff, 0x203a51ff, 0xc3d0dfff, 0xff8a5aff, 0xedb435ff, 0xff8036ff,
            0x303741ff, 0x576171ff, 0x404955ff, 0, 0xffffff0f, 0x418bd477, 0xffd822ff, 0x61c6faff,
            0xffffffbe, 0x10182058, 0x06080ea1, 0x6990b3ff, 0x64c7f2ff,
        ];
        let mut vars = [[0.; 2]; 25];
        for (k, v) in [
            (0, 1.),
            (1, 0.55),
            (4, 1.),
            (8, 1.),
            (10, 1.),
            (16, 19.),
            (18, 14.),
            (19, 7.),
            (20, 10.),
        ] {
            vars[k][0] = v
        }
        for (k, v) in [
            (2, [8., 8.]),
            (5, [32., 32.]),
            (6, [0., 0.5]),
            (11, [4., 3.]),
            (14, [8., 4.]),
            (15, [4., 4.]),
            (17, [4., 2.]),
            (23, [0.5, 0.5]),
        ] {
            vars[k] = v
        }
        Self {
            alpha: 1.,
            colors: colors.map(|c| unpack(c.swap_bytes())),
            vars,
            colors_stack: Vec::new(),
            vars_stack: Vec::new(),
        }
    }
}
impl Style {
    pub fn var(&self, i: usize) -> f32 {
        self.vars.get(i).map_or(0., |v| v[0])
    }
    pub fn pair(&self, i: usize) -> Vec2 {
        self.vars.get(i).map_or(Vec2::ZERO, |v| vec2(v[0], v[1]))
    }
    pub fn col(&self, i: usize, opacity: f32) -> [f32; 4] {
        let mut c = self.colors.get(i).copied().unwrap_or([1.; 4]);
        c[3] *= self.alpha * opacity;
        c
    }
    pub fn paint(&self, i: usize) -> Color32 {
        rgba_float(self.col(i, 1.))
    }
    pub fn push_color(&mut self, i: usize, c: [f32; 4]) {
        if let Some(slot) = self.colors.get_mut(i) {
            self.colors_stack.push((i, std::mem::replace(slot, c)));
        }
    }
    pub fn pop_color(&mut self, count: i32) {
        for _ in 0..count {
            let Some((i, c)) = self.colors_stack.pop() else {
                break;
            };
            self.colors[i] = c;
        }
    }
    pub fn push(&mut self, i: usize, v: [f32; 2]) {
        if let Some(slot) = self.vars.get_mut(i) {
            self.vars_stack.push((i, std::mem::replace(slot, v)));
            self.alpha = self.vars[0][0];
        }
    }
    pub fn pop(&mut self, count: i32) {
        for _ in 0..count {
            let Some((i, v)) = self.vars_stack.pop() else {
                break;
            };
            self.vars[i] = v;
        }
        self.alpha = self.vars[0][0];
    }
    pub fn spacing(&self) -> Vec2 {
        self.pair(14)
    }
    pub fn padding(&self) -> Vec2 {
        self.pair(11)
    }
}
