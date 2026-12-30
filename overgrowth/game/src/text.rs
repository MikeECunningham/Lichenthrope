//! Byte-oriented operations on SDK text. Filenames, user-entered text and
//! script buffers need not be UTF-8 and a script string may contain NUL.
//! Allocate directly into the final SDK object. The representation-specific
//! allocation, in-place growth and ownership operations live in buffer.rs.
#[path = "text/buffer.rs"]
mod buffer;
pub use buffer::Buffer as EngineText;
pub(crate) use buffer::ScriptText;
#[path = "text/edit.rs"]
pub(crate) mod edit;
use crate::Ptr;
pub(crate) use buffer::{append_n, copy, destroy, from_bytes, move_to, replace};
use buffer::{lich_std_assign, lich_std_create, lich_std_string};
use std::ffi::CStr;

const NPOS: u64 = u64::MAX;

/// Read a fixed-width metadata field without exposing its unused tail.
/// The field need not be UTF-8 or end in a terminator if completely full.
///
/// # Safety
/// The owner keeps a field of N bytes live during the call. Bytes up to
/// and including the first zero, or all N bytes if full, are initialized.
#[inline]
pub(crate) unsafe fn with_fixed<const N: usize, R>(p: Ptr, f: impl FnOnce(&[u8]) -> R) -> R {
    // SAFETY: the bounded scan stops at the first NUL. Only the initialized
    // prefix is borrowed and its lifetime cannot escape through the result.
    unsafe {
        let len = libc::strnlen(p.cast(), N);
        f(std::slice::from_raw_parts(p, len))
    }
}

// Match the engine's byte-oriented numeric parser, including EOF.
pub(crate) fn digit(byte: i32) -> i32 {
    i32::from((48..=57).contains(&byte))
}

// SAFETY: callers hold the object alive and unchanged for this operation.
// Mutating functions use raw spans to allow self-assignment and self-append.
#[inline]
pub(crate) unsafe fn bytes<'a>(s: Ptr) -> &'a [u8] {
    unsafe { (&*s.cast::<ScriptText>()).bytes() }
}
#[inline]
unsafe fn literal<'a>(p: Ptr) -> &'a [u8] {
    unsafe { CStr::from_ptr(p.cast()).to_bytes() }
}

// strmtch compares the two terminated strings even for a counted SDK
// string. In particular, bytes after an embedded NUL do not participate.
pub(crate) unsafe extern "C" fn matching<const LEFT: bool, const RIGHT: bool>(
    a: Ptr,
    b: Ptr,
) -> bool {
    unsafe fn field<'a, const COUNTED: bool>(p: Ptr) -> &'a [u8] {
        if COUNTED {
            unsafe { bytes(p) }
                .split(|&c| c == 0)
                .next()
                .unwrap_or_default()
        } else {
            unsafe { literal(p) }
        }
    }
    unsafe { field::<LEFT>(a) == field::<RIGHT>(b) }
}

pub(crate) unsafe extern "C" fn empty(out: Ptr) {
    unsafe { lich_std_create(out, std::ptr::null(), 0) }
}
pub(crate) unsafe extern "C" fn from_c(out: Ptr, p: Ptr) {
    unsafe { lich_std_create(out, p, literal(p).len()) }
}
pub(crate) unsafe extern "C" fn clear(out: Ptr) {
    unsafe { lich_std_assign(out, std::ptr::null(), 0) }
}
pub(crate) unsafe extern "C" fn assign(out: Ptr, src: Ptr) -> Ptr {
    if out != src {
        unsafe {
            let s = lich_std_string(src);
            lich_std_assign(out, s.data, s.len)
        }
    }
    out
}
pub(crate) unsafe extern "C" fn assign_c(out: Ptr, p: Ptr) -> Ptr {
    unsafe { lich_std_assign(out, p, literal(p).len()) }
    out
}
pub(crate) unsafe extern "C" fn assign_n(out: Ptr, p: Ptr, n: u64) -> Ptr {
    unsafe { lich_std_assign(out, p, n as usize) }
    out
}
pub(crate) unsafe extern "C" fn append(out: Ptr, p: Ptr) -> Ptr {
    unsafe {
        let b = lich_std_string(p);
        append_n(out, b.data.cast_mut(), b.len as u64)
    }
}
pub(crate) unsafe extern "C" fn append_c(out: Ptr, p: Ptr) -> Ptr {
    unsafe { append_n(out, p, literal(p).len() as u64) }
}
pub(crate) unsafe extern "C" fn append_byte(out: Ptr, mut c: i8) -> Ptr {
    unsafe { append_n(out, (&raw mut c).cast(), 1) }
}

pub(crate) unsafe extern "C" fn equal(a: Ptr, b: Ptr) -> bool {
    unsafe { bytes(a) == bytes(b) }
}
pub(crate) unsafe extern "C" fn equal_c(a: Ptr, b: Ptr) -> bool {
    unsafe { bytes(a) == literal(b) }
}
pub(crate) unsafe extern "C" fn different(a: Ptr, b: Ptr) -> bool {
    unsafe { !equal(a, b) }
}
pub(crate) unsafe extern "C" fn different_c(a: Ptr, b: Ptr) -> bool {
    unsafe { !equal_c(a, b) }
}

fn part(s: &[u8], start: u64, count: u64) -> &[u8] {
    let rest = s.get(start as usize..).unwrap_or_default();
    &rest[..rest.len().min(count as usize)]
}
pub(crate) unsafe extern "C" fn substring(out: Ptr, s: Ptr, start: u64, n: u64) {
    unsafe {
        let b = part(bytes(s), start, n);
        lich_std_create(out, b.as_ptr(), b.len())
    }
}
pub(crate) unsafe extern "C" fn suffix(out: Ptr, s: Ptr, start: u64) {
    unsafe { substring(out, s, start, NPOS) }
}

// compare() follows char_traits<char> (unsigned bytes, then clamped
// length difference). Its value can be used as an integer, not just a sign.
fn compare(a: &[u8], b: &[u8]) -> i32 {
    for (&x, &y) in a.iter().zip(b) {
        if x != y {
            return i32::from(x) - i32::from(y);
        }
    }
    (a.len() as i64 - b.len() as i64).clamp(i32::MIN as i64, i32::MAX as i64) as i32
}
pub(crate) unsafe extern "C" fn compare_c(s: Ptr, start: u64, n: u64, b: Ptr) -> i32 {
    unsafe { compare(part(bytes(s), start, n), literal(b)) }
}
pub(crate) unsafe extern "C" fn compare_part(s: Ptr, start: u64, n: u64, b: Ptr) -> i32 {
    unsafe { compare(part(bytes(s), start, n), bytes(b)) }
}

fn search(h: &[u8], n: &[u8], at: u64, last: bool) -> u64 {
    let Some(rest) = h.get(at as usize..) else {
        return NPOS;
    };
    if n.is_empty() {
        return if last { h.len() as u64 } else { at };
    }
    let mut matches = rest.windows(n.len());
    let index = if last {
        matches.rposition(|w| w == n)
    } else {
        matches.position(|w| w == n)
    };
    index.map_or(NPOS, |i| at + i as u64)
}
pub(crate) unsafe extern "C" fn find(s: Ptr, p: Ptr) -> u64 {
    unsafe { find_at(s, p, 0) }
}
pub(crate) unsafe extern "C" fn find_at(s: Ptr, p: Ptr, at: u64) -> u64 {
    unsafe { search(bytes(s), bytes(p), at, false) }
}
pub(crate) unsafe extern "C" fn find_c(s: Ptr, p: Ptr) -> u64 {
    unsafe { search(bytes(s), literal(p), 0, false) }
}
pub(crate) unsafe extern "C" fn find_c_at(s: Ptr, p: Ptr, at: u64) -> u64 {
    unsafe { search(bytes(s), literal(p), at, false) }
}
pub(crate) unsafe extern "C" fn byte_at(s: Ptr, c: i8, at: u64) -> u64 {
    unsafe { search(bytes(s), &[c as u8], at, false) }
}
pub(crate) unsafe extern "C" fn first_byte(s: Ptr, c: i8) -> u64 {
    unsafe { byte_at(s, c, 0) }
}
pub(crate) unsafe extern "C" fn last_byte(s: Ptr, c: i8) -> u64 {
    unsafe { search(bytes(s), &[c as u8], 0, true) }
}
pub(crate) unsafe extern "C" fn first_of(s: Ptr, set: Ptr) -> u64 {
    unsafe {
        let x = literal(set);
        bytes(s)
            .iter()
            .position(|v| x.contains(v))
            .map_or(NPOS, |n| n as u64)
    }
}
pub(crate) unsafe extern "C" fn last_of(s: Ptr, set: Ptr) -> u64 {
    unsafe {
        let x = literal(set);
        bytes(s)
            .iter()
            .rposition(|v| x.contains(v))
            .map_or(NPOS, |n| n as u64)
    }
}
pub(crate) unsafe extern "C" fn first_except(s: Ptr, set: Ptr) -> u64 {
    unsafe { except_at(s, set, 0) }
}
pub(crate) unsafe extern "C" fn except_at(s: Ptr, set: Ptr, at: u64) -> u64 {
    unsafe {
        let x = literal(set);
        part(bytes(s), at, NPOS)
            .iter()
            .position(|v| !x.contains(v))
            .map_or(NPOS, |n| at + n as u64)
    }
}

// A stringstream or diagnostic ostream owns its own number formatting.
// It is not a LogData record. Preserve the active stream state, including
// the precision and formatting flags on either side of this insertion.
pub(crate) unsafe fn stream_vec3(stream: Ptr, vector: Ptr) -> Ptr {
    use crate::{
        c_text,
        sdk::{basic_ostream_append_v3 as number, std_append as literal},
    };
    unsafe {
        let [x, y, z] = vector.cast::<[f32; 3]>().read();
        let mut out = literal(stream, c_text(c"vec3("));
        for (i, component) in [x, y, z].into_iter().enumerate() {
            if i > 0 {
                out = literal(out, c_text(c", "));
            }
            out = number(out, component);
        }
        literal(out, c_text(c")"))
    }
}

/// The level reader passes contiguous byte iterators, not C strings.
/// Embedded zeroes belong to the record. Both iterators can be null for
/// an empty field, so avoid pointer subtraction on an empty allocation.
unsafe fn bounds(first: Ptr, last: Ptr) -> (Ptr, usize) {
    let (start, end) = unsafe { (first.cast::<Ptr>().read(), last.cast::<Ptr>().read()) };
    let len = end
        .addr()
        .checked_sub(start.addr())
        .expect("reversed byte range");
    (start, len)
}
pub(crate) unsafe fn from_iterators(out: Ptr, first: Ptr, last: Ptr) {
    unsafe {
        let (data, n) = bounds(first, last);
        lich_std_create(out, data, n);
    }
}
pub(crate) unsafe fn assign_iterators(out: Ptr, first: Ptr, last: Ptr) -> Ptr {
    unsafe {
        let (data, n) = bounds(first, last);
        lich_std_assign(out, data, n);
    }
    out
}
pub(crate) unsafe fn assign_part(out: Ptr, s: Ptr, start: u64, n: u64) -> Ptr {
    unsafe {
        let b = part(bytes(s), start, n);
        lich_std_assign(out, b.as_ptr(), b.len());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fixed_field_respects_its_boundary_and_short_names() {
        let mut data = *b"abc!\0";
        // SAFETY: three fully initialized bytes followed by a separate field.
        unsafe {
            assert_eq!(with_fixed::<3, _>(data.as_mut_ptr(), <[u8]>::to_vec), b"abc");
            data[1] = 0;
            assert_eq!(with_fixed::<3, _>(data.as_mut_ptr(), <[u8]>::to_vec), b"a");
        }
    }

    #[test]
    fn script_folder_draft_works_at_odd_word_offsets() {
        // A 32-bit argument can precede a string on the script stack.
        let mut words = [0_u64; 5];
        let address = words.as_mut_ptr().cast::<u8>().wrapping_add(4);
        assert_eq!(address.addr() % 8, 4);
        let path = b"D:/Steam Library/steamapps/workshop/content/25000";
        // SAFETY: The stack slot has 36 bytes left, aligned for ScriptText.
        // It stays in place until destroy releases any heap allocation.
        unsafe {
            let text = ScriptText::create(address.cast(), b"Mods");
            assert_eq!(bytes(address), b"Mods");
            (*text).set(path);
            assert_eq!(bytes(address), path);
            buffer::reserve(address, 256);
            assert_eq!((*text).bytes(), path);
            destroy(address);
        }
    }

    #[test]
    fn counted_ranges_and_packet_storage_preserve_zeros() {
        let mut data = [0u8; 257];
        for i in 0..128 {
            data[2 * i] = i as u8;
        }
        let mut raw = [0usize; 4];
        let value = raw.as_mut_ptr().cast();
        for n in [0, 1, 15, 16, 17, 128, 257] {
            unsafe {
                let mut a = if n == 0 {
                    std::ptr::null_mut()
                } else {
                    data.as_mut_ptr()
                };
                let mut b = a.wrapping_add(n);
                let (first, last) = ((&raw mut a).cast(), (&raw mut b).cast());
                from_iterators(value, first, last);
                assert_eq!(bytes(value), &data[..n]);
                destroy(value);
                buffer::repeated(value, n as u64, -1);
                assert_eq!(bytes(value), &vec![255; n]);
                assert_eq!(view_end(value), 0);
                assign_iterators(value, first, last);
                assert_eq!(bytes(value), &data[..n]);
                let at = n / 2;
                assign_part(value, value, at as u64, NPOS);
                assert_eq!(bytes(value), &data[at..n]);
                destroy(value);
            }
        }
        unsafe fn view_end(value: Ptr) -> u8 {
            unsafe {
                let data = lich_std_string(value);
                data.data.add(data.len).read()
            }
        }
    }

    #[test]
    fn allocated_and_inline_strings_survive_aliasing_move_and_destruction() {
        use crate::storage::Storage;
        for n in [0usize, 1, 15, 16, 47, 4096] {
            let mut data = vec![b'x'; n];
            if n > 0 {
                data[n / 2] = 0;
            }
            let a = std::pin::pin!(Storage::<32>::new(Some(destroy)));
            let b = std::pin::pin!(Storage::<32>::new(Some(destroy)));
            let c = std::pin::pin!(Storage::<32>::new(Some(destroy)));
            unsafe {
                let a = a.create(|dst| from_bytes(dst, data.as_mut_ptr(), n as u64));
                assert_eq!(assign(a, a), a);
                assert_eq!(bytes(a), data);
                let b = b.create(|dst| copy(dst, a));
                assert!(equal(a, b));
                assert_eq!(append(a, a), a);
                assert_eq!(bytes(a), data.repeat(2));
                let c = c.create(|dst| move_to(dst, a));
                assert_eq!(bytes(c), data.repeat(2));
                assert_eq!(bytes(b), data);
                let span = lich_std_string(c);
                if n != 0 {
                    assign_n(c, span.data.add(n).cast_mut(), n as u64);
                }
                assert!(equal(c, b));
                replace(a, b);
                assert_eq!(bytes(a), data);
                clear(a);
                assert!(bytes(a).is_empty());
            }
        }
    }
    #[test]
    fn search_is_in_bytes_and_keeps_embedded_nuls() {
        let text = b"\xffr\0rabbit";
        assert_eq!(search(text, b"\0r", 0, false), 2);
        assert_eq!(search(text, b"r", 0, true), 3);
        assert_eq!(search(text, b"r", 4, false), NPOS);
        assert_eq!(search(text, b"", 9, false), 9);
        assert_eq!(search(text, b"", 10, false), NPOS);
        assert_eq!(search(b"", b"", 0, true), 0);
        assert_eq!(search(b"a", b"aa", 0, true), NPOS);
        assert_eq!(search(b"aaa", b"aa", 0, true), 1);
    }
    #[test]
    fn substring_count_may_mean_the_whole_remaining_buffer() {
        assert_eq!(part(b"abc", 1, NPOS), b"bc");
        assert_eq!(part(b"abc", 3, 1), b"");
        assert_eq!(part(b"abc", 1, 0), b"");
        assert_eq!(compare(&[0xff], &[0x80]), 127);
        assert_eq!(compare(b"abc", b"abcdef"), -3);
    }
}
