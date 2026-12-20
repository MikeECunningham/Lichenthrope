//! Altered Rust implementation of AngelScript 2.32 as_string.cpp.
//! Copyright Andreas Jonsson. See ../LICENSE for the original notice.
//!
//! An SDK string owns bytes, which need not be UTF-8 and can include zeroes.
//! Eleven bytes plus a terminator fit inside the object. The length alone
//! determines which member of the union is live. Never keep a Rust reference
//! to a string across reallocation, a plugin callback, or a move.
use super::{NULL, Ptr, as_memory, as_string_util::compare};
use std::{ffi::CStr, ptr};

const SHORT: usize = 11;
#[repr(C)]
union Bytes {
    local: [u8; SHORT + 1],
    dynamic: Ptr,
}
#[repr(C)]
struct Text {
    len: u32,
    bytes: Bytes,
}
#[repr(C)]
struct View {
    fixed: Ptr,
    len: usize,
    owner: Ptr,
}
const _: () = {
    assert!(size_of::<Text>() == 24 && align_of::<Text>() == 8);
    assert!(std::mem::offset_of!(Text, bytes) == 8);
    assert!(size_of::<View>() == 24);
};

unsafe fn size(s: Ptr) -> usize {
    unsafe { s.cast::<u32>().read() as usize }
}
unsafe fn storage(s: Ptr) -> Ptr {
    unsafe { (&raw mut (*s.cast::<Text>()).bytes).cast() }
}
unsafe fn data(s: Ptr) -> Ptr {
    unsafe {
        let place = storage(s);
        if size(s) <= SHORT {
            place
        } else {
            place.cast::<Ptr>().read()
        }
    }
}
unsafe fn c_length(p: Ptr) -> usize {
    if p.is_null() {
        0
    } else {
        unsafe { CStr::from_ptr(p.cast()).count_bytes() }
    }
}

// Return false without modifying the previous value if allocation fails.
// Never truncate a length to the SDK's narrower field.
unsafe fn resize(s: Ptr, len: usize, keep: bool) -> bool {
    unsafe {
        let Ok(count) = u32::try_from(len) else {
            return false;
        };
        let old_len = size(s);
        let old = data(s);
        let dst = if len > SHORT && len > old_len {
            let heap = as_memory::allocate(len as u64 + 1);
            if heap.is_null() {
                return false;
            }
            if keep {
                heap.copy_from_nonoverlapping(old, old_len);
            }
            storage(s).cast::<Ptr>().write(heap);
            heap
        } else if len <= SHORT && old_len > SHORT {
            let local = storage(s);
            if keep {
                local.copy_from_nonoverlapping(old, len);
            }
            local
        } else {
            old
        };
        if old_len > SHORT && dst != old {
            as_memory::release(old);
        }
        s.cast::<u32>().write(count);
        dst.add(len).write(0);
        true
    }
}

#[unsafe(export_name = "_ZN9asCStringC1Ev")]
pub(crate) unsafe extern "C" fn init(s: Ptr) {
    unsafe {
        s.cast::<u32>().write(0);
        storage(s).write(0);
    }
}
#[unsafe(export_name = "_ZN9asCStringD1Ev")]
pub(crate) unsafe extern "C" fn destroy(s: Ptr) {
    unsafe {
        if size(s) > SHORT {
            let block = data(s);
            if !block.is_null() {
                as_memory::release(block);
            }
        }
    }
}
#[unsafe(export_name = "_ZN9asCStringC1EPKcm")]
pub(crate) unsafe extern "C" fn from_bytes(s: Ptr, src: Ptr, len: u64) {
    unsafe {
        init(s);
        assign(s, src, len);
    }
}
#[unsafe(export_name = "_ZN9asCStringC1EPKc")]
pub(crate) unsafe extern "C" fn from_c(s: Ptr, src: Ptr) {
    unsafe {
        from_bytes(s, src, c_length(src) as u64);
    }
}
#[unsafe(export_name = "_ZN9asCStringC1Ec")]
unsafe extern "C" fn from_char(s: Ptr, mut byte: i8) {
    unsafe {
        from_bytes(s, (&raw mut byte).cast(), 1);
    }
}
#[unsafe(export_name = "_ZN9asCStringC1ERKS_")]
pub(crate) unsafe extern "C" fn copy(s: Ptr, src: Ptr) {
    unsafe {
        from_bytes(s, data(src), size(src) as u64);
    }
}
#[unsafe(export_name = "_ZN9asCStringC1EOS_")]
pub(crate) unsafe extern "C" fn take(s: Ptr, src: Ptr) {
    unsafe {
        let n = size(src);
        s.cast::<u32>().write(n as u32);
        if n <= SHORT {
            storage(s).copy_from_nonoverlapping(storage(src), n);
            storage(s).add(n).write(0);
        } else {
            storage(s).cast::<Ptr>().write(data(src));
        }
        storage(src).cast::<Ptr>().write(NULL);
        src.cast::<u32>().write(0);
    }
}

// The Itanium ABI distinguishes constructing the complete object (C1)
// from constructing a base subobject (C2). This type has no bases.
#[unsafe(export_name = "_ZN9asCStringC2Ev")]
unsafe extern "C" fn base(s: Ptr) {
    unsafe { init(s) }
}
#[unsafe(export_name = "_ZN9asCStringC2EPKcm")]
unsafe extern "C" fn base_bytes(s: Ptr, src: Ptr, len: u64) {
    unsafe { from_bytes(s, src, len) }
}
#[unsafe(export_name = "_ZN9asCStringC2EPKc")]
unsafe extern "C" fn base_c(s: Ptr, src: Ptr) {
    unsafe { from_c(s, src) }
}
#[unsafe(export_name = "_ZN9asCStringC2Ec")]
unsafe extern "C" fn base_char(s: Ptr, byte: i8) {
    unsafe { from_char(s, byte) }
}
#[unsafe(export_name = "_ZN9asCStringC2ERKS_")]
unsafe extern "C" fn base_copy(s: Ptr, src: Ptr) {
    unsafe { copy(s, src) }
}
#[unsafe(export_name = "_ZN9asCStringC2EOS_")]
unsafe extern "C" fn base_move(s: Ptr, src: Ptr) {
    unsafe { take(s, src) }
}
#[unsafe(export_name = "_ZN9asCStringD2Ev")]
unsafe extern "C" fn drop_base(s: Ptr) {
    unsafe { destroy(s) }
}

#[unsafe(export_name = "_ZN9asCString9AddressOfEv")]
pub(crate) unsafe extern "C" fn address(s: Ptr) -> Ptr {
    unsafe { data(s) }
}
#[unsafe(export_name = "_ZNK9asCString9AddressOfEv")]
pub(crate) unsafe extern "C" fn address_const(s: Ptr) -> Ptr {
    unsafe { data(s) }
}
#[unsafe(export_name = "_ZN9asCStringixEm")]
pub(crate) unsafe extern "C" fn at(s: Ptr, i: u64) -> Ptr {
    unsafe { data(s).add(i as usize) }
}
#[unsafe(export_name = "_ZNK9asCStringixEm")]
pub(crate) unsafe extern "C" fn at_const(s: Ptr, i: u64) -> Ptr {
    unsafe { at(s, i) }
}
#[unsafe(export_name = "_ZNK9asCString9GetLengthEv")]
pub(crate) unsafe extern "C" fn length(s: Ptr) -> u64 {
    unsafe { size(s) as u64 }
}
#[unsafe(export_name = "_ZN9asCString9SetLengthEm")]
pub(crate) unsafe extern "C" fn set_length(s: Ptr, len: u64) {
    unsafe {
        resize(s, len as usize, true);
    }
}
#[unsafe(export_name = "_ZN9asCString8AllocateEmb")]
unsafe extern "C" fn allocate(s: Ptr, len: u64, keep: bool) {
    unsafe {
        resize(s, len as usize, keep);
    }
}
#[unsafe(export_name = "_ZN9asCString17RecalculateLengthEv")]
unsafe extern "C" fn remeasure(s: Ptr) -> u64 {
    unsafe {
        set_length(s, c_length(data(s)) as u64);
        length(s)
    }
}

// A const char* argument may point into the destination, e.g. when appending
// the current value to itself. Keep an offset instead of a dangling pointer.
unsafe fn inside(s: Ptr, src: Ptr, count: usize) -> Option<usize> {
    unsafe {
        let offset = src.addr().checked_sub(data(s).addr())?;
        (offset.checked_add(count)? <= size(s)).then_some(offset)
    }
}
#[unsafe(export_name = "_ZN9asCString6AssignEPKcm")]
pub(crate) unsafe extern "C" fn assign(s: Ptr, src: Ptr, n: u64) {
    unsafe {
        let n = n as usize;
        if n != 0 && inside(s, src, n).is_some() {
            ptr::copy(src, data(s), n);
            resize(s, n, true);
        } else if resize(s, n, false) && n != 0 {
            ptr::copy(src, data(s), n);
        }
    }
}
#[unsafe(export_name = "_ZN9asCStringaSEPKc")]
pub(crate) unsafe extern "C" fn assign_c(s: Ptr, src: Ptr) -> Ptr {
    unsafe {
        assign(s, src, c_length(src) as u64);
    }
    s
}
#[unsafe(export_name = "_ZN9asCStringaSERKS_")]
pub(crate) unsafe extern "C" fn assign_copy(s: Ptr, src: Ptr) -> Ptr {
    unsafe {
        assign(s, data(src), length(src));
    }
    s
}
#[unsafe(export_name = "_ZN9asCStringaSEOS_")]
pub(crate) unsafe extern "C" fn assign_move(s: Ptr, src: Ptr) -> Ptr {
    if s != src {
        unsafe {
            destroy(s);
            take(s, src);
        }
    }
    s
}
#[unsafe(export_name = "_ZN9asCStringaSEc")]
unsafe extern "C" fn assign_char(s: Ptr, mut ch: i8) -> Ptr {
    unsafe {
        assign(s, (&raw mut ch).cast(), 1);
    }
    s
}
#[unsafe(export_name = "_ZN9asCString11ConcatenateEPKcm")]
pub(crate) unsafe extern "C" fn append(s: Ptr, src: Ptr, n: u64) {
    unsafe {
        if n == 0 {
            return;
        }
        let n = n as usize;
        let start = size(s);
        let Some(len) = start.checked_add(n) else {
            return;
        };
        let offset = inside(s, src, n);
        if resize(s, len, true) {
            let dst = data(s);
            let bytes = offset.map_or(src, |i| dst.add(i));
            ptr::copy(bytes, dst.add(start), n);
        }
    }
}
#[unsafe(export_name = "_ZN9asCStringpLEPKc")]
pub(crate) unsafe extern "C" fn append_c(s: Ptr, src: Ptr) -> Ptr {
    unsafe {
        append(s, src, c_length(src) as u64);
    }
    s
}
#[unsafe(export_name = "_ZN9asCStringpLERKS_")]
pub(crate) unsafe extern "C" fn append_string(s: Ptr, src: Ptr) -> Ptr {
    unsafe {
        append(s, data(src), length(src));
    }
    s
}
#[unsafe(export_name = "_ZN9asCStringpLEc")]
unsafe extern "C" fn append_char(s: Ptr, mut ch: i8) -> Ptr {
    unsafe {
        append(s, (&raw mut ch).cast(), 1);
    }
    s
}

// A nontrivial return value uses the first register as the destination.
// Return the same address in RAX as required by the system ABI.
#[unsafe(export_name = "_ZplRK9asCStringS1_")]
unsafe extern "C" fn plus(out: Ptr, a: Ptr, b: Ptr) -> Ptr {
    unsafe {
        copy(out, a);
        append_string(out, b)
    }
}
#[unsafe(export_name = "_ZplPKcRK9asCString")]
unsafe extern "C" fn plus_left(out: Ptr, a: Ptr, b: Ptr) -> Ptr {
    unsafe {
        from_c(out, a);
        append_string(out, b)
    }
}
#[unsafe(export_name = "_ZplRK9asCStringPKc")]
unsafe extern "C" fn plus_right(out: Ptr, a: Ptr, b: Ptr) -> Ptr {
    unsafe {
        copy(out, a);
        append_c(out, b)
    }
}
#[unsafe(export_name = "_ZNK9asCString9SubStringEmm")]
unsafe extern "C" fn substring(out: Ptr, s: Ptr, start: u64, count: u64) -> Ptr {
    unsafe {
        let n = length(s);
        if start >= n || count == 0 {
            init(out);
        } else {
            from_bytes(out, data(s).add(start as usize), count.min(n - start));
        }
    }
    out
}

#[unsafe(export_name = "_ZNK9asCString8FindLastEPKcPi")]
unsafe extern "C" fn find_last(s: Ptr, pattern: Ptr, times: Ptr) -> i32 {
    unsafe {
        let mut count = 0;
        let mut last = -1;
        let needle = CStr::from_ptr(pattern.cast()).to_bytes();
        if !needle.is_empty() {
            // The original strstr loop advances by one, so count overlapping
            // matches and stop at an embedded terminator.
            let haystack = CStr::from_ptr(data(s).cast()).to_bytes();
            for (i, window) in haystack.windows(needle.len()).enumerate() {
                if window == needle {
                    count += 1;
                    last = i as i32;
                }
            }
        }
        if !times.is_null() {
            times.cast::<i32>().write(count);
        }
        last
    }
}

#[unsafe(export_name = "_ZNK9asCString7CompareEPKcm")]
unsafe extern "C" fn cmp_bytes(a: Ptr, b: Ptr, n: u64) -> i32 {
    unsafe { compare(data(a), length(a), b, n) }
}
#[unsafe(export_name = "_ZNK9asCString7CompareEPKc")]
pub(crate) unsafe extern "C" fn cmp_c(a: Ptr, b: Ptr) -> i32 {
    unsafe { cmp_bytes(a, b, c_length(b) as u64) }
}
#[unsafe(export_name = "_ZNK9asCString7CompareERKS_")]
pub(crate) unsafe extern "C" fn cmp(a: Ptr, b: Ptr) -> i32 {
    unsafe { cmp_bytes(a, data(b), length(b)) }
}
#[unsafe(export_name = "_ZeqRK9asCStringPKc")]
pub(crate) unsafe extern "C" fn eq_c(a: Ptr, b: Ptr) -> bool {
    unsafe { cmp_c(a, b) == 0 }
}
#[unsafe(export_name = "_ZneRK9asCStringPKc")]
pub(crate) unsafe extern "C" fn ne_c(a: Ptr, b: Ptr) -> bool {
    unsafe { !eq_c(a, b) }
}
#[unsafe(export_name = "_ZeqRK9asCStringS1_")]
pub(crate) unsafe extern "C" fn eq(a: Ptr, b: Ptr) -> bool {
    unsafe { cmp(a, b) == 0 }
}
#[unsafe(export_name = "_ZneRK9asCStringS1_")]
pub(crate) unsafe extern "C" fn ne(a: Ptr, b: Ptr) -> bool {
    unsafe { !eq(a, b) }
}
#[unsafe(export_name = "_ZeqPKcRK9asCString")]
unsafe extern "C" fn c_eq(a: Ptr, b: Ptr) -> bool {
    unsafe { eq_c(b, a) }
}
#[unsafe(export_name = "_ZnePKcRK9asCString")]
unsafe extern "C" fn c_ne(a: Ptr, b: Ptr) -> bool {
    unsafe { !eq_c(b, a) }
}
#[unsafe(export_name = "_ZltRK9asCStringS1_")]
unsafe extern "C" fn lt(a: Ptr, b: Ptr) -> bool {
    unsafe { cmp(a, b) < 0 }
}

unsafe extern "C" {
    fn snprintf(dst: Ptr, capacity: usize, format: Ptr, ...) -> i32;
    fn vsnprintf(dst: Ptr, capacity: u64, format: Ptr, va_list: Ptr) -> i32;
}

// The printer advances va_list. Copy its SysV offsets and pointers on
// every pass, including the second pass after a short stack buffer.
// The caller may reference the current string in any argument.
crate::variadic::entry!("_ZN9asCString6FormatEPKcz", format);
unsafe extern "C" fn format(s: Ptr, pattern: Ptr, args: Ptr) -> u64 {
    unsafe {
        formatted(s, |dst, n| {
            #[cfg(windows)]
            let input = args;
            #[cfg(unix)]
            let mut cursor = args.cast::<[u64; 3]>().read();
            #[cfg(unix)]
            let input = cursor.as_mut_ptr().cast();
            vsnprintf(dst, n as u64, pattern, input)
        })
    }
}

unsafe fn formatted(s: Ptr, mut write: impl FnMut(Ptr, usize) -> i32) -> u64 {
    unsafe {
        let mut local = [0u8; 1024];
        let result = write(local.as_mut_ptr(), local.len());
        if result < 0 {
            return 0;
        }
        let n = result as u64;
        if n < local.len() as u64 {
            assign(s, local.as_mut_ptr(), n);
        } else {
            let heap = as_memory::allocate(n + 1);
            if heap.is_null() {
                return 0;
            }
            if write(heap, n as usize + 1) != result {
                as_memory::release(heap);
                return 0;
            }
            destroy(s);
            storage(s).cast::<Ptr>().write(heap);
            s.cast::<u32>().write(n as u32);
        }
        length(s)
    }
}

// Views reference either a fixed range or the string object. Re-read the
// owner's current pointer on every access, including after a heap transition.
#[unsafe(export_name = "_ZN16asCStringPointerC1EPKcm")]
unsafe extern "C" fn view(v: Ptr, fixed: Ptr, n: u64) {
    unsafe {
        v.cast::<View>().write(View {
            fixed,
            len: n as usize,
            owner: NULL,
        });
    }
}
#[unsafe(export_name = "_ZN16asCStringPointerC2EPKcm")]
unsafe extern "C" fn base_view(v: Ptr, fixed: Ptr, n: u64) {
    unsafe { view(v, fixed, n) }
}
#[unsafe(export_name = "_ZN16asCStringPointerC1Ev")]
unsafe extern "C" fn empty(v: Ptr) {
    unsafe { view(v, NULL, 0) }
}
#[unsafe(export_name = "_ZN16asCStringPointerC2Ev")]
unsafe extern "C" fn base_empty(v: Ptr) {
    unsafe { empty(v) }
}
#[unsafe(export_name = "_ZN16asCStringPointerC1EP9asCString")]
unsafe extern "C" fn from_owner(v: Ptr, owner: Ptr) {
    unsafe {
        v.cast::<View>().write(View {
            fixed: NULL,
            len: 0,
            owner,
        });
    }
}
#[unsafe(export_name = "_ZN16asCStringPointerC2EP9asCString")]
unsafe extern "C" fn base_owner(v: Ptr, owner: Ptr) {
    unsafe { from_owner(v, owner) }
}
#[unsafe(export_name = "_ZNK16asCStringPointer9AddressOfEv")]
unsafe extern "C" fn view_start(v: Ptr) -> Ptr {
    unsafe {
        let v = &*v.cast::<View>();
        if !v.fixed.is_null() || v.owner.is_null() {
            v.fixed
        } else {
            data(v.owner)
        }
    }
}
#[unsafe(export_name = "_ZNK16asCStringPointer9GetLengthEv")]
unsafe extern "C" fn view_length(v: Ptr) -> u64 {
    unsafe {
        let v = &*v.cast::<View>();
        if !v.fixed.is_null() || v.owner.is_null() {
            v.len as u64
        } else {
            length(v.owner)
        }
    }
}
unsafe fn view_compare(a: Ptr, b: Ptr) -> i32 {
    unsafe { compare(view_start(a), view_length(a), view_start(b), view_length(b)) }
}
#[unsafe(export_name = "_ZNK16asCStringPointereqERKS_")]
unsafe extern "C" fn view_eq(a: Ptr, b: Ptr) -> bool {
    unsafe { view_compare(a, b) == 0 }
}
#[unsafe(export_name = "_ZNK16asCStringPointerltERKS_")]
unsafe extern "C" fn view_lt(a: Ptr, b: Ptr) -> bool {
    unsafe { view_compare(a, b) < 0 }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::MaybeUninit;
    #[test]
    fn move_append_and_shrink_keep_views_live() {
        let mut text = MaybeUninit::<Text>::uninit();
        let mut view = MaybeUninit::<View>::uninit();
        let s = text.as_mut_ptr().cast();
        let v = view.as_mut_ptr().cast();
        unsafe {
            from_c(s, c"abcdefghijk".as_ptr().cast_mut().cast());
            from_owner(v, s);
            assert_eq!(view_start(v), storage(s));
            append_string(s, s);
            append_string(s, s);
            assert_eq!(view_length(v), 44);
            assert_ne!(view_start(v), storage(s));
            assert_eq!(
                CStr::from_ptr(view_start(v).cast()),
                c"abcdefghijkabcdefghijkabcdefghijkabcdefghijk"
            );
            assign(s, data(s).add(10), 6);
            assert_eq!(view_start(v), storage(s));
            assert_eq!(CStr::from_ptr(view_start(v).cast()), c"kabcde");
            assign_move(s, s);
            assert_eq!(view_length(v), 6);
            destroy(s);
        }
    }

    #[test]
    fn invalid_growth_preserves_contents_and_terminator() {
        let mut text = MaybeUninit::<Text>::uninit();
        let s = text.as_mut_ptr().cast();
        unsafe {
            from_c(s, c"source string on heap".as_ptr().cast_mut().cast());
            let address = data(s);
            set_length(s, u64::MAX);
            assert_eq!(data(s), address);
            assert_eq!(CStr::from_ptr(address.cast()), c"source string on heap");
            destroy(s);
        }
    }
}

// Each compiler diagnostic has a known list of arguments. Evaluate each
// once, including on the two-pass path for unusually long names.
macro_rules! diagnostic {
    ($name:ident $(, $arg:ident: $kind:ty)*) => {
        #[inline]
        pub(crate) unsafe fn $name(s: Ptr, pattern: Ptr, $($arg: $kind),*) -> u64 {
            unsafe { formatted(s, |dst, n| snprintf(dst, n, pattern, $($arg),*)) }
        }
    };
}
diagnostic!(format_text);
diagnostic!(format_name, a: Ptr);
diagnostic!(format_names, a: Ptr, b: Ptr);
diagnostic!(format_number, a: i32);
diagnostic!(format_unsigned, a: u32);
diagnostic!(format_name_number, a: Ptr, b: i32);
diagnostic!(format_number_name, a: i32, b: Ptr);
diagnostic!(format_names_number, a: Ptr, b: Ptr, c: i32);
diagnostic!(format_three_names_number, a: Ptr, b: Ptr, c: Ptr, d: i32);

pub(crate) unsafe fn join(dst: Ptr, a: Ptr, b: Ptr) {
    unsafe {
        plus(dst, a, b);
    }
}
pub(crate) unsafe fn join_left(dst: Ptr, a: Ptr, b: Ptr) {
    unsafe {
        plus_left(dst, a, b);
    }
}
pub(crate) unsafe fn join_right(dst: Ptr, a: Ptr, b: Ptr) {
    unsafe {
        plus_right(dst, a, b);
    }
}
pub(crate) unsafe fn slice(dst: Ptr, s: Ptr, start: u64, count: u64) {
    unsafe {
        substring(dst, s, start, count);
    }
}
pub(crate) unsafe fn suffix(dst: Ptr, s: Ptr, start: u64) {
    unsafe {
        substring(dst, s, start, u64::MAX);
    }
}
pub(crate) unsafe fn find_last_match(s: Ptr, needle: Ptr) -> i32 {
    unsafe { find_last(s, needle, NULL) }
}

// Scope defaults in the compiler are const string references. Supply a
// distinct initialized string for the call, including on nested lookups.
#[inline]
pub(crate) unsafe fn with_empty<T>(f: impl FnOnce(Ptr) -> T) -> T {
    let mut value = std::mem::MaybeUninit::<Text>::uninit();
    let address = value.as_mut_ptr().cast();
    unsafe { init(address) }
    f(address)
}

#[cfg(test)]
mod format_tests {
    use super::{Ptr, address, destroy, init, length};
    use crate::storage::{Storage, c_text};
    unsafe extern "C" {
        #[link_name = "_ZN9asCString6FormatEPKcz"]
        fn write_message(string: Ptr, pattern: Ptr, ...) -> u64;
    }

    #[test]
    fn two_pass_format_preserves_cursor_and_alias() {
        unsafe {
            let mem = std::pin::pin!(Storage::<24>::new(Some(destroy)));
            let string = mem.create(|p| init(p));
            let text = c_text(c"compiled");
            assert_eq!(write_message(string, c_text(c"%s"), text), 8);
            let n = write_message(
                string,
                c_text(c"%s %d %.2f %d %d %d %s %01300d"),
                address(string),
                1i32,
                2.5f64,
                3i32,
                4i32,
                5i32,
                text,
                6i32,
            );
            let expected = format!("compiled 1 2.50 3 4 5 compiled {:01300}", 6);
            assert_eq!(n, expected.len() as u64);
            assert_eq!(length(string), n);
            assert_eq!(
                std::slice::from_raw_parts(address(string), n as usize),
                expected.as_bytes()
            );
        }
    }
}
