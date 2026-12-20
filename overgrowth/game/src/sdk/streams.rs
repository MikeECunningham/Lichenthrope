// SPDX-License-Identifier: Apache-2.0
//! Typed byte streams. The remaining translated callers pass addresses of
//! pinned storage, sometimes referencing the output handle at byte 16 of
//! a duplex stream. Both handles borrow one in-place Stream.
#[path = "streams/io.rs"]
mod io;
use crate::{Ptr, text};
use io::{Stream, Target};
use lichenthrope_storage::OsStrExt;
use std::{
    ffi::{CStr, OsStr},
    io::Cursor,
    path::Path,
    sync::{LazyLock, Mutex},
};

#[repr(C)]
struct Slot {
    input: *mut Stream,
    reserved: usize,
    output: *mut Stream,
    data: Stream,
}
const _: () = {
    assert!(size_of::<Slot>() <= 376 && align_of::<Slot>() <= 8);
    assert!(std::mem::offset_of!(Slot, output) == 16);
};
#[repr(C)]
struct Position {
    offset: i64,
    state: [u8; 8],
}

static STDOUT: LazyLock<Mutex<Stream>> = LazyLock::new(|| Mutex::new(Stream::new(Target::Stdout)));
static STDERR: LazyLock<Mutex<Stream>> = LazyLock::new(|| Mutex::new(Stream::new(Target::Stderr)));

pub(crate) unsafe fn global_cout() -> Ptr {
    (&raw const STDOUT).cast_mut().cast()
}
pub(crate) unsafe fn global_cerr() -> Ptr {
    (&raw const STDERR).cast_mut().cast()
}

unsafe fn with<R>(object: Ptr, f: impl FnOnce(&mut Stream) -> R) -> R {
    if object == unsafe { global_cout() } {
        return f(&mut STDOUT.lock().unwrap_or_else(|e| e.into_inner()));
    }
    if object == unsafe { global_cerr() } {
        return f(&mut STDERR.lock().unwrap_or_else(|e| e.into_inner()));
    }
    // SAFETY: only live Slot handles created below enter here. No pointer
    // is retained across a script callback. The stream is thread-local to
    // the caller unless it is one of the synchronized global outputs.
    unsafe { f(&mut *object.cast::<*mut Stream>().read()) }
}
unsafe fn init(object: Ptr, target: Target) {
    let p = object.cast::<Slot>();
    unsafe {
        let data = &raw mut (*p).data;
        p.write(Slot {
            input: data,
            reserved: 0,
            output: data,
            data: Stream::new(target),
        });
    }
}
pub(crate) unsafe extern "C" fn drop_basic_ifstream(object: Ptr) {
    unsafe {
        object.cast::<Slot>().drop_in_place();
    }
}
pub(crate) use drop_basic_ifstream as drop_basic_ofstream;
pub(crate) use drop_basic_ifstream as drop_basic_istringstream;
pub(crate) use drop_basic_ifstream as drop_basic_ostringstream;
pub(crate) use drop_basic_ifstream as drop_basic_stringstream;

pub(crate) unsafe fn init_basic_ifstream(object: Ptr) {
    unsafe { init(object, Target::Closed) }
}
pub(crate) use init_basic_ifstream as init_basic_ofstream;
pub(crate) unsafe fn init_basic_stringstream(object: Ptr) {
    unsafe { init(object, Target::Text(Cursor::default())) }
}
pub(crate) use init_basic_stringstream as init_basic_ostringstream;
pub(crate) unsafe fn init_basic_istringstream(object: Ptr, source: Ptr) {
    unsafe {
        init(
            object,
            Target::Text(Cursor::new(text::bytes(source).to_owned())),
        )
    }
}
pub(crate) unsafe fn basic_stringstream_str(dst: Ptr, object: Ptr) {
    unsafe {
        with(object, |s| {
            let Target::Text(data) = &s.target else {
                unreachable!()
            };
            text::from_bytes(
                dst,
                data.get_ref().as_ptr().cast_mut(),
                data.get_ref().len() as u64,
            );
        })
    }
}
pub(crate) use basic_stringstream_str as basic_ostringstream_str;
pub(crate) unsafe fn open_file<const READ: bool>(object: Ptr, path: Ptr, flags: i32) {
    let path = Path::new(OsStr::from_bytes(
        unsafe { CStr::from_ptr(path.cast()) }.to_bytes(),
    ));
    let target = if READ {
        Target::input(path, flags)
    } else {
        Target::output(path, flags)
    };
    unsafe { with(object, |s| s.open(target)) }
}
pub(crate) unsafe fn open_input(object: Ptr, path: Ptr, flags: i32) {
    unsafe { open_file::<true>(object, path, flags) }
}
pub(crate) unsafe fn open_output(object: Ptr, path: Ptr, flags: i32) {
    unsafe { open_file::<false>(object, path, flags) }
}
pub(crate) unsafe fn basic_ifstream_close(object: Ptr) {
    unsafe { with(object, Stream::close) }
}
pub(crate) use basic_ifstream_close as basic_ofstream_close;
pub(crate) unsafe fn basic_ofstream_is_open(object: Ptr) -> bool {
    unsafe { with(object, |s| matches!(s.target, Target::Writer(_))) }
}
pub(crate) unsafe fn cast_basic_ios(source: Ptr) -> Ptr {
    source
}
pub(crate) use cast_basic_ios as cast_basic_ios_v2;
pub(crate) use cast_basic_ios as cast_basic_ios_v3;
pub(crate) unsafe fn basic_ios_as_bool(obj: Ptr) -> bool {
    unsafe { with(obj, |s| !s.failed) }
}
pub(crate) unsafe fn basic_ios_good(obj: Ptr) -> bool {
    unsafe { with(obj, |s| !s.failed && !s.eof) }
}
pub(crate) unsafe fn basic_ios_eof(obj: Ptr) -> bool {
    unsafe { with(obj, |s| s.eof) }
}
pub(crate) unsafe fn basic_ios_fail(obj: Ptr) -> bool {
    unsafe { with(obj, |s| s.failed) }
}
#[cfg(test)]
pub(crate) use basic_ios_fail as basic_ios_empty;
pub(crate) unsafe fn basic_istream_tellg(dst: Ptr, object: Ptr) {
    unsafe {
        let offset = with(object, |s| if s.failed { -1 } else { s.target.position() });
        dst.cast::<Position>().write(Position {
            offset,
            state: [0; 8],
        });
    }
}
pub(crate) unsafe fn stream_read(object: Ptr, to: Ptr, n: i64) -> Ptr {
    if n > 0 {
        unsafe {
            with(object, |s| {
                s.read(std::slice::from_raw_parts_mut(to, n as usize))
            })
        };
    }
    object
}
pub(crate) unsafe fn stream_count(object: Ptr) -> i64 {
    unsafe { with(object, |s| s.count as i64) }
}
pub(crate) unsafe fn stream_get(object: Ptr, to: Ptr) -> Ptr {
    unsafe { stream_read(object, to, 1) }
}
pub(crate) unsafe fn stream_ignore(object: Ptr, limit: i64, stop: i32) -> Ptr {
    unsafe { with(object, |s| s.ignore(limit.max(0) as usize, stop)) };
    object
}
pub(crate) unsafe fn stream_number(object: Ptr, dst: Ptr) -> Ptr {
    unsafe {
        dst.cast::<f32>()
            .write_unaligned(with(object, Stream::number))
    };
    object
}
pub(crate) unsafe fn stream_token<const LINE: bool>(object: Ptr, dst: Ptr) -> Ptr {
    unsafe {
        let mut token = with(object, |s| s.token(LINE));
        text::assign_n(dst, token.as_mut_ptr(), token.len() as u64);
    }
    object
}
pub(crate) unsafe fn std_getline(object: Ptr, dst: Ptr) -> Ptr {
    unsafe { stream_token::<true>(object, dst) }
}
pub(crate) unsafe fn read_word(object: Ptr, dst: Ptr) -> Ptr {
    unsafe { stream_token::<false>(object, dst) }
}

/// # Safety
/// The first argument must point to a live game output stream.
pub unsafe fn write_bytes(out: Ptr, bytes: &[u8]) {
    unsafe { with(out, |s| s.append(bytes)) };
}
pub(crate) unsafe fn std_append(out: Ptr, p: Ptr) -> Ptr {
    if !p.is_null() {
        unsafe { write_bytes(out, CStr::from_ptr(p.cast()).to_bytes()) };
    }
    out
}
pub(crate) unsafe fn std_append_v2(out: Ptr, p: Ptr) -> Ptr {
    unsafe { write_bytes(out, text::bytes(p)) };
    out
}
pub(crate) unsafe fn std_append_v3(out: Ptr, c: i8) -> Ptr {
    unsafe { std_append_v7(out, c as u8) }
}
pub(crate) unsafe fn std_append_v7(out: Ptr, c: u8) -> Ptr {
    unsafe { write_bytes(out, &[c]) };
    out
}

macro_rules! integer {
    ($name:ident,$ty:ty) => {
        /// # Safety
        /// The first argument must point to a live game output stream.
        pub unsafe fn $name(out: Ptr, n: $ty) -> Ptr {
            unsafe {
                with(out, |s| {
                    let value = if s.hex {
                        format!("{n:x}")
                    } else {
                        n.to_string()
                    };
                    s.append(value.as_bytes());
                })
            };
            out
        }
    };
}
integer!(write_integer, i32);
integer!(write_unsigned, u64);
integer!(basic_ostream_append_v2, u32);
integer!(write_signed, i64);
integer!(write_short, i16);
integer!(write_u16, u16);
pub(crate) unsafe fn write_bool(out: Ptr, value: bool) -> Ptr {
    unsafe { write_integer(out, value.into()) }
}
pub(crate) unsafe fn write_double(out: Ptr, n: f64) -> Ptr {
    unsafe { with(out, |s| s.float(n)) };
    out
}
pub(crate) unsafe fn basic_ostream_append_v3(out: Ptr, n: f32) -> Ptr {
    unsafe { write_double(out, n.into()) }
}

#[repr(u8)]
enum Style {
    Newline,
    Decimal,
    Hex,
    Fixed,
}
pub(crate) unsafe fn pointer_std_endl() -> Ptr {
    (&raw const NEWLINE).cast_mut().cast()
}
pub(crate) unsafe fn pointer_std_dec() -> Ptr {
    (&raw const DECIMAL).cast_mut().cast()
}
pub(crate) unsafe fn pointer_std_hex() -> Ptr {
    (&raw const HEX).cast_mut().cast()
}
pub(crate) unsafe fn pointer_std_fixed() -> Ptr {
    (&raw const FIXED).cast_mut().cast()
}
static NEWLINE: Style = Style::Newline;
static DECIMAL: Style = Style::Decimal;
static HEX: Style = Style::Hex;
static FIXED: Style = Style::Fixed;

/// # Safety
/// The output stream must be live for this call.
pub unsafe fn end_line(out: Ptr) {
    unsafe {
        with(out, |s| {
            s.append(b"\n");
            s.flush();
        })
    }
}
pub(crate) unsafe fn basic_ostream_append(out: Ptr, style: Ptr) -> Ptr {
    unsafe {
        if style == pointer_std_endl() {
            end_line(out);
        } else {
            with(out, |s| {
                if style == pointer_std_fixed() {
                    s.fixed = true;
                } else {
                    s.hex = style == pointer_std_hex();
                }
            });
        }
    }
    out
}
pub(crate) use basic_ostream_append as basic_ostream_append_v4;
pub(crate) unsafe fn std_append_v4(out: Ptr, p: Ptr) -> Ptr {
    unsafe {
        with(out, |s| {
            s.precision = p.cast::<i32>().read().clamp(0, 1024) as usize
        })
    };
    out
}
pub(crate) unsafe fn std_append_v5(out: Ptr, p: Ptr) -> Ptr {
    unsafe {
        with(out, |s| {
            s.width = p.cast::<i32>().read().clamp(0, 1 << 20) as usize
        })
    };
    out
}
pub(crate) unsafe fn std_append_v6(out: Ptr, p: Ptr) -> Ptr {
    unsafe { with(out, |s| s.fill = p.read()) };
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        storage::{Storage, c_text},
        text,
    };
    use std::pin::pin;

    #[test]
    fn format_and_read_back_through_stream_bases() {
        unsafe {
            let output = pin!(Storage::<376>::new(Some(drop_basic_ostringstream)));
            let out = output.create(|p| init_basic_ostringstream(p));
            assert!(basic_ios_good(cast_basic_ios(out)));
            basic_ostream_append_v4(out, pointer_std_hex());
            let mut fill_char = b'0';
            std_append_v6(out, &raw mut fill_char);
            let mut columns = 4i32;
            std_append_v5(out, (&raw mut columns).cast());
            basic_ostream_append_v2(out, 0x1e);
            basic_ostream_append_v4(out, pointer_std_dec());
            std_append(out, c_text(c" "));
            basic_ostream_append_v2(out, 30);
            basic_ostream_append(out, pointer_std_endl());
            basic_ostream_append_v4(out, pointer_std_fixed());
            let mut places = 2i32;
            std_append_v4(out, (&raw mut places).cast());
            basic_ostream_append_v3(out, -3.5);
            let message = pin!(Storage::<32>::new(Some(text::destroy)));
            let data = message.create(|p| basic_ostringstream_str(p, out));
            assert_eq!(text::bytes(data), b"001e 30\n-3.50");

            let input = pin!(Storage::<384>::new(Some(drop_basic_istringstream)));
            let src = input.create(|p| init_basic_istringstream(p, data));
            let line = pin!(Storage::<32>::new(Some(text::destroy)));
            let value = line.create(|p| text::empty(p));
            let ios = cast_basic_ios_v2(src);
            std_getline(src, value);
            assert_eq!(text::bytes(value), b"001e 30");
            let mut pos = Position {
                offset: -1,
                state: [0; 8],
            };
            basic_istream_tellg((&raw mut pos).cast(), src);
            assert_eq!(pos.offset, 8);
            std_getline(src, value);
            assert_eq!(text::bytes(value), b"-3.50");
            assert!(basic_ios_eof(ios));
            assert!(basic_ios_as_bool(ios));
            std_getline(src, value);
            assert!(basic_ios_fail(ios));
            assert!(basic_ios_empty(ios));
        }
    }
}
