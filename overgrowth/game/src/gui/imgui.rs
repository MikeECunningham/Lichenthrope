//! Script calls with default argument expansion. Returned vectors are
//! written directly to caller-owned storage with the script layout.
pub(crate) mod draw;
use crate::{NULL, Ptr};
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct Vec2(pub(crate) f32, pub(crate) f32);
#[repr(C)]
pub(crate) struct Vec4(
    pub(crate) f32,
    pub(crate) f32,
    pub(crate) f32,
    pub(crate) f32,
);

fn zero() -> Ptr {
    static V: Vec2 = Vec2(0., 0.);
    (&raw const V).cast_mut().cast()
}
fn clear() -> Ptr {
    static V: [f32; 4] = [0.; 4];
    (&raw const V).cast_mut().cast()
}
fn white() -> Ptr {
    static V: [f32; 4] = [1.; 4];
    (&raw const V).cast_mut().cast()
}
fn fmt3() -> Ptr {
    c"%.3f".as_ptr().cast_mut().cast()
}
fn decimal() -> Ptr {
    c"%d".as_ptr().cast_mut().cast()
}
mod native {
    pub(super) use crate::gui::controls::ui_begin as begin;
    pub(super) use crate::gui::controls::ui_begin_child as begin_child;
    pub(super) use crate::gui::controls::ui_begin_child_id as begin_child_2;
    pub(super) use crate::gui::controls::ui_begin_disabled as begin_disabled;
    pub(super) use crate::gui::controls::ui_begin_list_box as begin_list_box;
    pub(super) use crate::gui::controls::ui_begin_menu as begin_menu;
    pub(super) use crate::gui::controls::ui_begin_popup as begin_popup;
    pub(super) use crate::gui::controls::ui_begin_table as begin_table;
    pub(super) use crate::gui::controls::ui_button as button;
    pub(super) use crate::gui::controls::ui_calc_text_size as calc_text_size;
    pub(super) use crate::gui::controls::ui_capture_keyboard_from_app as capture_keyboard_from_app;
    pub(super) use crate::gui::controls::ui_capture_mouse_from_app as capture_mouse_from_app;
    pub(super) use crate::gui::controls::ui_color_button as color_button;
    pub(super) use crate::gui::controls::ui_color_edit3 as color_edit3;
    pub(super) use crate::gui::controls::ui_columns as columns;
    pub(super) use crate::gui::controls::ui_combo as combo_2;
    pub(super) use crate::gui::controls::ui_combo_packed as combo;
    pub(super) use crate::gui::controls::ui_drag_float as drag_float;
    pub(super) use crate::gui::controls::ui_drag_float3 as drag_float3;
    pub(super) use crate::gui::controls::ui_drag_int as drag_int;
    pub(super) use crate::gui::controls::ui_get_content_region_avail as get_content_region_avail;
    pub(super) use crate::gui::controls::ui_get_cursor_pos_x as get_cursor_pos_x;
    pub(super) use crate::gui::controls::ui_get_tree_node_to_label_spacing as get_tree_node_to_label_spacing;
    pub(super) use crate::gui::controls::ui_get_window_content_region_max as get_window_content_region_max;
    pub(super) use crate::gui::controls::ui_get_window_content_region_min as get_window_content_region_min;
    pub(super) use crate::gui::controls::ui_image as image;
    pub(super) use crate::gui::controls::ui_input_int as input_int;
    pub(super) use crate::gui::controls::ui_input_text as input_text;
    pub(super) use crate::gui::controls::ui_input_text_multiline as input_text_multiline;
    pub(super) use crate::gui::controls::ui_is_item_clicked as is_item_clicked;
    pub(super) use crate::gui::controls::ui_is_item_hovered as is_item_hovered;
    pub(super) use crate::gui::controls::ui_is_key_pressed as is_key_pressed;
    pub(super) use crate::gui::controls::ui_is_mouse_clicked as is_mouse_clicked;
    pub(super) use crate::gui::controls::ui_is_mouse_hovering_rect as is_mouse_hovering_rect;
    pub(super) use crate::gui::controls::ui_is_window_focused as is_window_focused;
    pub(super) use crate::gui::controls::ui_is_window_hovered as is_window_hovered;
    pub(super) use crate::gui::controls::ui_menu_item as menu_item_2;
    pub(super) use crate::gui::controls::ui_menu_item_value as menu_item;
    pub(super) use crate::gui::controls::ui_open_popup as open_popup;
    pub(super) use crate::gui::controls::ui_plot_histogram as plot_histogram_2;
    pub(super) use crate::gui::controls::ui_pop_style_color as pop_style_color;
    pub(super) use crate::gui::controls::ui_pop_style_var as pop_style_var;
    pub(super) use crate::gui::controls::ui_push_allow_keyboard_focus as push_allow_keyboard_focus;
    pub(super) use crate::gui::controls::ui_push_button_repeat as push_button_repeat;
    pub(super) use crate::gui::controls::ui_push_item_flag as push_item_flag;
    pub(super) use crate::gui::controls::ui_push_text_wrap_pos as push_text_wrap_pos;
    pub(super) use crate::gui::controls::ui_same_line as same_line;
    pub(super) use crate::gui::controls::ui_selectable_value as selectable;
    pub(super) use crate::gui::controls::ui_set_cursor_pos_x as set_cursor_pos_x;
    pub(super) use crate::gui::controls::ui_set_keyboard_focus_here as set_keyboard_focus_here;
    pub(super) use crate::gui::controls::ui_set_next_item_open as set_next_item_open;
    pub(super) use crate::gui::controls::ui_set_next_window_collapsed as set_next_window_collapsed;
    pub(super) use crate::gui::controls::ui_set_next_window_pos as set_next_window_pos;
    pub(super) use crate::gui::controls::ui_set_next_window_size as set_next_window_size;
    pub(super) use crate::gui::controls::ui_set_next_window_size_constraints as set_next_window_size_constraints;
    pub(super) use crate::gui::controls::ui_set_scroll_here_y as set_scroll_here_y;
    pub(super) use crate::gui::controls::ui_set_window_collapsed as set_window_collapsed;
    pub(super) use crate::gui::controls::ui_slider_float as slider_float;
    pub(super) use crate::gui::controls::ui_slider_int as slider_int;
    pub(super) use crate::gui::controls::ui_table_next_row as table_next_row;
    pub(super) use crate::gui::controls::ui_table_set_bg_color as table_set_bg_color;
    pub(super) use crate::gui::controls::ui_table_setup_column as table_setup_column;
    pub(super) use crate::gui::controls::ui_text_ex as text_ex;
    pub(super) use crate::gui::controls::ui_text_unformatted as text_unformatted;
    pub(super) use crate::gui::controls::ui_tree_node_ex as tree_node_ex;
}
pub(crate) unsafe extern "C" fn begin(a0: Ptr, a1: Ptr) -> bool {
    unsafe { native::begin(a0, a1, 0) }
}
pub(crate) unsafe extern "C" fn begin_child(a0: Ptr, a1: Ptr, a2: bool, a3: i32) -> bool {
    unsafe { native::begin_child(a0, a1, a2, a3) }
}
pub(crate) unsafe extern "C" fn begin_child_2(a0: Ptr, a1: Ptr) -> bool {
    unsafe { native::begin_child(a0, a1, false, 0) }
}
pub(crate) unsafe extern "C" fn begin_child_3(a0: Ptr) -> bool {
    unsafe { native::begin_child(a0, zero(), false, 0) }
}
pub(crate) unsafe extern "C" fn begin_child_4(a0: u32, a1: Ptr, a2: bool, a3: i32) -> bool {
    unsafe { native::begin_child_2(a0, a1, a2, a3) }
}
pub(crate) extern "C" fn begin_disabled(a0: bool) {
    native::begin_disabled(a0)
}
pub(crate) unsafe extern "C" fn begin_list_box(a0: Ptr) -> bool {
    unsafe { native::begin_list_box(a0, zero()) }
}
pub(crate) unsafe extern "C" fn begin_menu(a0: Ptr) -> bool {
    unsafe { native::begin_menu(a0, true) }
}
pub(crate) unsafe extern "C" fn begin_menu_2(a0: Ptr, a1: bool) -> bool {
    unsafe { native::begin_menu(a0, a1) }
}
pub(crate) unsafe extern "C" fn begin_popup(a0: Ptr) -> bool {
    unsafe { native::begin_popup(a0, 0) }
}
pub(crate) unsafe extern "C" fn begin_table(a0: Ptr, a1: i32, a2: i32, a3: Ptr) -> bool {
    unsafe { native::begin_table(a0, a1, a2, a3, 0.) }
}
pub(crate) unsafe extern "C" fn begin_table_2(a0: Ptr, a1: i32, a2: i32) -> bool {
    unsafe { native::begin_table(a0, a1, a2, zero(), 0.) }
}
pub(crate) unsafe extern "C" fn button(a0: Ptr) -> bool {
    unsafe { native::button(a0, zero()) }
}
pub(crate) unsafe extern "C" fn calc_text_size(dst: Ptr, a0: Ptr) {
    unsafe {
        dst.cast::<Vec2>()
            .write_unaligned(native::calc_text_size(a0, NULL, false, -1.))
    }
}
pub(crate) unsafe extern "C" fn capture_keyboard_from_app() {
    native::capture_keyboard_from_app(true)
}
pub(crate) extern "C" fn capture_keyboard_from_app_2(a0: bool) {
    native::capture_keyboard_from_app(a0)
}
pub(crate) unsafe extern "C" fn capture_mouse_from_app() {
    native::capture_mouse_from_app(true)
}
pub(crate) extern "C" fn capture_mouse_from_app_2(a0: bool) {
    native::capture_mouse_from_app(a0)
}
pub(crate) unsafe extern "C" fn color_button(a0: Ptr, a1: Ptr, a2: i32) -> bool {
    unsafe { native::color_button(a0, a1, a2, Vec2(0., 0.)) }
}
pub(crate) unsafe extern "C" fn color_edit3(a0: Ptr, a1: Ptr) -> bool {
    unsafe { color_edit3_with_flags(a0, a1, 0) }
}
pub(crate) unsafe extern "C" fn color_edit3_with_flags(a0: Ptr, a1: Ptr, flags: i32) -> bool {
    unsafe { native::color_edit3(a0, a1, flags) }
}
pub(crate) unsafe extern "C" fn columns(a0: i32) {
    native::columns(a0, NULL, true)
}
pub(crate) unsafe extern "C" fn combo(a0: Ptr, a1: Ptr, a2: Ptr) -> bool {
    unsafe { native::combo(a0, a1, a2, -1) }
}
pub(crate) unsafe extern "C" fn combo_2(a0: Ptr, a1: Ptr, a2: Ptr, a3: i32) -> bool {
    unsafe { native::combo_2(a0, a1, a2, a3, -1) }
}
pub(crate) unsafe extern "C" fn drag_float(a0: Ptr, a1: Ptr, a2: f32, a3: f32, a4: f32) -> bool {
    unsafe { native::drag_float(a0, a1, a2, a3, a4, fmt3(), 0) }
}
pub(crate) unsafe extern "C" fn drag_float3(a0: Ptr, a1: Ptr, a2: f32) -> bool {
    unsafe { native::drag_float3(a0, a1, a2, 0., 0., fmt3(), 0) }
}
pub(crate) unsafe extern "C" fn drag_float3_2(
    a0: Ptr,
    a1: Ptr,
    a2: f32,
    a3: f32,
    a4: f32,
    a5: Ptr,
) -> bool {
    unsafe { native::drag_float3(a0, a1, a2, a3, a4, a5, 0) }
}
pub(crate) unsafe extern "C" fn drag_float3_3(a0: Ptr, a1: Ptr, a2: f32, a3: f32, a4: f32) -> bool {
    unsafe { native::drag_float3(a0, a1, a2, a3, a4, fmt3(), 0) }
}
pub(crate) unsafe extern "C" fn drag_float_2(a0: Ptr, a1: Ptr, a2: f32) -> bool {
    unsafe { native::drag_float(a0, a1, a2, 0., 0., fmt3(), 0) }
}
pub(crate) unsafe extern "C" fn drag_float_3(a0: Ptr, a1: Ptr) -> bool {
    unsafe { native::drag_float(a0, a1, 1., 0., 0., fmt3(), 0) }
}
pub(crate) unsafe extern "C" fn drag_int(a0: Ptr, a1: Ptr, a2: f32, a3: i32, a4: i32) -> bool {
    unsafe { native::drag_int(a0, a1, a2, a3, a4, decimal(), 0) }
}
pub(crate) extern "C" fn get_content_region_avail_width() -> f32 {
    native::get_content_region_avail().0
}
pub(crate) extern "C" fn get_window_content_region_width() -> f32 {
    native::get_window_content_region_max().0 - native::get_window_content_region_min().0
}
pub(crate) unsafe extern "C" fn image(a0: Ptr, a1: Ptr, a2: Ptr, a3: Ptr) {
    unsafe { native::image(a0, a1, a2, a3, white(), clear()) }
}
pub(crate) unsafe extern "C" fn input_int(a0: Ptr, a1: Ptr) -> bool {
    unsafe { native::input_int(a0, a1, 1, 100, 0) }
}
pub(crate) unsafe extern "C" fn input_int_2(a0: Ptr, a1: Ptr, a2: i32) -> bool {
    unsafe { native::input_int(a0, a1, a2, 100, 0) }
}
pub(crate) unsafe extern "C" fn input_text(a0: Ptr, a1: Ptr, a2: u64) -> bool {
    unsafe { native::input_text(a0, a1, a2, 0, NULL, NULL) }
}
pub(crate) unsafe extern "C" fn input_text_2(a0: Ptr, a1: Ptr, a2: u64, a3: i32) -> bool {
    unsafe { native::input_text(a0, a1, a2, a3, NULL, NULL) }
}
pub(crate) unsafe extern "C" fn input_text_multiline(a0: Ptr, a1: Ptr, a2: u64) -> bool {
    unsafe { native::input_text_multiline(a0, a1, a2, zero(), 0, NULL, NULL) }
}
pub(crate) unsafe extern "C" fn is_item_clicked() -> bool {
    native::is_item_clicked(0)
}
pub(crate) extern "C" fn is_item_hovered() -> bool {
    native::is_item_hovered(0)
}
pub(crate) unsafe extern "C" fn is_key_pressed(a0: i32) -> bool {
    native::is_key_pressed(a0, true)
}
pub(crate) extern "C" fn is_key_pressed_2(a0: i32, a1: bool) -> bool {
    native::is_key_pressed(a0, a1)
}
pub(crate) unsafe extern "C" fn is_mouse_clicked(a0: i32) -> bool {
    native::is_mouse_clicked(a0, false)
}
pub(crate) extern "C" fn is_mouse_clicked_2(a0: i32, a1: bool) -> bool {
    native::is_mouse_clicked(a0, a1)
}
pub(crate) unsafe extern "C" fn is_mouse_hovering_rect(a0: Ptr, a1: Ptr, a2: bool) -> bool {
    unsafe { native::is_mouse_hovering_rect(a0, a1, a2) }
}
pub(crate) extern "C" fn is_window_focused() -> bool {
    native::is_window_focused(0)
}
pub(crate) extern "C" fn is_window_hovered() -> bool {
    native::is_window_hovered(0)
}
pub(crate) unsafe extern "C" fn menu_item(a0: Ptr, a1: Ptr) -> bool {
    unsafe { native::menu_item(a0, a1, false, true) }
}
pub(crate) unsafe extern "C" fn menu_item_2(a0: Ptr, a1: Ptr, a2: Ptr) -> bool {
    unsafe { native::menu_item_2(a0, a1, a2, true) }
}
pub(crate) unsafe extern "C" fn menu_item_3(a0: Ptr) -> bool {
    unsafe { native::menu_item(a0, NULL, false, true) }
}
pub(crate) unsafe extern "C" fn menu_item_4(a0: Ptr, a1: Ptr, a2: bool, a3: bool) -> bool {
    unsafe { native::menu_item(a0, a1, a2, a3) }
}
pub(crate) unsafe extern "C" fn open_popup(a0: Ptr) {
    unsafe { native::open_popup(a0, 0) }
}
pub(crate) unsafe extern "C" fn plot_histogram_2(
    a0: Ptr,
    a1: Ptr,
    a2: Ptr,
    a3: i32,
    a4: i32,
    a5: Ptr,
    a6: f32,
    a7: f32,
    a8: Ptr,
) {
    unsafe {
        native::plot_histogram_2(
            a0,
            a1,
            a2,
            a3,
            a4,
            a5,
            a6,
            a7,
            a8.cast::<Vec2>().read_unaligned(),
        )
    }
}
pub(crate) unsafe extern "C" fn pop_style_color() {
    native::pop_style_color(1)
}
pub(crate) unsafe extern "C" fn pop_style_var() {
    native::pop_style_var(1)
}
pub(crate) extern "C" fn push_allow_keyboard_focus(a0: bool) {
    native::push_allow_keyboard_focus(a0)
}
pub(crate) extern "C" fn push_button_repeat(a0: bool) {
    native::push_button_repeat(a0)
}
pub(crate) unsafe extern "C" fn push_item_flag(a0: i32, a1: bool) {
    native::push_item_flag(a0, a1)
}
pub(crate) unsafe extern "C" fn push_text_wrap_pos() {
    native::push_text_wrap_pos(0.)
}
pub(crate) unsafe extern "C" fn same_line() {
    native::same_line(0.0, -1.0)
}
pub(crate) unsafe extern "C" fn selectable(a0: Ptr, a1: bool) -> bool {
    unsafe { native::selectable(a0, a1, 0, zero()) }
}
pub(crate) unsafe extern "C" fn selectable_2(a0: Ptr) -> bool {
    unsafe { native::selectable(a0, false, 0, zero()) }
}
pub(crate) unsafe extern "C" fn selectable_3(a0: Ptr, a1: bool, a2: i32) -> bool {
    unsafe { native::selectable(a0, a1, a2, zero()) }
}
pub(crate) unsafe extern "C" fn set_keyboard_focus_here() {
    native::set_keyboard_focus_here(0)
}
pub(crate) unsafe extern "C" fn set_next_item_open(a0: bool) {
    native::set_next_item_open(a0, 0)
}
pub(crate) extern "C" fn set_next_tree_node_open(a0: bool, a1: i32) {
    native::set_next_item_open(a0, a1)
}
pub(crate) extern "C" fn set_next_window_collapsed(a0: bool, a1: i32) {
    native::set_next_window_collapsed(a0, a1)
}
pub(crate) unsafe extern "C" fn set_next_window_pos(a0: Ptr, a1: i32) {
    unsafe { native::set_next_window_pos(a0, a1, zero()) }
}
pub(crate) unsafe extern "C" fn set_next_window_pos_2(a0: Ptr) {
    unsafe { native::set_next_window_pos(a0, 0, zero()) }
}
pub(crate) unsafe extern "C" fn set_next_window_size(a0: Ptr) {
    unsafe { native::set_next_window_size(a0, 0) }
}
pub(crate) unsafe extern "C" fn set_next_window_size_constraints(a0: Ptr, a1: Ptr) {
    unsafe { native::set_next_window_size_constraints(a0, a1, NULL, NULL) }
}
pub(crate) unsafe extern "C" fn set_next_window_size_constraints_2(a0: Ptr, a1: Ptr, a2: Ptr) {
    unsafe { native::set_next_window_size_constraints(a0, a1, a2, NULL) }
}
pub(crate) unsafe extern "C" fn set_scroll_here_y() {
    native::set_scroll_here_y(0.5)
}
pub(crate) extern "C" fn set_window_collapsed(a0: bool, a1: i32) {
    native::set_window_collapsed(a0, a1)
}
pub(crate) unsafe extern "C" fn slider_float(a0: Ptr, a1: Ptr, a2: f32, a3: f32) -> bool {
    unsafe { native::slider_float(a0, a1, a2, a3, fmt3(), 0) }
}
pub(crate) unsafe extern "C" fn slider_float_2(
    a0: Ptr,
    a1: Ptr,
    a2: f32,
    a3: f32,
    a4: Ptr,
) -> bool {
    unsafe { native::slider_float(a0, a1, a2, a3, a4, 0) }
}
pub(crate) unsafe extern "C" fn slider_int(a0: Ptr, a1: Ptr, a2: i32, a3: i32, a4: Ptr) -> bool {
    unsafe { native::slider_int(a0, a1, a2, a3, a4, 0) }
}
pub(crate) unsafe extern "C" fn slider_int_2(a0: Ptr, a1: Ptr, a2: i32, a3: i32) -> bool {
    unsafe { native::slider_int(a0, a1, a2, a3, decimal(), 0) }
}
pub(crate) unsafe extern "C" fn table_next_row() {
    native::table_next_row(0, 0.)
}
pub(crate) unsafe extern "C" fn table_set_bg_color(a0: i32, a1: u32) {
    native::table_set_bg_color(a0, a1, -1)
}
pub(crate) unsafe extern "C" fn table_setup_column(a0: Ptr, a1: i32) {
    unsafe { native::table_setup_column(a0, a1, 0., 0) }
}
pub(crate) unsafe extern "C" fn table_setup_column_2(a0: Ptr, a1: i32, a2: f32) {
    unsafe { native::table_setup_column(a0, a1, a2, 0) }
}
pub(crate) unsafe extern "C" fn text_ex(a0: Ptr) {
    unsafe { native::text_ex(a0, NULL, 0) }
}
pub(crate) unsafe extern "C" fn text_unformatted(a0: Ptr) {
    unsafe { native::text_unformatted(a0, NULL) }
}
pub(crate) extern "C" fn tree_advance_to_label_pos() {
    {
        native::set_cursor_pos_x(
            native::get_cursor_pos_x() + native::get_tree_node_to_label_spacing(),
        )
    }
}
pub(crate) unsafe extern "C" fn tree_node_ex(a0: Ptr) -> bool {
    unsafe { native::tree_node_ex(a0, 0) }
}

pub(crate) unsafe fn plot_history(label: Ptr, data: &[f32; 256], start: usize, min: f32, max: f32) {
    use crate::gui::controls::ui_plot_lines as plot;
    unsafe {
        plot(
            label,
            data.as_ptr(),
            256,
            start as i32,
            crate::c_text(c""),
            min,
            max,
            Vec2(300., 200.),
            4,
        )
    }
}
