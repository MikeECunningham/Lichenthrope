//! Exercise the production scene interface with SDK-compiled fixtures.
#![allow(dead_code, unused_imports)]
include!("../../tests/fixtures/sdk_text.rs");
const NULL: Ptr = std::ptr::null_mut();
#[path = "../src/view/components.rs"]
mod components;
mod view {
    pub(crate) use crate::components::Components;
}
#[path = "../src/dispatch.rs"]
mod dispatch;

#[unsafe(no_mangle)]
unsafe extern "C" fn step(this: Ptr, other: Ptr, x: f32, pick: bool) -> u32 {
    use dispatch::object::*;
    unsafe {
        select(this, pick);
        update(this, x);
        assert!(connect(this, other));
        assert!(!connect_to(this, other, true));
        assert!(disconnect_local(this, other));
        assert!(!disconnect_origin(this, other, true));
        assert!(disconnect(this, other, true, true));
        let position = [x, 7., -x];
        let pos = position.as_ptr().cast_mut().cast();
        collided(this, pos, x, other, this);
        assert_eq!(material_event(this, other, pos), other);
        get_type(this) ^ selected(this)
    }
}

#[path = "../src/objects/message.rs"]
mod message;

#[unsafe(no_mangle)]
unsafe extern "C" fn notify_object(object: Ptr, value: Ptr, elapsed: f64) {
    unsafe {
        message::notify(object, 1);
        message::with_pointer(object, 2, value);
        message::with_double(object, 3, elapsed);
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn read_arguments(args: Ptr, pointers: *mut Ptr, doubles: *mut f64) {
    for n in 0..12 {
        unsafe {
            pointers.add(n).write(message::next_pointer(args));
            doubles.add(n).write(message::next_double(args));
        }
    }
}

#[path = "../src/job/marker.rs"]
mod job;
#[unsafe(no_mangle)]
extern "C" fn inside_job() -> bool {
    job::inside()
}
#[unsafe(no_mangle)]
unsafe extern "C" fn call_scoped(function: *const std::ffi::c_void, start: i32, end: i32) {
    let outside = job::inside();
    {
        let _marker = job::enter();
        assert!(job::inside());
        unsafe extern "C" {fn sdk_invoke(function: *const std::ffi::c_void, start:i32,end:i32);}
        unsafe { sdk_invoke(function, start, end) }
        assert!(job::inside());
    }
    assert_eq!(job::inside(), outside);
}

#[path = "../src/view/sync.rs"]
mod sync;

#[unsafe(no_mangle)]
unsafe extern "C" fn shared_access(
    mutex: Ptr, count: Ptr, total: Ptr, recursive: Ptr, sequence: Ptr, mask: Ptr, value: Ptr,
) {
    use sync::*;
    unsafe {
        let mut mode_id = 55u8;
        assert!(!change_mode(mask, &mut mode_id, 9));
        assert_eq!(mode_id, 5);
        while !change_mode(mask, &mut mode_id, 9) {}
        assert_eq!(mode(mask), 9);
        let x = f32::from_bits(0x80000000);
        set_float(value, x);
        assert_eq!(atomic_load(value).to_bits(), x.to_bits());
        assert_eq!(increment_after(sequence, 0), i32::MAX - 1);
        assert_eq!(increment_before(sequence), i32::MIN);

        let mut area = [0usize; 2];
        let guard = area.as_mut_ptr().cast();
        init_unique_lock(guard, mutex);
        drop_unique_lock(guard);
        for i in 0..65536 {
            if i % 2 == 0 {
                init_lock_guard(guard, mutex);
            } else {
                init_unique_lock(guard, mutex);
                unique_lock_lock(guard);
            }
            *count.cast::<u64>() += 1;
            if i % 2 == 0 {
                drop_lock_guard(guard);
            } else {
                drop_unique_lock(guard);
            }
            atomic_base_next(total);
        }
        mutex_lock(recursive);
        init_lock_guard(guard, recursive);
        drop_lock_guard(guard);
        mutex_unlock(recursive);
    }
}

#[path = "../src/view/callback.rs"]
mod callback;

#[unsafe(no_mangle)]
unsafe extern "C" fn edit_target(p: Ptr, captures: Ptr) {
    unsafe extern "C" fn adjust(ctx: Ptr, id: i32) -> i32 {
        unsafe {
            assert!(ctx.addr().is_multiple_of(16));
            id * ctx.cast::<i32>().read() + ctx.cast::<i32>().add(1).read()
        }
    }
    unsafe { callback::editing::<8>(adjust, p, captures); }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn move_target(out: Ptr, p: Ptr, slot: Ptr) {
    unsafe {
        callback::take(out, p);
        assert!(!callback::present(p));
        assert_eq!(callback::translate(out, 7), 30);
        callback::assign(slot, out);
        assert_eq!(callback::translate(slot, -1), 6);
        assert!(!callback::present(out));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn call_target(p: Ptr) {
    unsafe { callback::invoke(p); callback::clear(p,NULL); }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn frame_target(p: Ptr, image: Ptr) {
    unsafe extern "C" fn draw(ctx: Ptr, image: Ptr,w: u32,h: u32) {
        unsafe {
            assert_eq!(ctx.cast::<Ptr>().read(), image);
            *image.cast::<u32>() = w * h;
        }
    }
    unsafe {
        callback::frame::<8>(draw, p, (&raw const image).cast_mut().cast());
        callback::draw(p, image, 4, 8);
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn value_call(obj: Ptr, position: Ptr, color: Ptr, tick: u64, out: Ptr,
                                label: Ptr, material: Ptr) -> u8 {
    use dispatch::values::{resize, tint, advance, draw, read_size, read_color, read_position,
                           read_sanity, name, material_at, priority};
    unsafe {
        resize(obj, position);
        tint(obj, color);
        advance(obj, tick, position, color);
        draw(obj, position, position.add(8), position.add(16));
        read_size(out, obj);
        read_color(out.add(8), obj);
        read_position(out.add(24), obj, -12);
        read_sanity(out.add(36), obj);
        name(label, obj);
        material_at(material, obj, position);
        priority(obj)
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn widget_call(
    obj: Ptr, p: Ptr, tick: u64, hit: Ptr, source: Ptr, items: Ptr, label: Ptr, id: Ptr,
) -> u32 {
    use dispatch::values::*;
    unsafe {
        let q = p.add(8);
        let pressed = press(obj, p, tick, q, hit);
        let inside = contains_point(obj, p, q);
        animation_events(items, obj, id, tick & 1 != 0);
        element_type(label, obj);
        emitter_location(source, obj);
        u32::from(pressed) | (u32::from(inside) << 1)
    }
}

// Exercise the production SysV entry with actual C++ variadic calls.
// Read all register classes through both the SDK and Rust accessors.
#[path = "../src/variadic.rs"]
mod variadic;
#[path = "../src/objects/object/messages.rs"]
mod receiver;

unsafe extern "C" fn object_receive_object_message(expected: Ptr, count: u32, args: Ptr) {
    unsafe extern "C" { fn compare_arguments(expected: Ptr, count: u32, args: Ptr); }
    unsafe { compare_arguments(expected, count, args); }
}
