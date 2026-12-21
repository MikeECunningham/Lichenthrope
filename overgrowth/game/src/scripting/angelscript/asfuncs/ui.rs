// Copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0
//! The script ABI uses references to VM slots. Read inputs by value,
//! keep counted strings bounded, and commit edits through aliasable slots.
use super::*;
use crate::{gui::controls, math::script::operand::Arg, text::ScriptText as EngineText};
// AS_ImGui_SetNextWindowPosCenter
pub(super) extern "C" fn as_im_gui_set_next_window_pos_center(cond: i32) {
    let [width, height] = controls::display();
    controls::with(|ui| {
        ui.next.position = Some((
            lichenthrope_interface::pos2(width * 0.5, height * 0.5),
            cond,
            lichenthrope_interface::vec2(0.5, 0.5),
        ));
    });
}

// AS_ImGui_SetNextWindowContentWidth
pub(super) extern "C" fn as_im_gui_set_next_window_content_width(width: f32) {
    controls::with(|ui| ui.next.content = Some(lichenthrope_interface::vec2(width, 0.0)));
}

// AS_ImGui_GetMouseWheel
pub(super) extern "C" fn as_im_gui_get_mouse_wheel() -> f32 {
    controls::with(|ui| ui.input.wheel)
}

// AS_ImGui_PushStyleVar3
pub(super) extern "C" fn as_im_gui_push_style_var3(idx: i32, value: bool) {
    controls::ui_push_style_var_scalar(idx, u8::from(value) as f32);
}

// AS_ImGui_PushStyleVar4
pub(super) extern "C" fn as_im_gui_push_style_var4(idx: i32, value: i32) {
    controls::ui_push_style_var_scalar(idx, value as f32);
}

// AS_ImGui_GetStyleColorVec4
pub(super) extern "C" fn as_im_gui_get_style_color_vec4(idx: i32) -> view::Components<4> {
    controls::with(|u| {
        let index = (idx as usize).min(u.style.colors.len() - 1);
        view::Components(u.style.colors[index])
    })
}

// AS_ImGui_GetColorU32
pub(super) extern "C" fn as_im_gui_get_color_u32(idx: u32, alpha: f32) -> u32 {
    controls::ui_get_color_u32_style(idx as i32, alpha)
}

// AS_ImGui_GetColorU32_2
pub(super) extern "C" fn as_im_gui_get_color_u32_2(col: &[f32; 3]) -> u32 {
    let [r, g, b] = *col;
    controls::script_color([r, g, b, 1.0])
}

// AS_ImGui_GetColorU32_4
pub(super) extern "C" fn as_im_gui_get_color_u32_4(r: f32, g: f32, b: f32, alpha_mul: f32) -> u32 {
    controls::script_color([r, g, b, alpha_mul])
}

// AS_ImGui_GetDisplaySize
pub(super) extern "C" fn as_im_gui_get_display_size() -> view::Components<2> {
    view::Components(controls::display())
}

// These four script methods have a result even though the UI operations
// return unit. Keep their declarations stable for precompiled mods.
pub(super) extern "C" fn script_columns(count: i32, border: bool) -> bool {
    controls::ui_columns(count, NULL, border);
    true
}
pub(super) extern "C" fn script_columns_named(count: i32, _id: &EngineText, border: bool) -> bool {
    controls::ui_columns(count, NULL, border);
    true
}
pub(super) extern "C" fn script_next_column() -> bool {
    controls::ui_next_column();
    true
}
pub(super) extern "C" fn script_set_column_width(column_index: i32, width: f32) -> f32 {
    controls::ui_set_column_width(column_index, width);
    width
}
use draw::{Point, point, rect};
type Tint = Arg<[f32; 4]>;

// SAFETY: the VM keeps the registered TextureAssetRef alive for this
// call. TextureID validates the contained GPU ref and ensures residency
// before returning the 1-based ID, so only the ID reaches the UI.
unsafe fn texture(handle: Ptr) -> Option<u64> {
    if handle.is_null() || !unsafe { ffi::asset_ref_valid(handle) } {
        return None;
    }
    let id = unsafe { ffi::textures_im_gui_texture_id(ffi::textures_instance(), handle) };
    (!id.is_null()).then_some(id.addr() as u64)
}

pub(super) unsafe extern "C" fn as_im_gui_image(
    handle: Ptr,
    size: &Point,
    uv0: &Point,
    uv1: &Point,
    tint: &Tint,
    border: &Tint,
) {
    if let Some(id) = unsafe { texture(handle) } {
        controls::with(|u| {
            u.image(
                id,
                size.read().into(),
                rect(uv0, uv1),
                tint.read(),
                border.read(),
                None,
            )
        });
    }
}
pub(super) unsafe extern "C" fn as_im_gui_image_button(
    handle: Ptr,
    size: &Point,
    uv0: &Point,
    uv1: &Point,
    padding: i32,
    background: &Tint,
    tint: &Tint,
) -> bool {
    let Some(id) = (unsafe { texture(handle) }) else {
        return false;
    };
    controls::with(|u| {
        u.image(
            id,
            size.read().into(),
            rect(uv0, uv1),
            tint.read(),
            background.read(),
            Some(padding),
        )
    })
}

pub(super) unsafe extern "C" fn as_im_draw_list_add_image(
    handle: Ptr,
    a: &Point,
    b: &Point,
    uv0: &Point,
    uv1: &Point,
    tint: u32,
) {
    unsafe { as_im_draw_list_add_image_rounded(handle, a, b, uv0, uv1, tint, 0., 0) }
}
pub(super) unsafe extern "C" fn as_im_draw_list_add_image_quad(
    handle: Ptr,
    a: &Point,
    b: &Point,
    c: &Point,
    d: &Point,
    s: &Point,
    t: &Point,
    u: &Point,
    v: &Point,
    tint: u32,
) {
    draw::draw(|canvas, l| {
        if let Some(id) = unsafe { texture(handle) } {
            canvas.quad(
                l,
                id,
                [a, b, c, d].map(point),
                [s, t, u, v].map(point),
                tint,
            );
        }
    });
}
pub(super) unsafe extern "C" fn as_im_draw_list_add_image_rounded(
    handle: Ptr,
    a: &Point,
    b: &Point,
    uv0: &Point,
    uv1: &Point,
    tint: u32,
    radius: f32,
    _corners: i32,
) {
    draw::draw(|canvas, l| {
        if let Some(id) = unsafe { texture(handle) } {
            canvas.image(l, id, rect(a, b), rect(uv0, uv1), tint, radius);
        }
    });
}

pub(super) mod draft;
pub(super) mod draw;
pub(super) mod values;
pub(super) mod widgets;

fn label(value: &EngineText) -> std::borrow::Cow<'_, str> {
    let bytes = value.bytes();
    let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
    String::from_utf8_lossy(&bytes[..end])
}

fn select(
    name: &EngineText,
    current: &Arg<i32>,
    items: &[String],
    height: i32,
    list: bool,
) -> bool {
    let mut index = current.read();
    if !controls::with(|u| u.pick(&label(name), &mut index, items, height, list)) {
        return false;
    }
    current.assign(index);
    true
}

// The registered array<string> owns each element. Copy the labels before
// drawing so no borrowed array cells survive the operation.
pub(super) unsafe extern "C" fn script_items<const LIST: bool>(
    name: &EngineText,
    current: &Arg<i32>,
    array: Ptr,
    height: i32,
) -> bool {
    if array.is_null() {
        return false;
    }
    let count = unsafe { ffi::c_script_array_get_size(array) };
    let mut items = Vec::with_capacity(count as usize);
    for i in 0..count {
        let cell = unsafe { ffi::c_script_array_at(array, i) };
        let Some(value) = (unsafe { cell.cast::<EngineText>().as_ref() }) else {
            return false;
        };
        items.push(label(value).into_owned());
    }
    select(name, current, &items, height, LIST)
}

fn packed_items(bytes: &[u8]) -> Vec<String> {
    // The extra NUL in the original C API is optional for a counted
    // script string. Its terminator is the last readable byte.
    bytes
        .split(|&b| b == 0)
        .take_while(|s| !s.is_empty())
        .map(|s| String::from_utf8_lossy(s).into_owned())
        .collect()
}

pub(super) extern "C" fn as_im_gui_combo2(
    name: &EngineText,
    current: &Arg<i32>,
    items: &EngineText,
    height: i32,
) -> bool {
    select(name, current, &packed_items(items.bytes()), height, false)
}

#[test]
fn packed_items_stop_at_the_count_or_at_an_empty_entry() {
    assert_eq!(packed_items(b"one"), ["one"]);
    assert_eq!(packed_items(b"one\0two"), ["one", "two"]);
    assert_eq!(packed_items(b"one\0two\0\0three"), ["one", "two"]);
    assert_eq!(packed_items(b"\xff\0"), ["\u{fffd}"]);
    assert!(packed_items(b"").is_empty());
    assert!(packed_items(b"\0any").is_empty());
}

pub(super) extern "C" fn as_im_gui_color_edit_mode(mode: i32) {
    let options = match mode {
        1 => IM_GUI_COLOR_EDIT_FLAGS_HSV,
        2 => IM_GUI_COLOR_EDIT_FLAGS_HEX,
        _ => IM_GUI_COLOR_EDIT_FLAGS_RGB,
    };
    controls::ui_set_color_edit_options(options as i32);
}

// AS_ImGui_PushMenuFont
pub(super) extern "C" fn as_im_gui_push_menu_font(heading: bool) {
    ffi::im_gui_push_font(ffi::im_gui_impl_sdl_gl3_menu_font(heading));
}

// AS_ImGui_IsItemHoveredRect
pub(super) extern "C" fn as_im_gui_is_item_hovered_rect() -> bool {
    ffi::im_gui_is_item_hovered_2(IM_GUI_HOVERED_FLAGS_RECT_ONLY as i32)
}

// AS_ImGui_IsRootWindowFocused
pub(super) extern "C" fn as_im_gui_is_root_window_focused() -> bool {
    ffi::im_gui_is_window_focused_2(IM_GUI_FOCUSED_FLAGS_ROOT_WINDOW as i32)
}

// AS_ImGui_IsRootWindowOrAnyChildFocused
pub(super) extern "C" fn as_im_gui_is_root_window_or_any_child_focused() -> bool {
    ffi::im_gui_is_window_focused_2(IM_GUI_FOCUSED_FLAGS_ROOT_AND_CHILD_WINDOWS as i32)
}

// AS_ImGui_IsRootWindowOrAnyChildHovered
pub(super) extern "C" fn as_im_gui_is_root_window_or_any_child_hovered() -> bool {
    ffi::im_gui_is_window_hovered_2(IM_GUI_FOCUSED_FLAGS_ROOT_AND_CHILD_WINDOWS as i32)
}

// AS_ImGui_WantCaptureMouse
pub(super) extern "C" fn as_im_gui_want_capture_mouse() -> bool {
    controls::with(|ui| ui.state.io.want_capture_mouse)
}

// AS_ImGui_IsPosHoveringAnyWindow
pub(super) extern "C" fn as_im_gui_is_pos_hovering_any_window(_pos: Ptr) -> bool {
    static WARNING_ONCE: std::sync::Once = std::sync::Once::new();
    WARNING_ONCE.call_once(|| {
        crate::logging::Line::new(WARNING, b"as", b"economy_scripts.cpp", 4857)
            .bytes(b"Don't use IsPosHoveringAnyWindow, use WantCaptureMouse instead. Doesn't work as expected? Send in a ticket")
            .newline();
    });
    as_im_gui_want_capture_mouse()
}

// AS_ImGui_GetTime
pub(super) extern "C" fn as_im_gui_get_time() -> f32 {
    crate::timeline::watch::seconds().unwrap_or_else(|| ffi::im_gui_get_time() as f32)
}

// AS_ImGui_GetStyleColorName
pub(super) unsafe extern "C" fn as_im_gui_get_style_color_name(output: Ptr, idx: i32) -> Ptr {
    unsafe {
        ffi::init_basic_string_2(output, ffi::im_gui_get_style_color_name(idx));
        output
    }
}

// AS_ImGui_CalcTextSize
pub(super) extern "C" fn as_im_gui_calc_text_size(
    text: &EngineText,
    hide: bool,
    wrap: f32,
) -> view::Components<2> {
    let size = controls::with(|u| u.measure(&label(text), hide, wrap));
    view::Components([size.x, size.y])
}

// AS_ImGui_ColorConvertU32ToFloat4
pub(super) extern "C" fn as_im_gui_color_convert_u32_to_float4(value: u32) -> view::Components<4> {
    view::Components(lichenthrope_interface::unpack(value))
}

// AS_ImGui_IsMouseHoveringWindow
pub(super) extern "C" fn as_im_gui_is_mouse_hovering_window() -> bool {
    {
        ffi::im_gui_is_window_hovered_2(
            (IM_GUI_HOVERED_FLAGS_ALLOW_WHEN_BLOCKED_BY_POPUP as i32)
                | (IM_GUI_HOVERED_FLAGS_ALLOW_WHEN_BLOCKED_BY_ACTIVE_ITEM as i32),
        )
    }
}

// AS_ImGui_IsMouseHoveringAnyWindow
pub(super) extern "C" fn as_im_gui_is_mouse_hovering_any_window() -> bool {
    ffi::im_gui_is_window_hovered_2(IM_GUI_HOVERED_FLAGS_ANY_WINDOW as i32)
}

// AS_ImGui_GetMouseDragDelta
pub(super) extern "C" fn as_im_gui_get_mouse_drag_delta(
    button: i32,
    threshold: f32,
) -> view::Components<2> {
    let delta = controls::ui_get_mouse_drag_delta(button, threshold);
    view::Components([delta.0, delta.1])
}

// AS_ImGui_GetClipboardText
pub(super) unsafe extern "C" fn as_im_gui_get_clipboard_text(output: Ptr) -> Ptr {
    unsafe {
        ffi::init_basic_string_2(output, ffi::im_gui_get_clipboard_text());
        output
    }
}

// AS_ImGui_SetClipboardText
pub(super) unsafe extern "C" fn as_im_gui_set_clipboard_text(text: Ptr) {
    unsafe {
        ffi::im_gui_set_clipboard_text(view::characters(text).first);
    }
}

// AS_ImGui_DrawSettings
pub(super) unsafe extern "C" fn as_im_gui_draw_settings() {
    unsafe {
        ffi::draw_settings_im_gui(script_scene(), IMGST_WINDOW);
    }
}
