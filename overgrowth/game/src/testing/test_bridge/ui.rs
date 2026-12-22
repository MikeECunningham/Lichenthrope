// SPDX-License-Identifier: Apache-2.0
//! Snapshot a completed UI pass for the local test bridge. The borrowed
//! views do not escape the owner or outlive the following input frame.
use crate::{gui::controls, json::jsoncpp::Value};
fn number(id: u32) -> Value {
    Value::unsigned(id.into())
}
fn rectangle(coords: [f32; 4]) -> Value {
    let mut out = Value::array();
    for n in coords {
        out.push(Value::real(n.into()))
    }
    out
}

pub(super) fn status(out: &mut Value) {
    controls::inspect(|ui| {
        let state = &ui.state;
        let nav = ui.focused_panel();
        *out.member(b"ui_nav_id") = number(state.nav_id);
        *out.member(b"imgui_draws_cursor") = Value::boolean(state.io.mouse_draw_cursor);
        *out.member(b"imgui_wants_mouse") = Value::boolean(state.io.want_capture_mouse);
        *out.member(b"ui_nav_window_id") = number(nav.map_or(0, |(w, _)| w.id));
        *out.member(b"ui_nav_window") = Value::string(nav.map_or(b"", |(_, name)| name));
    });
}
pub(super) fn snapshot(out: &mut Value) {
    if controls::inspect(|ui| {
        let s = &ui.state;
        let nav = ui.focused_panel();
        *out.member(b"active_id") = number(s.active_id);
        *out.member(b"hovered_id") = number(s.hovered_id);
        *out.member(b"nav_id") = number(s.nav_id);
        *out.member(b"nav_window") = Value::string(nav.map_or(b"", |(_, name)| name));
        *out.member(b"windowing_target") = Value::string(ui.windowing_target().unwrap_or_default());
        *out.member(b"want_text_input") = Value::boolean(s.io.want_text_input);
        if let Some((w, _)) = nav {
            let [x, y, r, b] = w.nav_rect_rel;
            let [left, top] = w.pos;
            *out.member(b"nav_rect") = rectangle([left + x, top + y, left + r, top + b]);
        }
        let mut windows = Value::array();
        for (w, name) in ui.panels() {
            let mut row = Value::object();
            let [x, y] = w.pos;
            let [width, height] = w.size;
            *row.member(b"id") = number(w.id);
            *row.member(b"name") = Value::string(name);
            *row.member(b"rect") = rectangle([x, y, x + width, y + height]);
            *row.member(b"clip_rect") = rectangle(w.clip_rect);
            *row.member(b"scroll_x") = Value::real(w.scroll[0].into());
            *row.member(b"scroll_y") = Value::real(w.scroll[1].into());
            *row.member(b"max_scroll_x") = Value::real(w.scroll_max[0].into());
            *row.member(b"max_scroll_y") = Value::real(w.scroll_max[1].into());
            windows.push(row);
        }
        *out.member(b"windows") = windows;
        // Only allocate label copies for tests that request widget locations.
        let mut checks = Value::array();
        for (name, rect) in ui.checkboxes.get_or_insert_default() {
            let mut row = Value::object();
            *row.member(b"label") = Value::string(name.as_bytes());
            *row.member(b"rect") = rectangle([rect.min.x, rect.min.y, rect.max.x, rect.max.y]);
            checks.push(row);
        }
        *out.member(b"checkboxes") = checks;
    })
    .is_none()
    {
        *out.member(b"ok") = Value::boolean(false);
        *out.member(b"error") = Value::string(b"UI is not open");
    }
}
