//! Small aggregates use platform registers. Non-trivial results like
//! MaterialRef and string are built directly into the caller's storage.
//! ABI checks for the member signatures live in abi/value_method.h.
use crate::{Ptr, view::Components};

type Point = Components<2>;
type Position = Components<3>;
type Color = Components<4>;

#[repr(C)]
pub(crate) struct Sanity {
    pub(crate) entity_type: u32,
    pub(crate) id: i32,
    pub(crate) flags: u32,
}

dispatch! {
    "values";
    size[86]() -> Point;
    default_size[80]() -> Point;
    color[5]() -> Color;
    border_color[33]() -> Color;
    set_size[83](size: Point);
    displacement[73](offset: Point);
    set_color[4](color: Color);
    effect_color[7](color: Color);
    set_border_color[32](color: Color);
    render[48](origin: Point, clip: Point, extent: Point);
    update[61](delta: u64, offset: Point, state: Ptr);
    register_click[58](behavior: Ptr, name: Ptr);
    priority[12]() -> u8;
    vertex[0](index: i32) -> Position;
    at_point[23](pos: Ptr, triangle: Ptr) -> Position;
    sanity[65]() -> Sanity;
}

pub(crate) unsafe fn read_sanity(out: Ptr, obj: Ptr) {
    unsafe { out.cast::<Sanity>().write_unaligned(sanity(obj)) }
}

pub(crate) unsafe fn read_position(out: Ptr, obj: Ptr, index: i32) {
    unsafe {
        vertex(obj, index).store(out);
    }
}

pub(crate) unsafe fn read_tint(out: Ptr, obj: Ptr, position: Ptr, triangle: Ptr) {
    unsafe {
        at_point(obj, position, triangle).store(out);
    }
}

pub(crate) unsafe fn read_size(out: Ptr, obj: Ptr) {
    unsafe {
        size(obj).store(out);
    }
}
pub(crate) unsafe fn read_default_size(out: Ptr, obj: Ptr) {
    unsafe {
        default_size(obj).store(out);
    }
}
pub(crate) unsafe fn read_color(out: Ptr, obj: Ptr) {
    unsafe {
        color(obj).store(out);
    }
}
pub(crate) unsafe fn read_border_color(out: Ptr, obj: Ptr) {
    unsafe {
        border_color(obj).store(out);
    }
}
pub(crate) unsafe fn resize(obj: Ptr, p: Ptr) {
    unsafe {
        set_size(obj, Point::load(p));
    }
}
pub(crate) unsafe fn place(obj: Ptr, p: Ptr) {
    unsafe {
        displacement(obj, Point::load(p));
    }
}
pub(crate) unsafe fn reset_offset(obj: Ptr) {
    unsafe {
        displacement(obj, Point::splat(0.));
    }
}
pub(crate) unsafe fn tint(obj: Ptr, p: Ptr) {
    unsafe {
        set_color(obj, Color::load(p));
    }
}
pub(crate) unsafe fn tint_effect(obj: Ptr, p: Ptr) {
    unsafe {
        effect_color(obj, Color::load(p));
    }
}
pub(crate) unsafe fn tint_border(obj: Ptr, p: Ptr) {
    unsafe {
        set_border_color(obj, Color::load(p));
    }
}
pub(crate) unsafe fn draw(obj: Ptr, origin: Ptr, clip: Ptr, size: Ptr) {
    unsafe {
        render(
            obj,
            Point::load(origin),
            Point::load(clip),
            Point::load(size),
        );
    }
}
pub(crate) unsafe fn advance(obj: Ptr, delta: u64, offset: Ptr, state: Ptr) {
    unsafe {
        update(obj, delta, Point::load(offset), state);
    }
}

pub(crate) unsafe fn name(out: Ptr, obj: Ptr) {
    unsafe {
        let (this, entry) = member!("values", name, 67).target(obj);
        let call: unsafe extern "C" fn(Ptr, Ptr) -> Ptr = std::mem::transmute(entry);
        call(out, this);
    }
}

pub(crate) unsafe fn material(out: Ptr, obj: Ptr, position: Ptr, triangle: Ptr) {
    unsafe {
        let (this, entry) = member!("values", material, 22).target(obj);
        let call: unsafe extern "C" fn(Ptr, Ptr, Ptr, Ptr) -> Ptr = std::mem::transmute(entry);
        call(out, this, position, triangle);
    }
}

pub(crate) unsafe fn material_at(out: Ptr, obj: Ptr, position: Ptr) {
    unsafe { material(out, obj, position, crate::NULL) }
}

// IMUI widgets receive a two-float offset by value,
// followed by the current GUI state by reference. Preserve the original
// behavior result so a callback can unregister itself during this frame.
macro_rules! behavior {
    ($entry:ident, $method:ident $(-> $ret:ty)?) => {
        pub(crate) unsafe fn $entry(
            obj: Ptr, element: Ptr, delta: u64, offset: Ptr, state: Ptr,
        ) $(-> $ret)? {
            unsafe { $method(obj, element, delta, Point::load(offset), state) }
        }
    };
}

behavior!(begin_update, dispatch_begin_update -> bool);
behavior!(evaluate, dispatch_evaluate -> bool);
behavior!(hover_begin, dispatch_hover_begin);
behavior!(hover_continue, dispatch_hover_continue);
behavior!(hover_end, dispatch_hover_end -> bool);
behavior!(press, dispatch_press -> bool);
behavior!(hold, dispatch_hold -> bool);
behavior!(release, dispatch_release -> bool);

dispatch! {
    "values";
    contains[50](offset: Point, point: Point) -> bool;
    emitter_position[6]() -> Position;
    dispatch_begin_update[0](element: Ptr, delta: u64, offset: Point, state: Ptr) -> bool;
    dispatch_evaluate[1](element: Ptr, delta: u64, offset: Point, state: Ptr) -> bool;
    dispatch_hover_begin[0](element: Ptr, delta: u64, offset: Point, state: Ptr);
    dispatch_hover_continue[1](element: Ptr, delta: u64, offset: Point, state: Ptr);
    dispatch_hover_end[2](element: Ptr, delta: u64, offset: Point, state: Ptr) -> bool;
    dispatch_press[0](element: Ptr, delta: u64, offset: Point, state: Ptr) -> bool;
    dispatch_hold[1](element: Ptr, delta: u64, offset: Point, state: Ptr) -> bool;
    dispatch_release[2](element: Ptr, delta: u64, offset: Point, state: Ptr) -> bool;
}

pub(crate) unsafe fn contains_point(obj: Ptr, offset: Ptr, point: Ptr) -> bool {
    unsafe { contains(obj, Point::load(offset), Point::load(point)) }
}
pub(crate) unsafe fn emitter_location(out: Ptr, obj: Ptr) {
    unsafe {
        emitter_position(obj).store(out);
    }
}

// std::string and std::vector are constructed in caller-provided storage.
// The SDK uses an implicit result argument before the adjusted this pointer.
pub(crate) unsafe fn element_type(out: Ptr, obj: Ptr) {
    unsafe {
        let (this, entry) = member!("values", element_type, 2).target(obj);
        let call: unsafe extern "C" fn(Ptr, Ptr) -> Ptr = std::mem::transmute(entry);
        call(out, this);
    }
}
pub(crate) unsafe fn animation_events(out: Ptr, obj: Ptr, id: Ptr, mirrored: bool) {
    unsafe {
        let (this, entry) = member!("values", animation_events, 14).target(obj);
        let call: unsafe extern "C" fn(Ptr, Ptr, Ptr, bool) -> Ptr = std::mem::transmute(entry);
        call(out, this, id, mirrored);
    }
}
