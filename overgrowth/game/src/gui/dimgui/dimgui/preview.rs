// Copyright 2022 Wolfire Games LLC. SPDX-License-Identifier: Apache-2.0
//! The editor preview samples a render target but draws into a window.
//! These two coordinate systems can have different sizes.
#![forbid(unsafe_code)]
use crate::gui::controls;
use lichenthrope_interface::{Pos2, Rect, Vec2, pos2};

pub(super) struct Preview {
    pub start: [f32; 2],
    pub end: [f32; 2],
    size: Vec2,
    texture: Rect,
}

fn scale(p: Pos2, [w, h]: [i32; 2]) -> Pos2 {
    pos2(p.x / w as f32, 1.0 - p.y / h as f32)
}
impl Preview {
    pub(super) fn current(render: [i32; 2], window: [i32; 2], screenshot: bool) -> Option<Self> {
        controls::with(|ui| {
            let min = ui.pos() + ui.window_min();
            let max = ui.pos() + ui.window_max();
            Self::new(Rect::from_min_max(min, max), render, window, screenshot)
        })
    }
    fn new(area: Rect, render: [i32; 2], window: [i32; 2], screenshot: bool) -> Option<Self> {
        let size = area.size();
        if !(size.x > 0. && size.y > 0.) || render.into_iter().chain(window).any(|n| n <= 0) {
            return None;
        }
        let a = scale(area.min, window);
        let b = scale(area.max, window);
        // UVs run from top to bottom. The draw viewport needs a lower-left
        // origin instead. Only the screenshot overrides the viewport.
        Some(Self {
            start: if screenshot { [0.; 2] } else { [a.x, b.y] },
            end: if screenshot { [1.; 2] } else { [b.x, a.y] },
            size,
            texture: Rect::from_min_max(scale(area.min, render), scale(area.max, render)),
        })
    }
    pub(super) fn draw(&self, id: u64) {
        controls::with(|ui| {
            ui.image(id, self.size, self.texture, [1.; 4], [0.; 4], None);
        });
    }
}

#[test]
fn camera_preview_uses_render_scale_and_the_window_viewport() {
    let area = Rect::from_min_size(pos2(64., 16.), Vec2::new(128., 64.));
    let normal = Preview::new(area, [512, 256], [256, 128], false).unwrap();
    assert_eq!(normal.texture.min, pos2(0.125, 0.9375));
    assert_eq!(normal.texture.max, pos2(0.375, 0.6875));
    assert_eq!(normal.start, [0.25, 0.375]);
    assert_eq!(normal.end, [0.75, 0.875]);
    let shot = Preview::new(area, [512, 256], [256, 128], true).unwrap();
    assert_eq!(shot.texture, normal.texture);
    assert_eq!((shot.start, shot.end), ([0.; 2], [1.; 2]));
    assert!(Preview::new(area, [512, 256], [0, 0], false).is_none());
}
