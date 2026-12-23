// SPDX-License-Identifier: Apache-2.0
//! Boundary between fixed-layout game/script objects and the desktop service.
//! Handles are opaque integer tokens, never pointers to winit or GL objects.
//! Only records, views and integer handles cross this boundary.
use crate::{NULL, Ptr};
use lichenthrope_platform::{
    event::Record,
    keys, pads,
    window::{self, Mode, with},
};
use std::{
    cell::RefCell,
    ffi::{CStr, CString},
    time::Duration,
};
const WINDOW: Ptr = std::ptr::without_provenance_mut(1);
fn success(ok: bool) -> i32 {
    if ok { 0 } else { -1 }
}
fn pointer(text: &CStr) -> Ptr {
    text.as_ptr().cast_mut().cast()
}
unsafe fn put(out: Ptr, x: i32) {
    if !out.is_null() {
        unsafe { out.cast::<i32>().write_unaligned(x) }
    }
}
unsafe fn pair(x: Ptr, y: Ptr, [w, h]: [i32; 2]) {
    unsafe {
        put(x, w);
        put(y, h)
    }
}
pub(crate) fn delay(ms: u32) {
    if ms == 0 {
        std::thread::yield_now()
    } else {
        std::thread::sleep(Duration::from_millis(ms.into()))
    }
}
pub(crate) fn set_thread_priority(priority: u32) -> i32 {
    // On Linux nice is per thread. Only lower the background thread's priority.
    #[cfg(target_os = "linux")]
    if priority == 0 {
        return unsafe { libc::setpriority(libc::PRIO_PROCESS, 0, 10) };
    }
    -1
}
pub(crate) unsafe fn report_assertion(_: Ptr, label: Ptr, path: Ptr, line: i32) -> u32 {
    let label = unsafe { CStr::from_ptr(label.cast()) }.to_string_lossy();
    let file = unsafe { CStr::from_ptr(path.cast()) }.to_string_lossy();
    eprintln!("{file}:{line} assertion failed in {label}");
    if cfg!(debug_assertions) { 1 } else { 3 }
}
pub(crate) unsafe fn memset(dst: Ptr, value: i32, n: u64) -> Ptr {
    unsafe { dst.write_bytes(value as u8, n as usize) };
    dst
}
pub(crate) fn get_error() -> Ptr {
    with(|d| pointer(d.error()))
}
pub(crate) fn get_num_video_displays() -> i32 {
    with(|d| d.monitor_count())
}
pub(crate) fn get_current_video_driver() -> Ptr {
    with(|d| pointer(d.driver()))
}
pub(crate) fn get_num_video_drivers() -> i32 {
    1
}
pub(crate) fn get_video_driver(_: i32) -> Ptr {
    get_current_video_driver()
}
pub(crate) fn video_init(_: Ptr) -> i32 {
    success(window::initialize())
}
pub(crate) fn get_num_display_modes(index: i32) -> i32 {
    with(|d| d.modes(index).len() as i32)
}
pub(crate) fn get_window_display_index(_: Ptr) -> i32 {
    with(|d| d.monitor())
}

#[repr(C)]
struct Display {
    format: u32,
    w: i32,
    h: i32,
    hz: i32,
    extra: Ptr,
}
const _: () = assert!(std::mem::size_of::<Display>() == 24);
unsafe fn mode(p: Ptr) -> Mode {
    // The extra data field can be uninitialized in caller-supplied requests.
    let p = p.cast::<i32>();
    unsafe {
        Mode {
            size: [p.add(1).read_unaligned(), p.add(2).read_unaligned()],
            hz: p.add(3).read_unaligned(),
        }
    }
}
unsafe fn write_mode(dst: Ptr, m: Mode) {
    unsafe {
        dst.cast::<Display>().write_unaligned(Display {
            format: 0x16161804,
            w: m.size[0],
            h: m.size[1],
            hz: m.hz,
            extra: NULL,
        })
    }
}
pub(crate) unsafe fn get_current_display_mode(index: i32, out: Ptr) -> i32 {
    unsafe { write_mode(out, with(|d| d.desktop(index))) };
    0
}
pub(crate) unsafe fn get_display_mode(index: i32, n: i32, out: Ptr) -> i32 {
    let Some(m) = with(|d| d.modes(index).get(n as usize).copied()) else {
        return -1;
    };
    unsafe { write_mode(out, m) };
    0
}
pub(crate) unsafe fn get_closest_display_mode(index: i32, requested: Ptr, out: Ptr) -> Ptr {
    let target = unsafe { mode(requested) };
    unsafe { write_mode(out, with(|d| d.closest(index, target))) };
    out
}
pub(crate) unsafe fn set_window_display_mode(_: Ptr, display: Ptr) -> i32 {
    if !display.is_null() {
        with(|d| d.set_mode(unsafe { mode(display) }));
    }
    0
}
pub(crate) unsafe fn create_window(title: Ptr, x: i32, _: i32, w: i32, h: i32, flags: u32) -> Ptr {
    let title = unsafe { CStr::from_ptr(title.cast()) }.to_string_lossy();
    let monitor = if matches!(x >> 16, 0x1fff | 0x2fff) {
        (x & 0xffff) as usize
    } else {
        0
    };
    if window::create(&title, monitor, [w, h], flags) {
        WINDOW
    } else {
        NULL
    }
}
pub(crate) fn destroy_window(_: Ptr) {
    with(|d| d.close());
}
pub(crate) fn get_window_id(w: Ptr) -> u32 {
    (w == WINDOW).into()
}
pub(crate) fn get_window_flags(w: Ptr) -> u32 {
    if w == WINDOW { with(|d| d.flags()) } else { 0 }
}
pub(crate) fn get_keyboard_focus() -> Ptr {
    if with(|d| d.focused()) { WINDOW } else { NULL }
}
pub(crate) fn get_mouse_focus() -> Ptr {
    if with(|d| d.inside()) { WINDOW } else { NULL }
}
pub(crate) fn set_window_grab(_: Ptr, v: u32) {
    with(|d| d.grab(v != 0))
}
pub(crate) fn set_window_fullscreen(_: Ptr, flags: u32) -> i32 {
    with(|d| d.set_fullscreen(flags));
    0
}
pub(crate) fn set_window_bordered(_: Ptr, v: u32) {
    with(|d| d.set_border(v != 0))
}
pub(crate) fn set_window_minimum_size(_: Ptr, w: i32, h: i32) {
    with(|d| d.set_min_size([w, h]))
}
pub(crate) fn set_window_size(_: Ptr, w: i32, h: i32) {
    with(|d| d.set_size([w, h]))
}
pub(crate) fn set_window_position(_: Ptr, x: i32, y: i32) {
    with(|d| d.set_position([x, y]))
}
pub(crate) unsafe fn get_window_size(_: Ptr, w: Ptr, h: Ptr) {
    unsafe { pair(w, h, with(|d| d.size())) }
}
pub(crate) unsafe fn get_mouse_state(x: Ptr, y: Ptr) -> u32 {
    let (pos, buttons) = with(|d| d.mouse());
    unsafe { pair(x, y, pos) };
    buttons
}
pub(crate) fn show_cursor(show: i32) -> i32 {
    with(|d| d.cursor(show))
}
pub(crate) fn warp_mouse_in_window(_: Ptr, x: i32, y: i32) {
    with(|d| d.warp([x, y]))
}
pub(crate) fn set_relative_mouse_mode(on: u32) -> i32 {
    with(|d| d.relative(on != 0));
    0
}
pub(crate) fn get_mod_state() -> u32 {
    with(|d| d.modifiers())
}
pub(crate) fn start_text_input() {
    with(|d| d.set_text(true))
}
pub(crate) fn stop_text_input() {
    with(|d| d.set_text(false))
}
pub(crate) unsafe fn get_scancode_from_name(name: Ptr) -> u32 {
    keys::from_name(unsafe { CStr::from_ptr(name.cast()) }.to_bytes())
}
pub(crate) fn get_key_name(key: i32) -> Ptr {
    pointer(keys::name(keys::from_symbol(key)))
}
thread_local! {static CLIP:RefCell<CString>=RefCell::default();}
pub(crate) fn get_clipboard_text() -> Ptr {
    let text = with(|d| d.clipboard()?.get_text().ok()).unwrap_or_default();
    CLIP.with_borrow_mut(|buf| {
        *buf = CString::new(text).unwrap_or_default();
        pointer(buf)
    })
}
pub(crate) unsafe fn set_clipboard_text(txt: Ptr) -> i32 {
    let text = unsafe { CStr::from_ptr(txt.cast()) }.to_string_lossy();
    success(with(|d| {
        d.clipboard().is_some_and(|c| c.set_text(text).is_ok())
    }))
}
pub(crate) unsafe fn poll_event(dst: Ptr) -> i32 {
    let Some(record) = window::poll() else {
        return 0;
    };
    unsafe { dst.cast::<Record>().write(record) };
    1
}
pub(crate) unsafe fn push_event(src: Ptr) -> i32 {
    window::inject(unsafe { src.cast::<Record>().read() });
    1
}

pub(crate) fn gl_create_context(_: Ptr) -> Ptr {
    // The display, window, surface and current context are one transaction.
    if with(|d| d.has_gl()) {
        std::ptr::without_provenance_mut(2)
    } else {
        NULL
    }
}
pub(crate) fn gl_delete_context(_: Ptr) {
    with(|d| d.drop_gl())
}
pub(crate) fn gl_set_attribute(k: u32, v: i32) -> i32 {
    success(with(|d| d.set_attr(k, v)))
}
pub(crate) unsafe fn gl_get_attribute(k: u32, out: Ptr) -> i32 {
    let Some(v) = with(|d| d.attr(k)) else {
        return -1;
    };
    unsafe { put(out, v) };
    0
}
pub(crate) fn gl_set_swap_interval(interval: i32) -> i32 {
    success(with(|d| d.vsync(interval)))
}
pub(crate) fn gl_swap_window(_: Ptr) -> bool {
    // Retain the first failure in logfile.txt even for a GUI launch without
    // a console. Avoid flooding the log if a driver rejects every frame.
    thread_local! {
        static LAST_SWAP_OK: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
    }
    let result = with(|d| d.swap());
    let swapped = result.is_ok();
    if LAST_SWAP_OK.replace(swapped) != swapped {
        if let Err(error) = result {
            crate::logging::Line::new(16, b"__", b"desktop.rs", line!() as i32)
                .bytes(b"OpenGL presentation failed. ")
                .bytes(error.as_bytes())
                .newline();
        } else {
            crate::logging::Line::new(4, b"__", b"desktop.rs", line!() as i32)
                .bytes(b"OpenGL presentation resumed")
                .newline();
        }
    }
    swapped
}
fn instance(handle: Ptr) -> i32 {
    if handle.is_null() {
        -1
    } else {
        handle.addr() as i32
    }
}
pub(crate) fn joystick_instance_id(handle: Ptr) -> i32 {
    instance(handle)
}
pub(crate) fn num_joysticks() -> i32 {
    pads::with(|p| p.count())
}
pub(crate) fn joystick_get_device_instance_id(index: i32) -> i32 {
    pads::with(|p| p.id(index))
}
pub(crate) fn is_game_controller(index: i32) -> u32 {
    (joystick_get_device_instance_id(index) > 0).into()
}
pub(crate) fn joystick_open(index: i32) -> Ptr {
    match joystick_get_device_instance_id(index) {
        n if n > 0 => std::ptr::without_provenance_mut(n as usize),
        _ => NULL,
    }
}
pub(crate) fn joystick_name(handle: Ptr) -> Ptr {
    pads::with(|p| p.name(instance(handle)).map_or(NULL, pointer))
}
pub(crate) fn joystick_name_for_index(index: i32) -> Ptr {
    joystick_name(joystick_open(index))
}
pub(crate) fn joystick_get_attached(handle: Ptr) -> u32 {
    pads::with(|p| p.attached(instance(handle))).into()
}
pub(crate) fn joystick_get_button(handle: Ptr, n: i32) -> u8 {
    pads::with(|p| p.button(instance(handle), n)).into()
}
pub(crate) fn joystick_num_axes(_: Ptr) -> i32 {
    pads::AXIS_COUNT as i32
}
pub(crate) fn joystick_num_buttons(_: Ptr) -> i32 {
    pads::BUTTON_COUNT as i32
}
pub(crate) fn joystick_detach_virtual(index: i32) -> i32 {
    success(pads::with(|p| p.remove_virtual(index)))
}
pub(crate) fn virtual_axis(handle: Ptr, axis: i32, value: i16) -> i32 {
    success(pads::with(|p| p.set_axis(instance(handle), axis, value)))
}
pub(crate) fn virtual_button(handle: Ptr, button: i32, value: u8) -> i32 {
    success(pads::with(|p| {
        p.set_button(instance(handle), button, value != 0)
    }))
}
pub(crate) fn identity(handle: Ptr) -> CString {
    pads::with(|p| p.identity(instance(handle)))
}
pub(crate) fn gl_profile(profile: u32) -> Ptr {
    pointer(match profile {
        1 => c"OpenGL Core",
        2 => c"OpenGL Compatibility",
        4 => c"OpenGL ES",
        _ => c"Unknown",
    })
}
