// SPDX-License-Identifier: Apache-2.0
//! Game and script widget operations. Strings and immediate input values
//! are borrowed only while the caller's VM frame is live. A script handle
//! identifies a layer, texture or font, never an egui object address.
use super::*;

pub(crate) unsafe fn ui_add_bezier_cubic(
    list: Ptr,
    from: Ptr,
    cp1: Ptr,
    cp2: Ptr,
    end: Ptr,
    color: u32,
    thickness: f32,
    segments: i32,
) {
    unsafe {
        with(|u| {
            u.canvas.bezier(
                layer(list),
                [point(from), point(cp1), point(cp2), point(end)],
                color,
                thickness,
                segments,
            )
        })
    }
}
pub(crate) unsafe fn ui_add_circle(
    list: Ptr,
    center: Ptr,
    radius: f32,
    color: u32,
    segments: i32,
    thickness: f32,
) {
    unsafe {
        with(|u| {
            u.canvas.circle(
                layer(list),
                point(center),
                radius,
                color,
                Some(thickness),
                segments,
            )
        })
    }
}
pub(crate) unsafe fn ui_add_circle_filled(
    list: Ptr,
    center: Ptr,
    radius: f32,
    color: u32,
    segments: i32,
) {
    unsafe {
        with(|u| {
            u.canvas
                .circle(layer(list), point(center), radius, color, None, segments)
        })
    }
}
pub(crate) unsafe fn ui_add_convex_poly_filled(list: Ptr, vertices: Ptr, count: i32, color: u32) {
    unsafe { with(|u| u.canvas.fill(layer(list), points(vertices, count), color)) }
}
pub(crate) unsafe fn ui_add_image(
    list: Ptr,
    image: Ptr,
    start: Ptr,
    end: Ptr,
    uv_min: Ptr,
    uv_max: Ptr,
    tint: u32,
) {
    unsafe {
        with(|u| {
            u.canvas.image(
                layer(list),
                image.addr() as u64,
                rect(start, end),
                rect(uv_min, uv_max),
                tint,
                0.,
            )
        })
    }
}
pub(crate) unsafe fn ui_add_image_quad(
    list: Ptr,
    image: Ptr,
    tl: Ptr,
    tr: Ptr,
    br: Ptr,
    bl: Ptr,
    uv1: Ptr,
    uv2: Ptr,
    uv3: Ptr,
    uv4: Ptr,
    tint: u32,
) {
    unsafe {
        with(|u| {
            u.canvas.quad(
                layer(list),
                image.addr() as u64,
                [point(tl), point(tr), point(br), point(bl)],
                [point(uv1), point(uv2), point(uv3), point(uv4)],
                tint,
            )
        })
    }
}
pub(crate) unsafe fn ui_add_image_rounded(
    list: Ptr,
    image: Ptr,
    start: Ptr,
    end: Ptr,
    uv_min: Ptr,
    uv_max: Ptr,
    tint: u32,
    radius: f32,
    _corners: i32,
) {
    unsafe {
        with(|u| {
            u.canvas.image(
                layer(list),
                image.addr() as u64,
                rect(start, end),
                rect(uv_min, uv_max),
                tint,
                radius,
            )
        })
    }
}
pub(crate) unsafe fn ui_add_line(list: Ptr, start: Ptr, end: Ptr, color: u32, width: f32) {
    unsafe {
        with(|u| {
            u.canvas.line(
                layer(list),
                vec![point(start), point(end)],
                false,
                color,
                width,
            )
        })
    }
}
pub(crate) unsafe fn ui_add_quad(
    list: Ptr,
    tl: Ptr,
    tr: Ptr,
    br: Ptr,
    bl: Ptr,
    color: u32,
    width: f32,
) {
    unsafe {
        with(|u| {
            u.canvas.line(
                layer(list),
                vec![point(tl), point(tr), point(br), point(bl)],
                true,
                color,
                width,
            )
        })
    }
}
pub(crate) unsafe fn ui_add_quad_filled(list: Ptr, tl: Ptr, tr: Ptr, br: Ptr, bl: Ptr, color: u32) {
    unsafe {
        with(|u| {
            u.canvas.fill(
                layer(list),
                vec![point(tl), point(tr), point(br), point(bl)],
                color,
            )
        })
    }
}
pub(crate) unsafe fn ui_add_rect(
    list: Ptr,
    start: Ptr,
    end: Ptr,
    color: u32,
    radius: f32,
    corners: i32,
    thickness: f32,
) {
    unsafe {
        with(|u| {
            u.canvas.rect(
                layer(list),
                rect(start, end),
                color,
                radius,
                corners,
                Some(thickness),
            )
        })
    }
}
pub(crate) unsafe fn ui_add_rect_filled(
    list: Ptr,
    start: Ptr,
    end: Ptr,
    color: u32,
    radius: f32,
    corners: i32,
) {
    unsafe {
        with(|u| {
            u.canvas
                .rect(layer(list), rect(start, end), color, radius, corners, None)
        })
    }
}
pub(crate) unsafe fn ui_add_rect_filled_multi_color(
    list: Ptr,
    start: Ptr,
    end: Ptr,
    tl: u32,
    tr: u32,
    br: u32,
    bl: u32,
) {
    unsafe {
        with(|u| {
            u.canvas
                .gradient(layer(list), rect(start, end), [tl, tr, br, bl])
        })
    }
}
pub(crate) unsafe fn ui_add_text(
    list: Ptr,
    font: Ptr,
    size: f32,
    at: Ptr,
    color: u32,
    begin: Ptr,
    end: Ptr,
    wrap: f32,
    clip: Ptr,
) {
    unsafe { paint_text(list, font, size, at, color, begin, end, wrap, clip) }
}
pub(crate) unsafe fn ui_add_text_default(list: Ptr, at: Ptr, color: u32, begin: Ptr, end: Ptr) {
    unsafe { paint_text(list, NULL, 0., at, color, begin, end, 0., NULL) }
}
pub(crate) unsafe fn ui_add_triangle(list: Ptr, p1: Ptr, p2: Ptr, p3: Ptr, color: u32, width: f32) {
    unsafe {
        with(|u| {
            u.canvas.line(
                layer(list),
                vec![point(p1), point(p2), point(p3)],
                true,
                color,
                width,
            )
        })
    }
}
pub(crate) unsafe fn ui_add_triangle_filled(list: Ptr, p1: Ptr, p2: Ptr, p3: Ptr, color: u32) {
    unsafe {
        with(|u| {
            u.canvas
                .fill(layer(list), vec![point(p1), point(p2), point(p3)], color)
        })
    }
}
pub(crate) unsafe fn ui_path_arc_to(
    list: Ptr,
    center: Ptr,
    radius: f32,
    from: f32,
    to: f32,
    segments: i32,
) {
    unsafe {
        with(|u| {
            u.canvas
                .arc(layer(list), point(center), radius, from, to, segments)
        })
    }
}
pub(crate) unsafe fn ui_path_arc_to_fast(list: Ptr, center: Ptr, radius: f32, from: i32, to: i32) {
    unsafe {
        with(|u| {
            u.canvas.arc(
                layer(list),
                point(center),
                radius,
                from as f32 * std::f32::consts::FRAC_PI_6,
                to as f32 * std::f32::consts::FRAC_PI_6,
                (to - from).max(1),
            )
        })
    }
}
pub(crate) unsafe fn ui_path_bezier_cubic_curve_to(
    list: Ptr,
    cp1: Ptr,
    cp2: Ptr,
    end: Ptr,
    segments: i32,
) {
    unsafe {
        with(|u| {
            u.canvas
                .path_curve(layer(list), [point(cp1), point(cp2), point(end)], segments)
        })
    }
}
pub(crate) unsafe fn ui_path_rect(list: Ptr, start: Ptr, end: Ptr, radius: f32, flags: i32) {
    unsafe {
        with(|u| {
            u.canvas
                .path_rect(layer(list), rect(start, end), radius, flags)
        })
    }
}
pub(crate) fn ui_pop_clip_rect(list: Ptr) {
    with(|u| u.canvas.pop_clip(layer(list)))
}
pub(crate) fn ui_push_clip_rect(list: Ptr, start: Pair, end: Pair, intersect: bool) {
    with(|u| {
        u.canvas.clip(
            layer(list),
            Rect::from_min_max(start.pos(), end.pos()),
            intersect,
        )
    })
}
pub(crate) unsafe fn ui_calc_text_size_a(
    font: Ptr,
    size: f32,
    max: f32,
    wrap: f32,
    begin: Ptr,
    end: Ptr,
    rest: Ptr,
) -> Pair {
    unsafe { font_size(font, size, max, wrap, begin, end, rest) }
}
pub(crate) fn ui_add_font_default(_atlas: Ptr, _config: Ptr) -> Ptr {
    handle(1)
}
pub(crate) unsafe fn ui_add_font_from_file_ttf(
    _atlas: Ptr,
    file: Ptr,
    size: f32,
    _config: Ptr,
    _glyphs: Ptr,
) -> Ptr {
    unsafe { face(file, size) }
}
pub(crate) extern "C" fn ui_align_text_to_frame_padding() {
    with(|u| u.align_text())
}
pub(crate) unsafe fn ui_begin(name: Ptr, open: Ptr, flags: i32) -> bool {
    unsafe { with(|u| u.begin(&text(name), open.cast::<bool>().as_mut(), flags)) }
}
pub(crate) unsafe fn ui_begin_child(label: Ptr, size: Ptr, border: bool, flags: i32) -> bool {
    unsafe { with(|u| u.begin_named_child(&text(label), v(size), border, flags)) }
}
pub(crate) unsafe fn ui_begin_child_id(id: u32, size: Ptr, border: bool, flags: i32) -> bool {
    unsafe { with(|u| u.begin_child(id, v(size), border, flags)) }
}
pub(crate) unsafe extern "C" fn ui_begin_child_frame(id: u32, size: Ptr, flags: i32) -> bool {
    unsafe { with(|u| u.begin_child(id, v(size), true, flags)) }
}
pub(crate) unsafe fn ui_begin_combo(label: Ptr, preview: Ptr, flags: i32) -> bool {
    unsafe { with(|u| u.begin_combo(&text(label), &text(preview), flags)) }
}
pub(crate) fn ui_begin_disabled(disabled: bool) {
    with(|u| u.begin_disabled(disabled))
}
pub(crate) extern "C" fn ui_begin_group() {
    with(|u| u.begin_group())
}
pub(crate) unsafe fn ui_begin_list_box(name: Ptr, size: Ptr) -> bool {
    unsafe { with(|u| u.begin_list(&text(name), v(size))) }
}
pub(crate) fn ui_begin_main_menu_bar() -> bool {
    with(|u| u.begin_main_menu())
}
pub(crate) unsafe fn ui_begin_menu(label: Ptr, enabled: bool) -> bool {
    unsafe { with(|u| u.menu(&text(label), enabled)) }
}
pub(crate) extern "C" fn ui_begin_menu_bar() -> bool {
    with(|u| u.menu_bar())
}
pub(crate) unsafe fn ui_begin_popup(name: Ptr, flags: i32) -> bool {
    unsafe {
        with(|u| u.begin_popup_id(u.id(text(name).as_bytes()), &text(name), flags, None, false))
    }
}
pub(crate) unsafe fn ui_begin_popup_context_item(name: Ptr, flags: i32) -> bool {
    unsafe { with(|u| u.context_popup(optional(name).as_deref(), flags, 0)) }
}
pub(crate) unsafe fn ui_begin_popup_context_void(name: Ptr, flags: i32) -> bool {
    unsafe { with(|u| u.context_popup(optional(name).as_deref(), flags, 2)) }
}
pub(crate) unsafe fn ui_begin_popup_context_window(name: Ptr, flags: i32) -> bool {
    unsafe { with(|u| u.context_popup(optional(name).as_deref(), flags, 1)) }
}
pub(crate) unsafe fn ui_begin_popup_modal(name: Ptr, open: Ptr, flags: i32) -> bool {
    unsafe {
        with(|u| {
            u.begin_popup_id(
                u.id(text(name).as_bytes()),
                &text(name),
                flags,
                open.cast::<bool>().as_mut(),
                true,
            )
        })
    }
}
pub(crate) unsafe fn ui_begin_table(
    _id: Ptr,
    count: i32,
    flags: i32,
    outer_size: Ptr,
    _inner_width: f32,
) -> bool {
    unsafe { with(|u| u.start_columns(count, v(outer_size), flags)) }
}
pub(crate) extern "C" fn ui_begin_tooltip() {
    with(|u| u.tooltip())
}
pub(crate) extern "C" fn ui_bullet() {
    with(|u| u.bullet())
}
pub(crate) unsafe fn ui_button(name: Ptr, size: Ptr) -> bool {
    unsafe { with(|u| u.button(&text(name), v(size), false, false, 0)) }
}
pub(crate) unsafe fn ui_button_ex(name: Ptr, size: Ptr, flags: i32) -> bool {
    unsafe { with(|u| u.button(&text(name), v(size), false, false, flags)) }
}
pub(crate) extern "C" fn ui_calc_item_width() -> f32 {
    with(|u| u.item_width())
}
pub(crate) unsafe extern "C" fn ui_calc_list_clipping(
    count: i32,
    height: f32,
    first: Ptr,
    last: Ptr,
) {
    unsafe { clip_rows(count, height, first, last) }
}
pub(crate) unsafe fn ui_calc_text_size(begin: Ptr, end: Ptr, hide_label: bool, wrap: f32) -> Pair {
    unsafe { with(|u| u.measure(&range(begin, end), hide_label, wrap).into()) }
}
pub(crate) fn ui_capture_keyboard_from_app(capture: bool) {
    with(|u| u.keyboard_capture(capture))
}
pub(crate) fn ui_capture_mouse_from_app(capture: bool) {
    with(|u| u.mouse_capture(capture))
}
pub(crate) unsafe fn ui_checkbox(name: Ptr, checked: Ptr) -> bool {
    unsafe { set_boolean(checked, |v| with(|u| u.check(&text(name), v, false))) }
}
pub(crate) unsafe fn ui_checkbox_flags(name: Ptr, slot: Ptr, bits: u32) -> bool {
    unsafe { toggle_bits(name, slot, bits) }
}
pub(crate) extern "C" fn ui_close_current_popup() {
    with(|u| u.close_popup())
}
pub(crate) unsafe fn ui_collapsing_header(name: Ptr, opened: Ptr, flags: i32) -> bool {
    unsafe {
        with(|u| {
            u.tree(
                u.id(text(name).as_bytes()),
                &text(name),
                flags,
                true,
                opened.cast::<bool>().as_mut(),
            )
        })
    }
}
pub(crate) unsafe fn ui_collapsing_header_label(name: Ptr, flags: i32) -> bool {
    unsafe { with(|u| u.tree(u.id(text(name).as_bytes()), &text(name), flags, true, None)) }
}
pub(crate) unsafe fn ui_color_button(name: Ptr, color: Ptr, _flags: i32, size: Pair) -> bool {
    unsafe { with(|u| u.color_button(&text(name), rgba(color), size.vec())) }
}
pub(crate) unsafe extern "C" fn ui_color_convert_float4_to_u32(color: Ptr) -> u32 {
    unsafe { ui::rgba(rgba(color)) }
}
pub(crate) unsafe extern "C" fn ui_color_convert_hsvto_rgb(
    hue: f32,
    saturation: f32,
    value: f32,
    red: Ptr,
    green: Ptr,
    blue: Ptr,
) {
    unsafe { convert(hue, saturation, value, red, green, blue, false) }
}
pub(crate) unsafe extern "C" fn ui_color_convert_rgbto_hsv(
    red: f32,
    green: f32,
    blue: f32,
    hue: Ptr,
    saturation: Ptr,
    value: Ptr,
) {
    unsafe { convert(red, green, blue, hue, saturation, value, true) }
}
pub(crate) fn ui_color_convert_u32_to_float4(color: u32) -> Vec4 {
    ui::unpack(color).into()
}
pub(crate) unsafe fn ui_color_edit3(name: Ptr, value: Ptr, _flags: i32) -> bool {
    unsafe { color_edit(name, value, false, false) }
}
pub(crate) unsafe fn ui_color_edit4(name: Ptr, value: Ptr, _flags: i32) -> bool {
    unsafe { color_edit(name, value, true, false) }
}
pub(crate) unsafe fn ui_color_picker3(name: Ptr, value: Ptr, _flags: i32) -> bool {
    unsafe { color_edit(name, value, false, true) }
}
pub(crate) unsafe fn ui_color_picker4(name: Ptr, value: Ptr, _flags: i32, _reference: Ptr) -> bool {
    unsafe { color_edit(name, value, true, true) }
}
pub(crate) fn ui_columns(count: i32, _id: Ptr, border: bool) {
    with(|u| u.legacy_columns(count, border))
}
pub(crate) unsafe fn ui_combo(name: Ptr, index: Ptr, items: Ptr, count: i32, limit: i32) -> bool {
    unsafe { choose_box(name, index, items, count, limit, false) }
}
pub(crate) unsafe fn ui_combo_packed(name: Ptr, index: Ptr, items: Ptr, limit: i32) -> bool {
    unsafe { choose_box(name, index, items, -1, limit, false) }
}
pub(crate) fn shutdown() {
    VIEW.with_borrow_mut(|v| *v = None);
    SEARCHES.with_borrow_mut(|m| m.clear());
}
pub(crate) unsafe fn ui_drag_float(
    name: Ptr,
    dst: Ptr,
    speed: f32,
    min: f32,
    max: f32,
    format: Ptr,
    _flags: i32,
) -> bool {
    unsafe {
        numeric(
            name,
            8,
            dst,
            1,
            Numeric::Drag {
                speed: speed.into(),
                min: min.into(),
                max: max.into(),
            },
            format,
        )
    }
}
pub(crate) unsafe fn ui_drag_float3(
    name: Ptr,
    dst: Ptr,
    speed: f32,
    min: f32,
    max: f32,
    format: Ptr,
    _flags: i32,
) -> bool {
    unsafe {
        numeric(
            name,
            8,
            dst,
            3,
            Numeric::Drag {
                speed: speed.into(),
                min: min.into(),
                max: max.into(),
            },
            format,
        )
    }
}
pub(crate) unsafe fn ui_drag_float_range2(
    name: Ptr,
    min_value: Ptr,
    max_value: Ptr,
    speed: f32,
    min: f32,
    max: f32,
    format: Ptr,
    _format_max: Ptr,
    _flags: i32,
) -> bool {
    unsafe {
        drag_pair(
            name,
            8,
            min_value,
            max_value,
            speed,
            min.into(),
            max.into(),
            format,
        )
    }
}
pub(crate) unsafe fn ui_drag_int(
    name: Ptr,
    dst: Ptr,
    speed: f32,
    min: i32,
    max: i32,
    format: Ptr,
    _flags: i32,
) -> bool {
    unsafe {
        numeric(
            name,
            4,
            dst,
            1,
            Numeric::Drag {
                speed: speed.into(),
                min: min.into(),
                max: max.into(),
            },
            format,
        )
    }
}
pub(crate) unsafe fn ui_drag_int2(
    name: Ptr,
    dst: Ptr,
    speed: f32,
    min: i32,
    max: i32,
    format: Ptr,
    _flags: i32,
) -> bool {
    unsafe {
        numeric(
            name,
            4,
            dst,
            2,
            Numeric::Drag {
                speed: speed.into(),
                min: min.into(),
                max: max.into(),
            },
            format,
        )
    }
}
pub(crate) unsafe fn ui_drag_int3(
    name: Ptr,
    dst: Ptr,
    speed: f32,
    min: i32,
    max: i32,
    format: Ptr,
    _flags: i32,
) -> bool {
    unsafe {
        numeric(
            name,
            4,
            dst,
            3,
            Numeric::Drag {
                speed: speed.into(),
                min: min.into(),
                max: max.into(),
            },
            format,
        )
    }
}
pub(crate) unsafe fn ui_drag_int4(
    name: Ptr,
    dst: Ptr,
    speed: f32,
    min: i32,
    max: i32,
    format: Ptr,
    _flags: i32,
) -> bool {
    unsafe {
        numeric(
            name,
            4,
            dst,
            4,
            Numeric::Drag {
                speed: speed.into(),
                min: min.into(),
                max: max.into(),
            },
            format,
        )
    }
}
pub(crate) unsafe fn ui_drag_int_range2(
    name: Ptr,
    min_value: Ptr,
    max_value: Ptr,
    speed: f32,
    min: i32,
    max: i32,
    format: Ptr,
    _format_max: Ptr,
    _flags: i32,
) -> bool {
    unsafe {
        drag_pair(
            name,
            4,
            min_value,
            max_value,
            speed,
            min.into(),
            max.into(),
            format,
        )
    }
}
pub(crate) unsafe fn ui_drag_scalar(
    name: Ptr,
    kind: i32,
    dst: Ptr,
    speed: f32,
    min: Ptr,
    max: Ptr,
    format: Ptr,
    _power: f32,
) -> bool {
    unsafe {
        numeric(
            name,
            kind,
            dst,
            1,
            Numeric::Drag {
                speed: speed.into(),
                min: scalar(kind, min),
                max: scalar(kind, max),
            },
            format,
        )
    }
}
pub(crate) unsafe fn ui_drag_scalar_n(
    name: Ptr,
    kind: i32,
    dst: Ptr,
    count: i32,
    speed: f32,
    min: Ptr,
    max: Ptr,
    format: Ptr,
    _power: f32,
) -> bool {
    unsafe {
        numeric(
            name,
            kind,
            dst,
            count,
            Numeric::Drag {
                speed: speed.into(),
                min: scalar(kind, min),
                max: scalar(kind, max),
            },
            format,
        )
    }
}
pub(crate) unsafe extern "C" fn ui_dummy(size: Ptr) {
    unsafe { with(|u| u.dummy(v(size))) }
}
pub(crate) extern "C" fn ui_end() {
    with(|u| u.end())
}
pub(crate) extern "C" fn ui_end_child() {
    with(|u| u.end())
}
pub(crate) extern "C" fn ui_end_child_frame() {
    with(|u| u.end())
}
pub(crate) extern "C" fn ui_end_combo() {
    with(|u| u.end_popup())
}
pub(crate) extern "C" fn ui_end_disabled() {
    with(|u| u.end_disabled())
}
pub(crate) fn ui_end_frame() {
    render()
}
pub(crate) extern "C" fn ui_end_group() {
    with(|u| u.end_group())
}
pub(crate) extern "C" fn ui_end_list_box() {
    with(|u| u.end())
}
pub(crate) fn ui_end_main_menu_bar() {
    with(|u| u.end())
}
pub(crate) extern "C" fn ui_end_menu() {
    with(|u| u.end_popup())
}
pub(crate) extern "C" fn ui_end_menu_bar() {
    with(|u| u.end_bar())
}
pub(crate) extern "C" fn ui_end_popup() {
    with(|u| u.end_popup())
}
pub(crate) fn ui_end_table() {
    with(|u| u.end_columns())
}
pub(crate) extern "C" fn ui_end_tooltip() {
    with(|u| u.end())
}
pub(crate) fn ui_get_background_draw_list() -> Ptr {
    handle(ui::BACK as usize)
}
pub(crate) fn ui_get_clipboard_text() -> Ptr {
    desktop::get_clipboard_text()
}
pub(crate) unsafe extern "C" fn ui_get_color_u32(color: Ptr) -> u32 {
    script_color(unsafe { rgba(color) })
}
pub(crate) fn script_color(mut color: [f32; 4]) -> u32 {
    with(|u| {
        color[3] *= u.style.alpha;
        ui::rgba(color)
    })
}
pub(crate) fn ui_get_color_u32_style(index: i32, opacity: f32) -> u32 {
    with(|u| ui::rgba(u.style.col(index as usize, opacity)))
}
pub(crate) extern "C" fn ui_get_column_index() -> i32 {
    with(|u| u.column())
}
pub(crate) extern "C" fn ui_get_column_offset(column: i32) -> f32 {
    with(|u| u.column_size(column, true))
}
pub(crate) extern "C" fn ui_get_column_width(column: i32) -> f32 {
    with(|u| u.column_size(column, false))
}
pub(crate) extern "C" fn ui_get_columns_count() -> i32 {
    with(|u| u.column_count())
}
pub(crate) extern "C" fn ui_get_content_region_avail() -> Pair {
    with(|u| u.available().into())
}
pub(crate) extern "C" fn ui_get_content_region_max() -> Pair {
    with(|u| u.window_max().into())
}
pub(crate) extern "C" fn ui_get_cursor_pos() -> Pair {
    with(|u| u.local_cursor().into())
}
pub(crate) extern "C" fn ui_get_cursor_pos_x() -> f32 {
    with(|u| u.local_cursor().x)
}
pub(crate) extern "C" fn ui_get_cursor_pos_y() -> f32 {
    with(|u| u.local_cursor().y)
}
pub(crate) extern "C" fn ui_get_cursor_screen_pos() -> Pair {
    with(|u| u.cursor().into())
}
pub(crate) extern "C" fn ui_get_cursor_start_pos() -> Pair {
    with(|u| u.local_start().into())
}
pub(crate) fn ui_get_font() -> Ptr {
    with(|u| handle(u.font_handle()))
}
pub(crate) fn ui_get_foreground_draw_list() -> Ptr {
    handle(ui::FRONT as usize)
}
pub(crate) extern "C" fn ui_get_frame_count() -> i32 {
    with(|u| u.frame)
}
pub(crate) extern "C" fn ui_get_frame_height() -> f32 {
    with(|u| u.frame_height())
}
pub(crate) extern "C" fn ui_get_frame_height_with_spacing() -> f32 {
    with(|u| u.frame_height() + u.style.spacing().y)
}
pub(crate) unsafe fn ui_get_id(label: Ptr) -> u32 {
    unsafe { with(|u| u.id(text(label).as_bytes())) }
}
pub(crate) extern "C" fn ui_get_id_address(addr: Ptr) -> u32 {
    with(|u| u.id(addr.addr().to_le_bytes()))
}
pub(crate) extern "C" fn ui_get_item_rect_max() -> Pair {
    with(|u| u.last.rect.max.into())
}
pub(crate) extern "C" fn ui_get_item_rect_min() -> Pair {
    with(|u| u.last.rect.min.into())
}
pub(crate) extern "C" fn ui_get_item_rect_size() -> Pair {
    with(|u| u.last.rect.size().into())
}
pub(crate) extern "C" fn ui_get_key_index(key: i32) -> i32 {
    with(|u| u.state.io.key(key as usize) as i32)
}
pub(crate) extern "C" fn ui_get_mouse_cursor() -> i32 {
    with(|u| u.input.cursor)
}
pub(crate) fn ui_get_mouse_drag_delta(button: i32, threshold: f32) -> Pair {
    with(|u| {
        let m = u.input.button(button);
        if m.dragging(threshold) || (m.press.released && m.distance >= threshold.max(0.)) {
            (u.input.at - m.start).into()
        } else {
            Pair(0., 0.)
        }
    })
}
pub(crate) extern "C" fn ui_get_mouse_pos() -> Pair {
    with(|u| u.input.at.into())
}
pub(crate) extern "C" fn ui_get_mouse_pos_on_opening_current_popup() -> Pair {
    with(|u| u.opening().into())
}
pub(crate) extern "C" fn ui_get_scroll_max_x() -> f32 {
    with(|u| u.scroll_max().x)
}
pub(crate) extern "C" fn ui_get_scroll_max_y() -> f32 {
    with(|u| u.scroll_max().y)
}
pub(crate) extern "C" fn ui_get_scroll_x() -> f32 {
    with(|u| u.scroll().x)
}
pub(crate) extern "C" fn ui_get_scroll_y() -> f32 {
    with(|u| u.scroll().y)
}
pub(crate) fn ui_get_style_color_name(index: i32) -> Ptr {
    ui::NAMES
        .get(index as usize)
        .unwrap_or(&c"Unknown")
        .as_ptr()
        .cast_mut()
        .cast()
}
pub(crate) fn ui_get_style_color_vec4(index: i32) -> Ptr {
    with(|u| {
        std::ptr::from_mut(&mut u.style.colors[(index as usize).min(ui::NAMES.len() - 1)]).cast()
    })
}
pub(crate) extern "C" fn ui_get_text_line_height() -> f32 {
    with(|u| u.line_height())
}
pub(crate) extern "C" fn ui_get_text_line_height_with_spacing() -> f32 {
    with(|u| u.line_height() + u.style.spacing().y)
}
pub(crate) fn ui_get_time() -> f64 {
    with(|u| u.input.time)
}
pub(crate) extern "C" fn ui_get_tree_node_to_label_spacing() -> f32 {
    with(|u| u.frame_height() + u.style.pair(15).x)
}
pub(crate) extern "C" fn ui_get_window_content_region_max() -> Pair {
    with(|u| u.window_max().into())
}
pub(crate) extern "C" fn ui_get_window_content_region_min() -> Pair {
    with(|u| u.window_min().into())
}
pub(crate) fn ui_get_window_draw_list() -> Ptr {
    with(|u| handle(u.draw_list() as usize))
}
pub(crate) extern "C" fn ui_get_window_height() -> f32 {
    with(|u| u.size().y)
}
pub(crate) extern "C" fn ui_get_window_pos() -> Pair {
    with(|u| u.pos().into())
}
pub(crate) extern "C" fn ui_get_window_size() -> Pair {
    with(|u| u.size().into())
}
pub(crate) extern "C" fn ui_get_window_width() -> f32 {
    with(|u| u.size().x)
}
pub(crate) unsafe fn ui_image(
    texture: Ptr,
    size: Ptr,
    uv_min: Ptr,
    uv_max: Ptr,
    tint: Ptr,
    border: Ptr,
) {
    unsafe {
        with(|u| {
            u.image(
                texture.addr() as u64,
                v(size),
                rect(uv_min, uv_max),
                rgba(tint),
                rgba(border),
                None,
            );
        })
    }
}
pub(crate) unsafe fn ui_image_button(
    texture: Ptr,
    size: Ptr,
    uv_min: Ptr,
    uv_max: Ptr,
    padding: i32,
    background: Ptr,
    tint: Ptr,
) -> bool {
    unsafe {
        with(|u| {
            u.image(
                texture.addr() as u64,
                v(size),
                rect(uv_min, uv_max),
                rgba(tint),
                rgba(background),
                Some(padding),
            )
        })
    }
}
pub(crate) extern "C" fn ui_indent(width: f32) {
    with(|u| u.indent(width, true))
}
pub(crate) unsafe fn ui_input_float(
    name: Ptr,
    dst: Ptr,
    step: f32,
    fast: f32,
    format: Ptr,
    _flags: i32,
) -> bool {
    unsafe {
        numeric(
            name,
            8,
            dst,
            1,
            Numeric::Input {
                step: step.into(),
                fast: fast.into(),
            },
            format,
        )
    }
}
pub(crate) unsafe fn ui_input_float2(name: Ptr, dst: Ptr, format: Ptr, _flags: i32) -> bool {
    unsafe {
        numeric(
            name,
            8,
            dst,
            2,
            Numeric::Input { step: 0., fast: 0. },
            format,
        )
    }
}
pub(crate) unsafe fn ui_input_float3(name: Ptr, dst: Ptr, format: Ptr, _flags: i32) -> bool {
    unsafe {
        numeric(
            name,
            8,
            dst,
            3,
            Numeric::Input { step: 0., fast: 0. },
            format,
        )
    }
}
pub(crate) unsafe fn ui_input_float4(name: Ptr, dst: Ptr, format: Ptr, _flags: i32) -> bool {
    unsafe {
        numeric(
            name,
            8,
            dst,
            4,
            Numeric::Input { step: 0., fast: 0. },
            format,
        )
    }
}
pub(crate) unsafe fn ui_input_int(name: Ptr, dst: Ptr, step: i32, fast: i32, _flags: i32) -> bool {
    unsafe {
        numeric(
            name,
            4,
            dst,
            1,
            Numeric::Input {
                step: step.into(),
                fast: fast.into(),
            },
            NULL,
        )
    }
}
pub(crate) unsafe fn ui_input_text(
    name: Ptr,
    dst: Ptr,
    capacity: u64,
    flags: i32,
    callback: Ptr,
    data: Ptr,
) -> bool {
    unsafe { edit_text(name, dst, capacity, None, flags, callback, data) }
}
pub(crate) unsafe fn ui_input_text_multiline(
    name: Ptr,
    dst: Ptr,
    capacity: u64,
    size: Ptr,
    flags: i32,
    callback: Ptr,
    data: Ptr,
) -> bool {
    unsafe { edit_text(name, dst, capacity, Some(v(size)), flags, callback, data) }
}
pub(crate) unsafe fn ui_invisible_button(name: Ptr, size: Ptr, flags: i32) -> bool {
    unsafe { with(|u| u.button(&text(name), v(size), true, false, flags)) }
}
pub(crate) extern "C" fn ui_is_any_item_active() -> bool {
    with(|u| u.state.active_id != 0)
}
pub(crate) extern "C" fn ui_is_any_item_hovered() -> bool {
    with(|u| u.state.hovered_id != 0)
}
pub(crate) extern "C" fn ui_is_item_active() -> bool {
    with(|u| u.last.active)
}
pub(crate) extern "C" fn ui_is_item_clicked(button: i32) -> bool {
    with(|u| u.last.hovered && u.input.button(button).press.pressed)
}
pub(crate) extern "C" fn ui_is_item_focused() -> bool {
    with(|u| u.last.focused)
}
pub(crate) fn ui_is_item_hovered(flags: i32) -> bool {
    with(|u| u.is_hovered(flags))
}
pub(crate) extern "C" fn ui_is_item_visible() -> bool {
    with(|u| u.last.visible)
}
pub(crate) extern "C" fn ui_is_key_down(key: i32) -> bool {
    with(|u| u.input.key(key).down)
}
pub(crate) fn ui_is_key_pressed(key: i32, repeat: bool) -> bool {
    with(|u| u.input.key(key).hit(repeat))
}
pub(crate) extern "C" fn ui_is_key_released(key: i32) -> bool {
    with(|u| u.input.key(key).released)
}
pub(crate) fn ui_is_mouse_clicked(button: i32, repeat: bool) -> bool {
    with(|u| u.input.button(button).press.hit(repeat))
}
pub(crate) extern "C" fn ui_is_mouse_double_clicked(button: i32) -> bool {
    with(|u| u.input.button(button).double)
}
pub(crate) extern "C" fn ui_is_mouse_down(button: i32) -> bool {
    with(|u| u.input.button(button).press.down)
}
pub(crate) extern "C" fn ui_is_mouse_dragging(button: i32, threshold: f32) -> bool {
    with(|u| u.input.button(button).dragging(threshold))
}
pub(crate) unsafe fn ui_is_mouse_hovering_rect(start: Ptr, end: Ptr, clip: bool) -> bool {
    unsafe { with(|u| u.mouse_in(rect(start, end), clip)) }
}
pub(crate) extern "C" fn ui_is_mouse_released(button: i32) -> bool {
    with(|u| u.input.button(button).press.released)
}
pub(crate) unsafe fn ui_is_popup_open(name: Ptr, flags: i32) -> bool {
    unsafe { with(|u| u.popup_open(u.id(text(name).as_bytes()), flags)) }
}
pub(crate) unsafe extern "C" fn ui_is_rect_visible(size: Ptr) -> bool {
    unsafe { with(|u| u.visible(Rect::from_min_size(u.cursor(), v(size)))) }
}
pub(crate) unsafe extern "C" fn ui_is_rect_visible_bounds(start: Ptr, end: Ptr) -> bool {
    unsafe { with(|u| u.visible(rect(start, end))) }
}
pub(crate) extern "C" fn ui_is_window_appearing() -> bool {
    with(|u| u.appearing())
}
pub(crate) extern "C" fn ui_is_window_collapsed() -> bool {
    with(|u| u.collapsed())
}
pub(crate) fn ui_is_window_focused(flags: i32) -> bool {
    with(|u| u.focused(flags))
}
pub(crate) fn ui_is_window_hovered(flags: i32) -> bool {
    with(|u| u.hovered(flags))
}
pub(crate) unsafe fn ui_list_box(
    name: Ptr,
    index: Ptr,
    items: Ptr,
    count: i32,
    height: i32,
) -> bool {
    unsafe { choose_box(name, index, items, count, height, true) }
}
pub(crate) unsafe fn ui_menu_item(name: Ptr, shortcut: Ptr, checked: Ptr, enabled: bool) -> bool {
    unsafe {
        if checked.is_null() {
            with(|u| u.menu_item(&text(name), &text(shortcut), false, enabled))
        } else {
            set_boolean(checked, |v| {
                with(|u| u.menu_item(&text(name), &text(shortcut), v, enabled))
            })
        }
    }
}
pub(crate) unsafe fn ui_menu_item_value(
    name: Ptr,
    shortcut: Ptr,
    checked: bool,
    enabled: bool,
) -> bool {
    unsafe { with(|u| u.menu_item(&text(name), &text(shortcut), checked, enabled)) }
}
pub(crate) fn ui_new_frame() {
    frame()
}
pub(crate) extern "C" fn ui_new_line() {
    with(|u| u.new_line())
}
pub(crate) extern "C" fn ui_next_column() {
    with(|u| {
        u.next_cell(None);
    })
}
pub(crate) unsafe fn ui_open_popup(name: Ptr, _flags: i32) {
    unsafe { with(|u| u.open_popup(u.id(text(name).as_bytes()), u.input.at)) }
}
pub(crate) unsafe fn ui_open_popup_on_item_click(name: Ptr, flags: i32) {
    unsafe {
        with(|u| {
            if u.last.hovered && u.input.button(flags & 31).press.released {
                u.open_popup(u.context_id(optional(name).as_deref(), 0), u.input.at);
            }
        })
    }
}
pub(crate) unsafe fn ui_plot_histogram(
    label: Ptr,
    getter: Ptr,
    data: Ptr,
    count: i32,
    offset: i32,
    overlay: Ptr,
    min: f32,
    max: f32,
    size: Pair,
) {
    unsafe {
        plots(
            label, getter, data, count, offset, overlay, min, max, size, 0, true,
        )
    }
}
pub(crate) unsafe fn ui_plot_histogram_slice(
    label: Ptr,
    data: Ptr,
    count: i32,
    offset: i32,
    overlay: Ptr,
    min: f32,
    max: f32,
    size: Pair,
    stride: i32,
) {
    unsafe {
        plots(
            label, NULL, data, count, offset, overlay, min, max, size, stride, true,
        )
    }
}
pub(crate) unsafe fn ui_plot_lines(
    label: Ptr,
    data: *const f32,
    count: i32,
    offset: i32,
    overlay: Ptr,
    min: f32,
    max: f32,
    size: Pair,
    stride: i32,
) {
    unsafe {
        plots(
            label,
            NULL,
            data.cast_mut().cast(),
            count,
            offset,
            overlay,
            min,
            max,
            size,
            stride,
            false,
        )
    }
}
pub(crate) extern "C" fn ui_pop_allow_keyboard_focus() {
    with(|u| u.pop_flag())
}
pub(crate) extern "C" fn ui_pop_button_repeat() {
    with(|u| u.pop_flag())
}
pub(crate) extern "C" fn ui_pop_font() {
    with(|u| {
        u.fonts.pop();
    })
}
pub(crate) extern "C" fn ui_pop_id() {
    with(|u| u.pop_id())
}
pub(crate) fn ui_pop_item_flag() {
    with(|u| u.pop_flag())
}
pub(crate) extern "C" fn ui_pop_item_width() {
    with(|u| {
        u.widths.pop();
    })
}
pub(crate) extern "C" fn ui_pop_style_color(count: i32) {
    with(|u| u.style.pop_color(count))
}
pub(crate) extern "C" fn ui_pop_style_var(count: i32) {
    with(|u| u.style.pop(count))
}
pub(crate) extern "C" fn ui_pop_text_wrap_pos() {
    with(|u| {
        u.wraps.pop();
    })
}
pub(crate) unsafe fn ui_progress_bar(amount: f32, size: Ptr, label: Ptr) {
    unsafe { with(|u| u.progress(amount, v(size), optional(label).as_deref())) }
}
pub(crate) fn ui_push_allow_keyboard_focus(allow: bool) {
    with(|u| u.push_flag(8, !allow))
}
pub(crate) fn ui_push_button_repeat(repeat: bool) {
    with(|u| u.push_flag(2, repeat))
}
pub(crate) fn ui_push_font(font: Ptr) {
    with(|u| u.fonts.push(font.addr()))
}
pub(crate) unsafe fn ui_push_id(label: Ptr) {
    unsafe { with(|u| u.push_id(text(label).as_bytes())) }
}
pub(crate) extern "C" fn ui_push_id_int(value: i32) {
    with(|u| u.push_id(value.to_le_bytes()))
}
pub(crate) extern "C" fn ui_push_id_address(addr: Ptr) {
    with(|u| u.push_id(addr.addr().to_le_bytes()))
}
pub(crate) fn ui_push_item_flag(flag: i32, enabled: bool) {
    with(|u| u.push_flag(flag, enabled))
}
pub(crate) extern "C" fn ui_push_item_width(width: f32) {
    with(|u| u.widths.push(width))
}
pub(crate) unsafe extern "C" fn ui_push_style_color(index: i32, color: Ptr) {
    unsafe { with(|u| u.style.push_color(index as usize, rgba(color))) }
}
pub(crate) unsafe extern "C" fn ui_push_style_var(index: i32, value: Ptr) {
    unsafe { with(|u| u.style.push(index as usize, v(value).into())) }
}
pub(crate) extern "C" fn ui_push_style_var_scalar(index: i32, value: f32) {
    with(|u| u.style.push(index as usize, [value, 0.]))
}
pub(crate) extern "C" fn ui_push_text_wrap_pos(width: f32) {
    with(|u| u.wraps.push(width))
}
pub(crate) unsafe fn ui_radio_button(name: Ptr, checked: bool) -> bool {
    unsafe { with(|u| u.check(&text(name), checked, true)) }
}
pub(crate) unsafe fn ui_radio_button_int(name: Ptr, current: Ptr, value: i32) -> bool {
    unsafe { radio(name, current, value) }
}
pub(crate) fn ui_render() {
    render()
}
pub(crate) extern "C" fn ui_reset_mouse_drag_delta(button: i32) {
    with(|u| {
        if let Some(button) = u.input.mouse.get_mut(button as usize) {
            button.start = u.input.at;
            button.distance = 0.;
        }
    })
}
pub(crate) extern "C" fn ui_same_line(offset: f32, spacing: f32) {
    with(|u| u.same_line(offset, spacing))
}
pub(crate) unsafe fn ui_selectable(name: Ptr, selected: Ptr, flags: i32, size: Ptr) -> bool {
    unsafe {
        if selected.is_null() {
            with(|u| u.selectable(&text(name), false, flags, v(size)))
        } else {
            set_boolean(selected, |value| {
                with(|u| u.selectable(&text(name), value, flags, v(size)))
            })
        }
    }
}
pub(crate) unsafe fn ui_selectable_value(name: Ptr, selected: bool, flags: i32, size: Ptr) -> bool {
    unsafe { with(|u| u.selectable(&text(name), selected, flags, v(size))) }
}
pub(crate) extern "C" fn ui_separator() {
    with(|u| u.separator())
}
pub(crate) unsafe fn ui_set_clipboard_text(content: Ptr) {
    unsafe {
        desktop::set_clipboard_text(content);
    }
}
pub(crate) fn ui_set_color_edit_options(options: i32) {
    with(|u| u.color_options = options)
}
pub(crate) extern "C" fn ui_set_column_offset(column: i32, offset: f32) {
    with(|u| u.set_column(column, offset, true))
}
pub(crate) extern "C" fn ui_set_column_width(column: i32, width: f32) {
    with(|u| u.set_column(column, width, false))
}
pub(crate) unsafe extern "C" fn ui_set_cursor_pos(at: Ptr) {
    unsafe { with(|u| u.set_local(v(at))) }
}
pub(crate) extern "C" fn ui_set_cursor_pos_x(x: f32) {
    with(|u| u.set_local(vec2(x, u.local_cursor().y)))
}
pub(crate) extern "C" fn ui_set_cursor_pos_y(y: f32) {
    with(|u| u.set_local(vec2(u.local_cursor().x, y)))
}
pub(crate) unsafe extern "C" fn ui_set_cursor_screen_pos(at: Ptr) {
    unsafe { with(|u| u.set_cursor(point(at))) }
}
pub(crate) extern "C" fn ui_set_item_allow_overlap() {
    with(|u| u.allow_overlap())
}
pub(crate) extern "C" fn ui_set_item_default_focus() {
    with(|u| u.default_focus())
}
pub(crate) extern "C" fn ui_set_keyboard_focus_here(offset: i32) {
    with(|u| u.focus_here(offset))
}
pub(crate) extern "C" fn ui_set_mouse_cursor(cursor: i32) {
    with(|u| u.input.cursor = cursor)
}
pub(crate) fn ui_set_next_item_open(opened: bool, cond: i32) {
    with(|u| u.next_open = Some((opened, cond)))
}
pub(crate) fn ui_set_next_window_bg_alpha(alpha: f32) {
    with(|u| u.next.alpha = Some(alpha))
}
pub(crate) fn ui_set_next_window_collapsed(collapsed: bool, cond: i32) {
    with(|u| u.next.collapsed = Some((collapsed, cond)))
}
pub(crate) unsafe extern "C" fn ui_set_next_window_content_size(size: Ptr) {
    unsafe { with(|u| u.next.content = Some(v(size))) }
}
pub(crate) extern "C" fn ui_set_next_window_focus() {
    with(|u| u.next.focus = true)
}
pub(crate) unsafe fn ui_set_next_window_pos(at: Ptr, cond: i32, pivot: Ptr) {
    unsafe { with(|u| u.next.position = Some((point(at), cond, v(pivot)))) }
}
pub(crate) unsafe extern "C" fn ui_set_next_window_size(size: Ptr, cond: i32) {
    unsafe { with(|u| u.next.size = Some((v(size), cond))) }
}
pub(crate) unsafe fn ui_set_next_window_size_constraints(
    min: Ptr,
    max: Ptr,
    resize: Ptr,
    _data: Ptr,
) {
    unsafe {
        with(|u| {
            u.next.constraints = Some((v(min), v(max)));
            u.next.smooth_fit = !resize.is_null();
        })
    }
}
pub(crate) extern "C" fn ui_set_scroll_from_pos_y(y: f32, ratio: f32) {
    with(|u| u.scroll_from(y, ratio))
}
pub(crate) extern "C" fn ui_set_scroll_here_y(ratio: f32) {
    with(|u| {
        u.scroll_from(
            u.last.rect.min.y - u.pos().y + u.last.rect.height() * ratio,
            ratio,
        )
    })
}
pub(crate) extern "C" fn ui_set_scroll_x(x: f32) {
    with(|u| u.set_scroll(u.current(), 0, x))
}
pub(crate) extern "C" fn ui_set_scroll_y_here(y: f32) {
    with(|u| u.set_scroll(u.current(), 1, y))
}
pub(crate) fn ui_set_window_collapsed(collapsed: bool, cond: i32) {
    with(|u| u.set_collapsed(u.current(), collapsed, cond))
}
pub(crate) unsafe fn ui_set_window_collapsed_named(name: Ptr, collapsed: bool, cond: i32) {
    unsafe { with(|u| u.set_collapsed(u.window_id(Some(&text(name))), collapsed, cond)) }
}
pub(crate) extern "C" fn ui_set_window_focus() {
    with(|u| u.focus(u.current()))
}
pub(crate) unsafe fn ui_set_window_focus_named(name: Ptr) {
    unsafe {
        with(|u| {
            u.focus(if name.is_null() {
                0
            } else {
                u.window_id(Some(&text(name)))
            })
        })
    }
}
pub(crate) extern "C" fn ui_set_window_font_scale(factor: f32) {
    with(|u| u.scale(factor))
}
pub(crate) unsafe extern "C" fn ui_set_window_pos(at: Ptr, cond: i32) {
    unsafe { with(|u| u.set_pos(u.current(), point(at), cond)) }
}
pub(crate) unsafe fn ui_set_window_pos_named(name: Ptr, at: Ptr, cond: i32) {
    unsafe { with(|u| u.set_pos(u.window_id(Some(&text(name))), point(at), cond)) }
}
pub(crate) unsafe extern "C" fn ui_set_window_size(size: Ptr, cond: i32) {
    unsafe { with(|u| u.set_size(u.current(), v(size), cond)) }
}
pub(crate) unsafe fn ui_set_window_size_named(name: Ptr, size: Ptr, cond: i32) {
    unsafe { with(|u| u.set_size(u.window_id(Some(&text(name))), v(size), cond)) }
}
pub(crate) unsafe fn ui_show_demo_window(show: Ptr) {
    unsafe { with(|u| u.demo(show.cast::<bool>().as_mut().unwrap_or(&mut true))) }
}
pub(crate) unsafe fn ui_slider_angle(
    name: Ptr,
    dst: Ptr,
    min: f32,
    max: f32,
    format: Ptr,
    _flags: i32,
) -> bool {
    unsafe { angle_slider(name, dst, min, max, format) }
}
pub(crate) unsafe fn ui_slider_float(
    name: Ptr,
    dst: Ptr,
    min: f32,
    max: f32,
    format: Ptr,
    _flags: i32,
) -> bool {
    unsafe {
        numeric(
            name,
            8,
            dst,
            1,
            Numeric::Slider {
                min: min.into(),
                max: max.into(),
            },
            format,
        )
    }
}
pub(crate) unsafe fn ui_slider_int(
    name: Ptr,
    dst: Ptr,
    min: i32,
    max: i32,
    format: Ptr,
    _flags: i32,
) -> bool {
    unsafe {
        numeric(
            name,
            4,
            dst,
            1,
            Numeric::Slider {
                min: min.into(),
                max: max.into(),
            },
            format,
        )
    }
}
pub(crate) unsafe fn ui_slider_int2(
    name: Ptr,
    dst: Ptr,
    min: i32,
    max: i32,
    format: Ptr,
    _flags: i32,
) -> bool {
    unsafe {
        numeric(
            name,
            4,
            dst,
            2,
            Numeric::Slider {
                min: min.into(),
                max: max.into(),
            },
            format,
        )
    }
}
pub(crate) unsafe fn ui_slider_int3(
    name: Ptr,
    dst: Ptr,
    min: i32,
    max: i32,
    format: Ptr,
    _flags: i32,
) -> bool {
    unsafe {
        numeric(
            name,
            4,
            dst,
            3,
            Numeric::Slider {
                min: min.into(),
                max: max.into(),
            },
            format,
        )
    }
}
pub(crate) unsafe fn ui_slider_int4(
    name: Ptr,
    dst: Ptr,
    min: i32,
    max: i32,
    format: Ptr,
    _flags: i32,
) -> bool {
    unsafe {
        numeric(
            name,
            4,
            dst,
            4,
            Numeric::Slider {
                min: min.into(),
                max: max.into(),
            },
            format,
        )
    }
}
pub(crate) unsafe fn ui_slider_scalar(
    name: Ptr,
    kind: i32,
    dst: Ptr,
    min: Ptr,
    max: Ptr,
    format: Ptr,
    _power: f32,
) -> bool {
    unsafe {
        numeric(
            name,
            kind,
            dst,
            1,
            Numeric::Slider {
                min: scalar(kind, min),
                max: scalar(kind, max),
            },
            format,
        )
    }
}
pub(crate) unsafe fn ui_slider_scalar_n(
    name: Ptr,
    kind: i32,
    dst: Ptr,
    count: i32,
    min: Ptr,
    max: Ptr,
    format: Ptr,
    _power: f32,
) -> bool {
    unsafe {
        numeric(
            name,
            kind,
            dst,
            count,
            Numeric::Slider {
                min: scalar(kind, min),
                max: scalar(kind, max),
            },
            format,
        )
    }
}
pub(crate) unsafe fn ui_small_button(label: Ptr) -> bool {
    unsafe { with(|u| u.button(&text(label), Vec2::ZERO, false, true, 0)) }
}
pub(crate) extern "C" fn ui_spacing() {
    with(|u| u.dummy(Vec2::ZERO))
}
pub(crate) fn ui_table_headers_row() {
    with(|u| u.headers())
}
pub(crate) fn ui_table_next_column() -> bool {
    with(|u| u.next_cell(None))
}
pub(crate) fn ui_table_next_row(_flags: i32, height: f32) {
    with(|u| u.next_row(height))
}
pub(crate) fn ui_table_set_bg_color(target: i32, color: u32, column: i32) {
    with(|u| u.row_color(target, color, column))
}
pub(crate) fn ui_table_set_column_index(column: i32) -> bool {
    with(|u| u.next_cell(Some(column)))
}
pub(crate) unsafe fn ui_table_setup_column(name: Ptr, flags: i32, width: f32, _id: u32) {
    unsafe { with(|u| u.setup_column(&text(name), flags, width)) }
}
pub(crate) unsafe fn ui_text_ex(begin: Ptr, end: Ptr, _flags: i32) {
    unsafe { with(|u| u.label(&range(begin, end), None, false)) }
}
pub(crate) unsafe fn ui_text_unformatted(begin: Ptr, end: Ptr) {
    unsafe { with(|u| u.label(&range(begin, end), None, false)) }
}
pub(crate) unsafe fn ui_tree_node(label: Ptr) -> bool {
    unsafe { with(|u| u.tree(u.id(text(label).as_bytes()), &text(label), 0, false, None)) }
}
pub(crate) unsafe fn ui_tree_node_ex(label: Ptr, flags: i32) -> bool {
    unsafe {
        with(|u| {
            u.tree(
                u.id(text(label).as_bytes()),
                &text(label),
                flags,
                false,
                None,
            )
        })
    }
}
pub(crate) extern "C" fn ui_tree_pop() {
    with(|u| u.tree_pop())
}
pub(crate) unsafe fn ui_tree_push(name: Ptr) {
    unsafe { with(|u| u.tree_push(u.id(text(name).as_bytes()))) }
}
pub(crate) fn ui_tree_push_address(addr: Ptr) {
    with(|u| u.tree_push(u.id(addr.addr().to_le_bytes())))
}
pub(crate) extern "C" fn ui_unindent(width: f32) {
    with(|u| u.indent(width, false))
}
pub(crate) unsafe fn ui_build(buf: Ptr) {
    unsafe { build_filter(buf) }
}
pub(crate) unsafe fn ui_pass_filter(buf: Ptr, begin: Ptr, end: Ptr) -> bool {
    unsafe { filter(buf, begin, end) }
}
pub(crate) fn ui_plot_pop_colormap(count: i32) {
    with(|u| {
        u.plot_colors
            .truncate(u.plot_colors.len().saturating_sub(count.max(0) as usize))
    })
}
pub(crate) fn ui_plot_push_colormap(color_map: i32) {
    with(|u| u.plot_colors.push(color_map))
}
