// SPDX-License-Identifier: Apache-2.0
//! Transient script views and conversions at the UI boundary. A single main
//! thread owns the interactive context. Rendering borrows owned vertex data,
//! never driver or editor pointers retained from an earlier frame.
//!
//! Safety: all script strings point at live terminated storage or the given
//! half-open range. Input arrays and scalar destinations are sized by their
//! registration in the interpreter. Raw text and vectors are copied here.
use super::imgui::{Vec2 as Pair, Vec4};
use crate::{NULL, Ptr, utility::desktop};
use lichenthrope_interface::{self as ui, Interface, Numeric, Pos2, Rect, Vec2, pos2, vec2};
use std::{borrow::Cow, cell::RefCell, ffi::CStr};
use ui::egui::ecolor;
mod script;
pub(crate) use script::*;
mod data;
use data::*;

thread_local! {
    static VIEW:RefCell<Option<Box<Interface>>>=const{RefCell::new(None)};
}
pub(crate) fn with<R>(f: impl FnOnce(&mut Interface) -> R) -> R {
    VIEW.with_borrow_mut(|slot| f(slot.get_or_insert_with(Box::default)))
}
pub(crate) fn active() -> bool {
    VIEW.with_borrow(|slot| slot.as_ref().is_some_and(|ui| ui.state.within_frame_scope))
}
pub(crate) fn layer(p: Ptr) -> u32 {
    p.addr() as u32
}
fn handle(h: usize) -> Ptr {
    std::ptr::without_provenance_mut(h)
}
fn frame() {
    with(|u| {
        u.new_frame(|| {
            lichenthrope_platform::window::with(|d| d.clipboard()?.get_text().ok())
                .unwrap_or_default()
        })
    })
}
fn render() {
    with(|u| {
        u.end_frame();
        if let Some(text) = u.canvas.frame.clipboard.take() {
            lichenthrope_platform::window::with(|d| {
                if let Some(c) = d.clipboard() {
                    let _ = c.set_text(text);
                }
            });
        }
    });
}
pub(crate) fn submit(f: impl FnOnce(&mut ui::Frame)) {
    with(|u| f(&mut u.canvas.frame))
}
unsafe fn face(file: Ptr, size: f32) -> Ptr {
    use lichenthrope_storage::OsStrExt;
    let bytes = unsafe { CStr::from_ptr(file.cast()) }.to_bytes();
    let path = std::ffi::OsStr::from_bytes(bytes);
    let Ok(data) = std::fs::read(path) else {
        return NULL;
    };
    let Ok(face) = ttf_parser::Face::parse(&data, 0) else {
        return NULL;
    };
    // Menu scripts use total line height. FontId takes the em size.
    // Derive the conversion from this face so modded fonts align as well.
    let height = f32::from(face.ascender()) - f32::from(face.descender());
    let size = if height > 0. {
        size * f32::from(face.units_per_em()) / height
    } else {
        size
    };
    handle(with(|u| u.canvas.register(data, size)))
}
impl From<Pos2> for Pair {
    fn from(v: Pos2) -> Self {
        Self(v.x, v.y)
    }
}
impl From<Vec2> for Pair {
    fn from(v: Vec2) -> Self {
        Self(v.x, v.y)
    }
}
impl Pair {
    fn pos(self) -> Pos2 {
        pos2(self.0, self.1)
    }
    fn vec(self) -> Vec2 {
        vec2(self.0, self.1)
    }
}
impl From<[f32; 4]> for Vec4 {
    fn from(v: [f32; 4]) -> Self {
        Self(v[0], v[1], v[2], v[3])
    }
}

pub(super) unsafe fn point(p: Ptr) -> Pos2 {
    unsafe { pair(p).pos() }
}
unsafe fn pair(p: Ptr) -> Pair {
    if p.is_null() {
        Pair(0., 0.)
    } else {
        unsafe { p.cast::<Pair>().read_unaligned() }
    }
}
unsafe fn v(p: Ptr) -> Vec2 {
    unsafe { pair(p).vec() }
}
pub(crate) unsafe fn rgba(p: Ptr) -> [f32; 4] {
    if p.is_null() {
        [1.; 4]
    } else {
        unsafe { p.cast::<[f32; 4]>().read_unaligned() }
    }
}
unsafe fn rect(a: Ptr, b: Ptr) -> Rect {
    unsafe { Rect::from_min_max(point(a), point(b)) }
}
unsafe fn points(p: Ptr, n: i32) -> Vec<Pos2> {
    if p.is_null() || n <= 0 {
        return vec![];
    }
    (0..n as usize)
        .map(|i| unsafe { point(p.add(i * 8)) })
        .collect()
}
pub(crate) unsafe fn text<'a>(p: Ptr) -> Cow<'a, str> {
    unsafe { range(p, NULL) }
}
unsafe fn range<'a>(p: Ptr, end: Ptr) -> Cow<'a, str> {
    if p.is_null() {
        return Cow::Borrowed("");
    }
    let bytes = if end.is_null() {
        unsafe { CStr::from_ptr(p.cast()).to_bytes() }
    } else {
        unsafe { std::slice::from_raw_parts(p, end.addr().saturating_sub(p.addr())) }
    };
    String::from_utf8_lossy(bytes)
}
unsafe fn optional<'a>(p: Ptr) -> Option<Cow<'a, str>> {
    (!p.is_null()).then(|| unsafe { text(p) })
}
unsafe fn set_boolean(out: Ptr, change: impl FnOnce(bool) -> bool) -> bool {
    let Some(val) = (unsafe { out.cast::<bool>().as_mut() }) else {
        return false;
    };
    if change(*val) {
        *val = !*val;
        true
    } else {
        false
    }
}
unsafe fn font_size(
    font: Ptr,
    size: f32,
    max: f32,
    wrap: f32,
    p: Ptr,
    end: Ptr,
    rest: Ptr,
) -> Pair {
    let source = unsafe { range(p, end) };
    let n = with(|u| {
        let f = u.canvas.font(font.addr(), size);
        let size = u.canvas.text_size(&source, f.clone(), wrap);
        if max > 0. && size.x > max {
            let mut used = 0;
            let mut result = vec2(0., size.y);
            for (off, c) in source.char_indices() {
                let end = off + c.len_utf8();
                let next = u.canvas.text_size(&source[..end], f.clone(), wrap);
                if next.x > max {
                    break;
                }
                result = next;
                used = end;
            }
            (result, used)
        } else {
            (size, source.len())
        }
    });
    if !rest.is_null() {
        unsafe {
            rest.cast::<Ptr>().write_unaligned(p.wrapping_add(n.1));
        }
    }
    n.0.into()
}
unsafe fn paint_text(
    list: Ptr,
    font: Ptr,
    size: f32,
    pos: Ptr,
    col: u32,
    p: Ptr,
    end: Ptr,
    wrap: f32,
    clip: Ptr,
) {
    let text = unsafe { range(p, end) };
    let clip = (!clip.is_null()).then(|| unsafe { rect(clip, clip.add(8)) });
    let at = unsafe { point(pos) };
    with(|u| {
        let face = if font.is_null() {
            if size > 0. {
                u.canvas.font(u.font_handle(), size)
            } else {
                u.font()
            }
        } else {
            u.canvas.font(font.addr(), size)
        };
        u.canvas
            .text(layer(list), at, face, ui::color(col), &text, wrap, clip);
    });
}
// Search boxes are script-owned NUL-terminated strings. Cache the parsed
// terms until an edit, keyed by the lifetime of the script object.
#[derive(Default)]
struct Search {
    include: Vec<String>,
    exclude: Vec<String>,
}
thread_local! {
    static SEARCHES:RefCell<std::collections::HashMap<usize,Search>>=RefCell::default();
}
pub(crate) fn release_filter(p: Ptr) {
    // Editor globals may be released by an atexit handler after all
    // thread locals (including the parsed search strings) have gone.
    let _ = SEARCHES.try_with(|all| {
        all.borrow_mut().remove(&p.addr());
    });
}
unsafe fn build_filter(p: Ptr) {
    let mut next = Search::default();
    let source = unsafe { text(p) }.to_lowercase();
    for key in source.split(',').map(str::trim).filter(|s| !s.is_empty()) {
        if let Some(term) = key.strip_prefix('-') {
            next.exclude.push(term.into());
        } else {
            next.include.push(key.into());
        }
    }
    SEARCHES.with_borrow_mut(|all| {
        all.insert(p.addr(), next);
    });
}
unsafe fn filter(buf: Ptr, p: Ptr, end: Ptr) -> bool {
    let line = unsafe { range(p, end) }.to_lowercase();
    if !SEARCHES.with_borrow(|m| m.contains_key(&buf.addr())) {
        unsafe { build_filter(buf) }
    }
    SEARCHES.with_borrow(|all| {
        let f = &all[&buf.addr()];
        !f.exclude.iter().any(|s| line.contains(s))
            && (f.include.is_empty() || f.include.iter().any(|s| line.contains(s)))
    })
}
unsafe fn toggle_bits(name: Ptr, slot: Ptr, bits: u32) -> bool {
    if slot.is_null() {
        return false;
    }
    let value = unsafe { slot.cast::<u32>().read_unaligned() };
    let checked = value & bits == bits;
    if !with(|u| u.check(&unsafe { text(name) }, checked, false)) {
        return false;
    }
    unsafe {
        slot.cast::<u32>()
            .write_unaligned(if checked { value & !bits } else { value | bits });
    }
    true
}
unsafe fn radio(name: Ptr, slot: Ptr, value: i32) -> bool {
    if slot.is_null() {
        return false;
    }
    let checked = unsafe { slot.cast::<i32>().read_unaligned() } == value;
    if !with(|u| u.check(&unsafe { text(name) }, checked, true)) {
        return false;
    }
    unsafe { slot.cast::<i32>().write_unaligned(value) }
    true
}
unsafe fn drag_pair(
    name: Ptr,
    key: i32,
    x: Ptr,
    y: Ptr,
    speed: f32,
    lo: f64,
    hi: f64,
    spec: Ptr,
) -> bool {
    if x.is_null() || y.is_null() {
        return false;
    }
    let name = unsafe { text(name) };
    let spec = unsafe { optional(spec) };
    let fmt = spec
        .as_deref()
        .unwrap_or(if key == 4 { "%d" } else { "%.3f" });
    let mut pair = unsafe { [scalar(key, x), scalar(key, y)] };
    let range = Numeric::Drag {
        speed: speed.into(),
        min: lo,
        max: hi,
    };
    if !with(|u| u.number(&name, &mut pair, range, fmt, key == 4)) {
        return false;
    }
    if pair[0] > pair[1] {
        pair.swap(0, 1)
    }
    for (p, v) in [x, y].into_iter().zip(pair) {
        unsafe {
            if key == 4 {
                p.cast::<i32>().write_unaligned(v as i32)
            } else {
                p.cast::<f32>().write_unaligned(v as f32)
            }
        }
    }
    true
}
unsafe fn clip_rows(n: i32, h: f32, first: Ptr, last: Ptr) {
    let (start, end) = with(|u| u.clip_rows(n, h));
    unsafe {
        if !first.is_null() {
            first.cast::<i32>().write_unaligned(start);
        }
        if !last.is_null() {
            last.cast::<i32>().write_unaligned(end);
        }
    }
}
pub(crate) unsafe fn string<'a>(p: Ptr) -> Cow<'a, str> {
    unsafe { text(p) }
}

/// Frame-local overlay independent of device handles. Callers never get
/// pointers into window storage or the transient graphics ring.
pub struct Overlay;
impl Overlay {
    pub fn active() -> bool {
        active()
    }
    pub fn fill(min: [f32; 2], max: [f32; 2], color: u32, radius: f32) {
        if active() {
            with(|u| {
                u.canvas.rect(
                    ui::FRONT,
                    Rect::from_min_max(min.into(), max.into()),
                    color,
                    radius,
                    0,
                    None,
                )
            })
        }
    }
    pub fn measure(size: f32, label: &str) -> [f32; 2] {
        with(|u| {
            u.canvas
                .text_size(label, u.canvas.font(u.font_handle(), size), 0.)
                .into()
        })
    }
    pub fn text(at: [f32; 2], size: f32, color: u32, label: &str) {
        if active() {
            with(|u| {
                let font = u.canvas.font(u.font_handle(), size);
                u.canvas.text(
                    ui::FRONT,
                    at.into(),
                    font,
                    ui::color(color),
                    label,
                    0.,
                    None,
                )
            })
        }
    }
}
pub(crate) unsafe fn editor_color(dst: Ptr, intensity: Ptr, alpha: bool, brightness: bool) -> bool {
    let changed = unsafe { color_edit(c"##palette".as_ptr().cast_mut().cast(), dst, alpha, true) };
    if brightness && !intensity.is_null() {
        let adjust = unsafe {
            ui_slider_float(
                c"Overbright".as_ptr().cast_mut().cast(),
                intensity,
                0.,
                50.,
                NULL,
                0,
            )
        };
        return changed || adjust;
    }
    changed
}

pub(crate) fn inspect<T>(f: impl FnOnce(&mut Interface) -> T) -> Option<T> {
    VIEW.with_borrow_mut(|entry| entry.as_deref_mut().map(f))
}

pub(crate) fn initialized() -> bool {
    VIEW.with_borrow(Option::is_some)
}

pub(crate) fn display() -> [f32; 2] {
    with(|ui| ui.state.io.display_size)
}

pub(crate) fn pointer() -> [f32; 2] {
    with(|ui| ui.state.io.mouse_pos)
}

/// A keyboard joining the lobby has spent this press on joining. Don't
/// also activate the currently selected menu item on the next frame.
pub(crate) fn clear_return() {
    inspect(|ui| {
        let io = &mut ui.state.io;
        for named in [13, 24] {
            let key = io.key(named);
            if let Some(held) = io.keys_down.get_mut(key) {
                *held = false;
            }
        }
    });
}
