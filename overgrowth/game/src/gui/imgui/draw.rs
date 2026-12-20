//! Immediate drawing and window views exposed to scripts.
use super::{NULL, Ptr, Vec2};
use crate::gui::controls::{layer, with};

mod api {
    pub(super) use crate::gui::controls::ui_add_font_default as default_font;
    pub(super) use crate::gui::controls::ui_add_font_from_file_ttf as font;
    pub(super) use crate::gui::controls::ui_add_image as image;
    pub(super) use crate::gui::controls::ui_add_image_quad as quad;
    pub(super) use crate::gui::controls::ui_add_line as line;
    pub(super) use crate::gui::controls::ui_add_rect_filled as fill;
    pub(super) use crate::gui::controls::ui_add_text as text;
    pub(super) use crate::gui::controls::ui_add_text_default as label;
    pub(super) use crate::gui::controls::ui_calc_text_size_a as measure;
    pub(super) use crate::gui::controls::ui_pass_filter as pass;
    pub(super) use crate::gui::controls::ui_plot_pop_colormap as pop;
    pub(super) use crate::gui::controls::ui_push_clip_rect as clip;
}
#[inline]
unsafe fn point(p: Ptr) -> Vec2 {
    unsafe { p.cast::<Vec2>().read_unaligned() }
}

pub(crate) unsafe extern "C" fn measure(
    dst: Ptr,
    font: Ptr,
    size: f32,
    max: f32,
    wrap: f32,
    text: Ptr,
) {
    unsafe {
        dst.cast::<Vec2>()
            .write_unaligned(api::measure(font, size, max, wrap, text, NULL, NULL))
    }
}
pub(crate) unsafe extern "C" fn fill(list: Ptr, min: Ptr, max: Ptr, color: u32) {
    unsafe { api::fill(list, min, max, color, 0., 0) }
}
pub(crate) unsafe extern "C" fn rounded(list: Ptr, min: Ptr, max: Ptr, color: u32, rounding: f32) {
    unsafe { api::fill(list, min, max, color, rounding, 0) }
}
pub(crate) unsafe extern "C" fn label(list: Ptr, pos: Ptr, color: u32, text: Ptr) {
    unsafe { api::label(list, pos, color, text, NULL) }
}
pub(crate) unsafe extern "C" fn clip(list: Ptr, min: Ptr, max: Ptr, intersect: bool) {
    unsafe { api::clip(list, point(min), point(max), intersect) }
}
pub(crate) unsafe extern "C" fn wrapped(
    list: Ptr,
    font: Ptr,
    size: f32,
    pos: Ptr,
    color: u32,
    text: Ptr,
    end: Ptr,
    wrap: f32,
) {
    unsafe { api::text(list, font, size, pos, color, text, end, wrap, NULL) }
}
pub(crate) unsafe extern "C" fn text(
    list: Ptr,
    font: Ptr,
    size: f32,
    pos: Ptr,
    color: u32,
    text: Ptr,
) {
    unsafe { api::text(list, font, size, pos, color, text, NULL, 0., NULL) }
}
pub(crate) unsafe extern "C" fn release_filter(filter: Ptr) {
    crate::gui::controls::release_filter(filter)
}
pub(crate) unsafe extern "C" fn filtering(filter: Ptr) -> bool {
    !filter.is_null() && unsafe { filter.read() != 0 }
}
pub(crate) unsafe extern "C" fn pass(filter: Ptr, text: Ptr) -> bool {
    unsafe { api::pass(filter, text, NULL) }
}
pub(crate) unsafe extern "C" fn pop_colormap() {
    api::pop(1)
}

pub(crate) unsafe extern "C" fn default_font(atlas: Ptr) -> Ptr {
    api::default_font(atlas, NULL)
}
pub(crate) unsafe extern "C" fn font(atlas: Ptr, file: Ptr, size: f32) -> Ptr {
    unsafe { api::font(atlas, file, size, NULL, NULL) }
}
pub(crate) unsafe extern "C" fn quad(
    list: Ptr,
    image: Ptr,
    a: Ptr,
    b: Ptr,
    c: Ptr,
    d: Ptr,
    ta: Ptr,
    tb: Ptr,
    tc: Ptr,
    td: Ptr,
) {
    unsafe { api::quad(list, image, a, b, c, d, ta, tb, tc, td, u32::MAX) }
}
pub(crate) unsafe extern "C" fn image(list: Ptr, image: Ptr, a: Ptr, b: Ptr, ta: Ptr, tb: Ptr) {
    unsafe { api::image(list, image, a, b, ta, tb, u32::MAX) }
}
pub(crate) unsafe extern "C" fn line(list: Ptr, a: Ptr, b: Ptr, color: u32) {
    unsafe { api::line(list, a, b, color, 1.) }
}

pub(crate) unsafe extern "C" fn swap(a: Ptr, b: Ptr) {
    unsafe {
        let tmp = point(a);
        a.cast::<Vec2>().write_unaligned(point(b));
        b.cast::<Vec2>().write_unaligned(tmp);
    }
}

pub(crate) fn clear_path(list: Ptr) {
    with(|u| u.canvas.path(layer(list)).clear())
}
pub(crate) unsafe fn path_line(list: Ptr, value: Ptr) {
    let p = unsafe { crate::gui::controls::point(value) };
    with(|u| u.canvas.path(layer(list)).push(p))
}
pub(crate) unsafe fn path_merge(list: Ptr, value: Ptr) {
    let p = unsafe { crate::gui::controls::point(value) };
    with(|u| {
        let path = u.canvas.path(layer(list));
        if path.last() != Some(&p) {
            path.push(p);
        }
    })
}
pub(crate) fn path_fill(list: Ptr, color: u32) {
    with(|u| {
        let path = std::mem::take(u.canvas.path(layer(list)));
        u.canvas.fill(layer(list), path, color)
    })
}
pub(crate) fn path_stroke(list: Ptr, color: u32, flags: i32, weight: f32) {
    with(|u| {
        let path = std::mem::take(u.canvas.path(layer(list)));
        u.canvas
            .line(layer(list), path, flags & 1 != 0, color, weight)
    })
}
