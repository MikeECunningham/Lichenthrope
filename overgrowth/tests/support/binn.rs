//! C++ comparison driver only. The client never exposes pointers to
//! serialized objects. These wrappers let the original C++ callers read
//! both the reference writer and a Rust fixture using their original ABI.
use super::wire::document::{Builder, Group, Value};
use std::{
    ffi::{CStr, c_char},
    ptr::null_mut,
};
type Raw = *mut u8;
const BLOB: i32 = 0xc0;
const LIST: i32 = 0xe0;
const OBJECT: i32 = 0xe2;
const BOOL: i32 = 0x80061;
const STRING: i32 = 0xa0;

pub(crate) fn into_raw(data: Builder) -> Raw {
    Box::into_raw(Box::new(Writer {
        marker: OWNED,
        data,
    }))
    .cast()
}

const OWNED: u8 = 0x76; // distinct from the first byte of every container
#[repr(C)]
struct Writer {
    marker: u8,
    data: Builder,
}

fn create(object: bool) -> Raw {
    Box::into_raw(Box::new(Writer {
        marker: OWNED,
        data: Builder::new(object),
    }))
    .cast()
}

pub(crate) unsafe fn binn_list() -> Raw {
    create(false)
}
pub(crate) unsafe fn binn_object() -> Raw {
    create(true)
}
pub(crate) unsafe fn binn_free(item: Raw) {
    if !item.is_null() {
        unsafe {
            drop(Box::from_raw(item.cast::<Writer>()));
        }
    }
}

// SAFETY: item must be a live writer or the start of a complete validated
// group. The resulting slice cannot be used across mutation of its owner.
unsafe fn bytes<'a>(item: Raw) -> Option<&'a [u8]> {
    if item.is_null() {
        return None;
    }
    match unsafe { item.read() } {
        OWNED => Some(unsafe { (*item.cast::<Writer>()).data.bytes() }),
        0xe0 | 0xe2 => {
            let len = unsafe { item.add(1) };
            let short = unsafe { len.read() };
            let size = if short < 128 {
                short as usize
            } else {
                (u32::from_be(unsafe { len.cast::<u32>().read_unaligned() }) & 0x7fff_ffff) as usize
            };
            Some(unsafe { std::slice::from_raw_parts(item, size) })
        }
        _ => None,
    }
}

pub(crate) unsafe fn group<'a>(item: Raw) -> Option<Group<'a>> {
    Group::from_bytes(unsafe { bytes(item) }?)
}

pub(crate) unsafe fn binn_count(item: Raw) -> i32 {
    unsafe { group(item) }.map_or(0, |x| x.count as i32)
}

pub(crate) unsafe fn binn_ptr(item: Raw) -> Raw {
    unsafe { bytes(item) }.map_or(null_mut(), |x| x.as_ptr().cast_mut())
}

pub(crate) unsafe fn binn_size(item: Raw) -> i32 {
    unsafe { bytes(item) }.map_or(0, |x| x.len() as i32)
}

unsafe fn input<'a>(kind: i32, ptr: *const u8, size: i32) -> Option<Value<'a>> {
    if size < 0 {
        return None;
    }
    if ptr.is_null() {
        return match (kind, size) {
            (BLOB, 0) => Some(Value::Blob(&[])),
            (STRING, 0) => Some(Value::Text(&[])),
            _ => None,
        };
    }
    macro_rules! load {
        ($t:ty) => {
            unsafe { ptr.cast::<$t>().read_unaligned() }
        };
    }
    Some(match kind {
        0x20 => Value::Integer(load!(u8).into()),
        0x21 => Value::Integer(load!(i8).into()),
        0x40 => Value::Integer(load!(u16).into()),
        0x41 => Value::Integer(load!(i16).into()),
        0x60 => Value::Integer(load!(u32).into()),
        0x61 => Value::Integer(load!(i32).into()),
        0x80 => Value::Integer(load!(u64).into()),
        0x81 => Value::Integer(load!(i64).into()),
        0x62 => Value::Single(load!(f32)),
        0x82 => Value::Double(load!(f64)),
        BOOL => Value::Boolean(load!(i32) != 0),
        STRING if size == 0 => Value::Text(unsafe { CStr::from_ptr(ptr.cast()) }.to_bytes()),
        STRING => Value::Text(unsafe { std::slice::from_raw_parts(ptr, size as usize) }),
        BLOB => Value::Blob(unsafe { std::slice::from_raw_parts(ptr, size as usize) }),
        LIST | OBJECT => {
            let doc = Group::from_bytes(unsafe { std::slice::from_raw_parts(ptr, size as usize) })?;
            if i32::from(doc.kind) != kind {
                return None;
            }
            Value::Group(doc)
        }
        _ => return None,
    })
}

unsafe fn append(item: Raw, key: Option<&[u8]>, kind: i32, ptr: *const u8, size: i32) -> i32 {
    if item.is_null() || unsafe { item.read() } != OWNED {
        return 0;
    }
    let Some(value) = (unsafe { input(kind, ptr, size) }) else {
        return 0;
    };
    let writer = unsafe { &mut *item.cast::<Writer>() };
    // Signed single bytes are never compressed. A positive i64 too
    // large for u32 also keeps its original tag.
    let preserve_signed =
        kind == 0x21 || (kind == 0x81 && matches!(value, Value::Integer(4294967296..)));
    i32::from(writer.data.append(key, value, preserve_signed))
}

pub(crate) unsafe fn binn_list_add(item: Raw, kind: i32, ptr: *const u8, size: i32) -> i32 {
    unsafe { append(item, None, kind, ptr, size) }
}

pub(crate) unsafe fn binn_object_set(
    item: Raw,
    key: *const c_char,
    kind: i32,
    ptr: *const u8,
    size: i32,
) -> i32 {
    if key.is_null() {
        return 0;
    }
    let key = unsafe { CStr::from_ptr(key) }.to_bytes();
    unsafe { append(item, Some(key), kind, ptr, size) }
}

// Getters clear their destination on absence or a failed conversion.
// Only a successful read changes the separate byte count.
unsafe fn output(value: Option<Value<'_>>, kind: i32, out: Raw, size: *mut i32) -> i32 {
    if out.is_null() {
        return 0;
    }
    let mut n = 0;
    macro_rules! number {
        ($t:ty) => {{
            let result = if let Some(Value::Integer(x)) = value {
                <$t>::try_from(x).ok()
            } else {
                None
            };
            unsafe {
                out.cast::<$t>().write_unaligned(result.unwrap_or_default());
            }
            result.is_some()
        }};
    }
    let ok = match kind {
        0x20 => number!(u8),
        0x21 => number!(i8),
        0x40 => number!(u16),
        0x41 => number!(i16),
        0x60 => number!(u32),
        0x61 => number!(i32),
        0x80 => number!(u64),
        0x81 => number!(i64),
        0x62 => {
            let result = match value {
                Some(Value::Single(x)) => Some(x),
                Some(Value::Double(x)) => Some(x as f32),
                _ => None,
            };
            unsafe {
                out.cast::<f32>()
                    .write_unaligned(result.unwrap_or_default());
            }
            result.is_some()
        }
        0x82 => {
            let result = match value {
                Some(Value::Single(x)) => Some(x as f64),
                Some(Value::Double(x)) => Some(x),
                _ => None,
            };
            unsafe {
                out.cast::<f64>()
                    .write_unaligned(result.unwrap_or_default());
            }
            result.is_some()
        }
        BOOL => {
            unsafe {
                out.cast::<i32>()
                    .write_unaligned(i32::from(matches!(value, Some(Value::Boolean(true)))))
            };
            matches!(value, Some(Value::Boolean(_)))
        }
        STRING | BLOB | LIST | OBJECT => {
            let result = match (kind, value) {
                (STRING, Some(Value::Text(span))) | (BLOB, Some(Value::Blob(span))) => Some(span),
                (_, Some(Value::Group(doc))) if i32::from(doc.kind) == kind => Some(doc.bytes),
                _ => None,
            };
            let ptr = result.map_or(null_mut(), |s| {
                n = s.len() as i32;
                s.as_ptr().cast_mut()
            });
            unsafe {
                out.cast::<Raw>().write_unaligned(ptr);
            }
            result.is_some()
        }
        _ => false,
    };
    if ok && !size.is_null() {
        unsafe {
            size.write_unaligned(n);
        }
    }
    ok.into()
}

pub(crate) unsafe fn binn_list_get(
    item: Raw,
    pos: i32,
    kind: i32,
    out: Raw,
    size: *mut i32,
) -> i32 {
    let value = unsafe { group(item) }
        .filter(|x| x.kind == LIST as u8 && pos > 0)
        .and_then(|x| x.values().nth(pos as usize - 1));
    unsafe { output(value, kind, out, size) }
}

pub(crate) unsafe fn binn_object_get(
    item: Raw,
    key: *const c_char,
    kind: i32,
    out: Raw,
    size: *mut i32,
) -> i32 {
    let value = unsafe { group(item) }.and_then(|x| {
        if key.is_null() {
            None
        } else {
            x.field(unsafe { CStr::from_ptr(key) }.to_bytes())
        }
    });
    unsafe { output(value, kind, out, size) }
}
