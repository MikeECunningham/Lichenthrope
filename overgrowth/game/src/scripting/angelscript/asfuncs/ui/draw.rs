// SPDX-License-Identifier: Apache-2.0
//! Script draw calls use the current window's numeric layer. Keep both
//! lookup and submission inside the same borrow of the interface.
#![forbid(unsafe_code)]
use super::label;
use crate::{gui::controls::with, math::script::operand::Arg, text::ScriptText as EngineText};
use lichenthrope_interface::{Canvas, Layer, Pos2, Rect, color};

pub(super) type Point = Arg<[f32; 2]>;

pub(super) fn point(arg: &Point) -> Pos2 {
    arg.read().into()
}
pub(super) fn rect(a: &Point, b: &Point) -> Rect {
    Rect::from_min_max(point(a), point(b))
}
pub(super) fn draw(f: impl FnOnce(&mut Canvas, Layer)) {
    with(|u| {
        if let Some(layer) = u.window().map(|w| w.draw_list).filter(|&l| l != 0) {
            f(&mut u.canvas, layer);
        }
    });
}

pub extern "C" fn add_line(a: &Point, b: &Point, col: u32, width: f32) {
    draw(|c, l| c.line(l, vec![point(a), point(b)], false, col, width))
}
pub extern "C" fn add_rect(a: &Point, b: &Point, col: u32, radius: f32, flags: i32, width: f32) {
    draw(|c, l| c.rect(l, rect(a, b), col, radius, flags, Some(width)))
}
pub extern "C" fn add_rect_filled(a: &Point, b: &Point, col: u32, radius: f32, flags: i32) {
    draw(|c, l| c.rect(l, rect(a, b), col, radius, flags, None))
}
pub extern "C" fn add_rect_filled_multi_color(
    a: &Point,
    b: &Point,
    tl: u32,
    tr: u32,
    br: u32,
    bl: u32,
) {
    draw(|c, l| c.gradient(l, rect(a, b), [tl, tr, br, bl]))
}
pub extern "C" fn add_quad(a: &Point, b: &Point, c: &Point, d: &Point, col: u32, width: f32) {
    draw(|canvas, l| {
        canvas.line(
            l,
            vec![point(a), point(b), point(c), point(d)],
            true,
            col,
            width,
        )
    })
}
pub extern "C" fn add_quad_filled(a: &Point, b: &Point, c: &Point, d: &Point, col: u32) {
    draw(|canvas, l| canvas.fill(l, vec![point(a), point(b), point(c), point(d)], col))
}
pub extern "C" fn add_triangle(a: &Point, b: &Point, c: &Point, col: u32, width: f32) {
    draw(|canvas, l| canvas.line(l, vec![point(a), point(b), point(c)], true, col, width))
}
pub extern "C" fn add_triangle_filled(a: &Point, b: &Point, c: &Point, col: u32) {
    draw(|canvas, l| canvas.fill(l, vec![point(a), point(b), point(c)], col))
}
pub extern "C" fn add_circle(center: &Point, radius: f32, col: u32, n: i32, width: f32) {
    draw(|c, l| c.circle(l, point(center), radius, col, Some(width), n))
}
pub extern "C" fn add_circle_filled(center: &Point, radius: f32, col: u32, n: i32) {
    draw(|c, l| c.circle(l, point(center), radius, col, None, n))
}
pub extern "C" fn add_text(at: &Point, col: u32, value: &EngineText) {
    with(|u| {
        if let Some(l) = u.window().map(|w| w.draw_list).filter(|&l| l != 0) {
            u.canvas
                .text(l, point(at), u.font(), color(col), &label(value), 0., None);
        }
    });
}
pub extern "C" fn add_bezier_curve(
    a: &Point,
    b: &Point,
    c: &Point,
    d: &Point,
    col: u32,
    width: f32,
    n: i32,
) {
    draw(|canvas, l| canvas.bezier(l, [a, b, c, d].map(point), col, width, n))
}
pub extern "C" fn path_clear() {
    draw(|c, l| c.path(l).clear());
}
pub extern "C" fn path_line_to(value: &Point) {
    draw(|c, l| c.path(l).push(point(value)));
}
pub extern "C" fn path_line_to_merge_duplicate(value: &Point) {
    draw(|c, l| {
        let p = point(value);
        let path = c.path(l);
        if path.last() != Some(&p) {
            path.push(p);
        }
    });
}
pub extern "C" fn path_fill_convex(col: u32) {
    draw(|c, l| {
        let path = std::mem::take(c.path(l));
        c.fill(l, path, col)
    });
}
pub extern "C" fn path_stroke(col: u32, closed: bool, width: f32) {
    draw(|c, l| {
        let path = std::mem::take(c.path(l));
        c.line(l, path, closed, col, width)
    });
}
pub extern "C" fn path_arc_to(center: &Point, radius: f32, from: f32, to: f32, n: i32) {
    draw(|c, l| c.arc(l, point(center), radius, from, to, n));
}
pub extern "C" fn path_arc_to_fast(center: &Point, radius: f32, from: i32, to: i32) {
    use std::f32::consts::FRAC_PI_6;
    path_arc_to(
        center,
        radius,
        from as f32 * FRAC_PI_6,
        to as f32 * FRAC_PI_6,
        to.saturating_sub(from).max(1),
    );
}
pub extern "C" fn path_bezier_curve_to(a: &Point, b: &Point, c: &Point, n: i32) {
    draw(|canvas, l| canvas.path_curve(l, [a, b, c].map(point), n));
}
pub extern "C" fn path_rect(a: &Point, b: &Point, radius: f32, flags: i32) {
    draw(|c, l| c.path_rect(l, rect(a, b), radius, flags));
}
