// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0
//! The renderer owns all debug shapes. Scripts and hotspots see integer
//! handles. Each shape stores a Rust kind followed by the fields consumed
//! by its drawing routine. No native base-class lifetime or virtual lookup
//! is involved; the kind also selects the resource that must be released.
use super::*;
use crate::graphics::textureref;
use std::alloc::{Layout, alloc_zeroed, dealloc, handle_alloc_error};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u64)]
pub(super) enum Shape {
    Wire,
    Point,
    Text,
    Billboard,
    Stipple,
    Ribbon,
}

impl Shape {
    fn layout(self) -> Layout {
        let bytes = match self {
            Self::Wire => 136,
            Self::Point => 112,
            Self::Text => 368,
            Self::Billboard => 72,
            Self::Stipple => 128,
            Self::Ribbon => 56,
        };
        Layout::from_size_align(bytes, 8).unwrap()
    }
    unsafe fn allocate(self, mut flags: u32) -> Ptr {
        unsafe {
            let layout = self.layout();
            let object = alloc_zeroed(layout);
            if object.is_null() {
                handle_alloc_error(layout);
            }
            object.cast::<Shape>().write(self);
            initialize_debug_draw_element_debug_draw_element(object, (&raw mut flags).cast());
            object
        }
    }
}
pub(super) unsafe fn ribbon_object(object: Ptr) -> bool {
    !object.is_null() && unsafe { object.cast::<Shape>().read() == Shape::Ribbon }
}

pub(super) unsafe fn destroy(p: Ptr) {
    if p.is_null() {
        return;
    }
    unsafe {
        let shape = p.cast::<Shape>().read();
        match shape {
            Shape::Wire => ffi::drop_reference_counter(p.add(DEBUG_DRAW_WIRE_VBO)),
            Shape::Stipple => ffi::drop_reference_counter(p.add(DEBUG_DRAW_STIPPLE_MESH_VBO)),
            Shape::Billboard => {
                textureref::destroy_texture_ref_texture_ref(p.add(DEBUG_DRAW_BILLBOARD_REF))
            }
            Shape::Ribbon => view::owners::free(p.add(DEBUG_DRAW_RIBBON_RIBBON_POINTS)),
            Shape::Text | Shape::Point => {}
        }
        dealloc(p, shape.layout());
    }
}
pub(super) unsafe fn draw(p: Ptr) {
    unsafe {
        match p.cast::<Shape>().read() {
            Shape::Wire => debug_draw_wire_draw(p),
            Shape::Stipple => debug_draw_stipple_mesh_draw(p),
            Shape::Billboard => debug_draw_billboard_draw(p),
            Shape::Ribbon => debug_draw_ribbon_draw(p),
            Shape::Text => debug_draw_text_draw(p),
            Shape::Point => debug_draw_point_draw(p),
        }
    }
}
pub(super) unsafe fn position(p: Ptr, v: Ptr) -> bool {
    if p.is_null() {
        return false;
    }
    unsafe {
        match p.cast::<Shape>().read() {
            Shape::Text => debug_draw_text_set_position(p, v),
            Shape::Billboard => debug_draw_billboard_set_position(p, v),
            _ => debug_draw_element_set_position(p, v),
        }
    }
}

unsafe fn wire(flags: u32, buffer: Ptr, transform: Ptr, color: Ptr) -> Ptr {
    unsafe {
        let p = Shape::Wire.allocate(flags);
        let handle = p.add(DEBUG_DRAW_WIRE_VBO);
        if buffer.is_null() {
            ffi::init_reference_counter(handle);
        } else {
            view::counted::copy(handle, buffer);
        }
        if transform.is_null() {
            view::records::matrix(p.add(DEBUG_DRAW_WIRE_TRANSFORM));
        } else {
            view::fixed::assign::<64>(p.add(DEBUG_DRAW_WIRE_TRANSFORM), transform);
        }
        let tint = if color.is_null() {
            [1., 0., 0., 1.]
        } else {
            color.cast::<[f32; 4]>().read()
        };
        p.add(DEBUG_DRAW_WIRE_COLOR).cast::<[f32; 4]>().write(tint);
        p.add(DEBUG_DRAW_WIRE_OPACITY).cast::<f32>().write(1.);
        p.add(DEBUG_DRAW_ELEMENT_TYPE).cast::<u32>().write(K_WIRE);
        p
    }
}
pub(super) unsafe fn new_debug_draw_wire(
    buffer: Ptr,
    transform: Ptr,
    color: Ptr,
    flags: Ptr,
) -> Ptr {
    unsafe { wire(flags.cast::<u32>().read(), buffer, transform, color) }
}
pub(super) unsafe fn new_debug_draw_line(start: Ptr, end: Ptr, a: Ptr, b: Ptr, flags: Ptr) -> Ptr {
    unsafe {
        let p = wire(flags.cast::<u32>().read() | DD_COLOR, NULL, NULL, NULL);
        initialize_debug_draw_line_debug_draw_line(p, start, end, a, b, flags);
        p
    }
}
pub(super) unsafe fn new_debug_draw_lines(
    vertices: Ptr,
    indices: Ptr,
    color: Ptr,
    flags: Ptr,
) -> Ptr {
    unsafe {
        let p = wire(flags.cast::<u32>().read(), NULL, NULL, color);
        initialize_debug_draw_lines_debug_draw_lines(p, vertices, indices, color, flags);
        p
    }
}
pub(super) unsafe fn new_debug_draw_lines_2(vertices: Ptr, color: Ptr, flags: Ptr) -> Ptr {
    unsafe {
        let p = wire(flags.cast::<u32>().read(), NULL, NULL, color);
        initialize_debug_draw_lines_debug_draw_lines_2(p, vertices, color, flags);
        p
    }
}
pub(super) unsafe fn new_debug_draw_wire_cylinder(
    pos: Ptr,
    radius: f32,
    height: f32,
    color: Ptr,
) -> Ptr {
    unsafe {
        let p = wire(DD_NO_FLAG, NULL, NULL, color);
        initialize_debug_draw_wire_cylinder_debug_draw_wire_cylinder(p, pos, radius, height, color);
        p
    }
}
pub(super) unsafe fn new_debug_draw_wire_sphere(
    pos: Ptr,
    radius: f32,
    scale: Ptr,
    color: Ptr,
) -> Ptr {
    unsafe {
        let p = wire(DD_NO_FLAG, NULL, NULL, color);
        initialize_debug_draw_wire_sphere_debug_draw_wire_sphere(p, pos, radius, scale, color);
        p
    }
}
pub(super) unsafe fn new_debug_draw_wire_box(pos: Ptr, dim: Ptr, color: Ptr) -> Ptr {
    unsafe {
        let p = wire(DD_NO_FLAG, NULL, NULL, color);
        initialize_debug_draw_wire_box_debug_draw_wire_box(p, pos, dim, color);
        p
    }
}
pub(super) unsafe fn new_debug_draw_wire_mesh(buffer: Ptr, transform: Ptr, color: Ptr) -> Ptr {
    unsafe {
        let p = wire(DD_NO_FLAG, buffer, transform, color);
        initialize_debug_draw_wire_mesh_debug_draw_wire_mesh(p, buffer, transform, color);
        p
    }
}
pub(super) unsafe fn new_debug_draw_circle(transform: Ptr, color: Ptr, flags: Ptr) -> Ptr {
    unsafe {
        let p = wire(flags.cast::<u32>().read(), NULL, transform, color);
        initialize_debug_draw_circle_debug_draw_circle(p, transform, color, flags);
        p
    }
}
pub(super) unsafe fn new_debug_draw_point(pos: Ptr, color: Ptr, flags: Ptr) -> Ptr {
    unsafe {
        let p = Shape::Point.allocate(flags.cast::<u32>().read());
        view::fixed::assign::<16>(p.add(DEBUG_DRAW_POINT_COLOR), color);
        view::records::matrix(p.add(DEBUG_DRAW_POINT_TRANSFORM));
        initialize_debug_draw_point_debug_draw_point(p, pos, color, flags);
        p
    }
}
pub(super) unsafe fn new_debug_draw_text(
    pos: Ptr,
    scale: Ptr,
    text: Ptr,
    flags: Ptr,
    color: Ptr,
) -> Ptr {
    unsafe {
        let p = Shape::Text.allocate(flags.cast::<u32>().read());
        view::fixed::assign::<16>(p.add(DEBUG_DRAW_TEXT_COLOR), color);
        view::records::matrix(p.add(DEBUG_DRAW_TEXT_TRANSFORM));
        initialize_debug_draw_text_debug_draw_text(p, pos, scale, text, flags, color);
        p
    }
}
pub(super) unsafe fn new_debug_draw_billboard(
    texture: Ptr,
    pos: Ptr,
    scale: f32,
    color: Ptr,
    mode: u32,
) -> Ptr {
    unsafe {
        let p = Shape::Billboard.allocate(DD_NO_FLAG);
        textureref::initialize_texture_ref_texture_ref(p.add(DEBUG_DRAW_BILLBOARD_REF));
        initialize_debug_draw_billboard_debug_draw_billboard(p, texture, pos, scale, color, mode);
        p
    }
}
pub(super) unsafe fn new_debug_draw_ribbon(
    start: Ptr,
    end: Ptr,
    a: Ptr,
    b: Ptr,
    width: f32,
    end_width: f32,
    flags: Ptr,
) -> Ptr {
    unsafe {
        let p = Shape::Ribbon.allocate(flags.cast::<u32>().read());
        view::owners::vector(p.add(DEBUG_DRAW_RIBBON_RIBBON_POINTS));
        initialize_debug_draw_ribbon_debug_draw_ribbon(
            p, start, end, a, b, width, end_width, flags,
        );
        p
    }
}
pub(super) unsafe fn new_debug_draw_ribbon_2(flags: Ptr) -> Ptr {
    unsafe {
        let p = Shape::Ribbon.allocate(flags.cast::<u32>().read());
        view::owners::vector(p.add(DEBUG_DRAW_RIBBON_RIBBON_POINTS));
        initialize_debug_draw_ribbon_debug_draw_ribbon_2(p, flags);
        p
    }
}
