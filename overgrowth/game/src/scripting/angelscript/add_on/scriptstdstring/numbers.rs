//! Numeric operators in Overdone's script API. Match the default stream
//! precision and printf flags. Never change LC_NUMERIC for other threads.
use super::*;
unsafe extern "C" {
    fn snprintf(buf: Ptr, n: u64, format: Ptr, ...) -> i32;
}
#[cfg(unix)]
mod numeric {
    use super::*;
    unsafe extern "C" {
        fn newlocale(mask: i32, name: Ptr, base: Ptr) -> Ptr;
        fn freelocale(locale: Ptr);
        fn uselocale(locale: Ptr) -> Ptr;
        fn strtod_l(input: Ptr, end: *mut Ptr, locale: Ptr) -> f64;

    }
    struct Numeric(Ptr);
    impl Numeric {
        fn new() -> Self {
            // glibc LC_NUMERIC_MASK
            let locale = unsafe { newlocale(2, c_text(c"C"), NULL) };
            assert!(!locale.is_null());
            Self(locale)
        }
    }
    impl Drop for Numeric {
        fn drop(&mut self) {
            unsafe {
                freelocale(self.0);
            }
        }
    }
    thread_local! {static C:Numeric=Numeric::new();}
    struct Restore(Ptr);
    impl Drop for Restore {
        fn drop(&mut self) {
            unsafe {
                uselocale(self.0);
            }
        }
    }
    pub(super) fn with_locale<T>(run: impl FnOnce() -> T) -> T {
        C.with(|locale| {
            let old = unsafe { uselocale(locale.0) };
            assert!(!old.is_null());
            let _restore = Restore(old);
            run()
        })
    }

    pub(super) unsafe fn decimal(p: Ptr, end: *mut Ptr) -> f64 {
        C.with(|locale| unsafe { strtod_l(p, end, locale.0) })
    }
}
#[cfg(unix)]
use numeric::{decimal, with_locale};

// The Windows CRT starts in the C locale. This client never changes
// LC_NUMERIC. Use the locale-independent MinGW parser for the script VM.
#[cfg(windows)]
fn with_locale<T>(run: impl FnOnce() -> T) -> T {
    run()
}
#[cfg(windows)]
unsafe fn decimal(p: Ptr, end: *mut Ptr) -> f64 {
    unsafe { libc::strtod(p.cast(), end.cast()) }
}

fn integer(input: &[u8], base: u32, signed: bool) -> (u64, usize) {
    if !matches!(base, 10 | 16) {
        return (0, 0);
    }
    let sign = signed && matches!(input.first(), Some(b'+' | b'-'));
    let mut count = usize::from(sign);
    let mut result = 0u64;
    for b in &input[count..] {
        let Some(digit) = char::from(*b).to_digit(base) else {
            break;
        };
        result = result.wrapping_mul(base.into()).wrapping_add(digit.into());
        count += 1;
    }
    if sign && input[0] == b'-' {
        result = result.wrapping_neg();
    }
    (result, count)
}
pub(super) unsafe extern "C" fn parse<const SIGNED: bool>(s: Ptr, base: u32, count: Ptr) -> u64 {
    unsafe {
        let (value, n) = integer(text::bytes(s), base, SIGNED);
        if !count.is_null() {
            count.cast::<u32>().write_unaligned(n as u32);
        }
        value
    }
}
pub(super) unsafe extern "C" fn parse_float(s: Ptr, count: Ptr) -> f64 {
    unsafe {
        let p = s.cast::<Ptr>().read();
        let mut end = NULL;
        let value = decimal(p, &raw mut end);
        if !count.is_null() {
            count
                .cast::<u32>()
                .write_unaligned(end.offset_from(p) as u32);
        }
        value
    }
}
fn spec(options: &[u8], kind: u8) -> [u8; 12] {
    let mut fmt = [0u8; 12];
    fmt[0] = b'%';
    let mut n = 1;
    for (symbol, flag) in [(b'l', b'-'), (b'+', b'+'), (b' ', b' '), (b'0', b'0')] {
        if options.contains(&symbol) {
            fmt[n] = flag;
            n += 1;
        }
    }
    fmt[n] = b'*';
    n += 1;
    if kind == b'f' {
        fmt[n..n + 2].copy_from_slice(b".*");
        fmt[n + 2] = if options.contains(&b'e') {
            b'e'
        } else if options.contains(&b'E') {
            b'E'
        } else {
            kind
        };
    } else {
        fmt[n] = b'l';
        fmt[n + 1] = if options.contains(&b'h') {
            b'x'
        } else if options.contains(&b'H') {
            b'X'
        } else {
            kind
        };
    }
    fmt
}
unsafe fn formatted(out: Ptr, write: impl Fn(Ptr, u64) -> i32) -> Ptr {
    unsafe {
        let mut buf = [0u8; 128];
        with_locale(|| {
            let n = write(buf.as_mut_ptr(), buf.len() as u64);
            if n < 0 {
                text::empty(out);
                super::exception(c"Invalid numeric format");
            } else if (n as usize) < buf.len() {
                text::from_bytes(out, buf.as_mut_ptr(), n as u64);
            } else {
                text::empty(out);
                text::edit::resize(out, n as u64);
                let actual = write(out.cast::<Ptr>().read(), n as u64 + 1);
                assert_eq!(actual, n);
            }
        });
    }
    out
}
pub(super) unsafe extern "C" fn format<const SIGNED: bool>(
    out: Ptr,
    value: u64,
    options: Ptr,
    width: u32,
) -> Ptr {
    unsafe {
        let mut fmt = spec(text::bytes(options), if SIGNED { b'd' } else { b'u' });
        let f = fmt.as_mut_ptr();
        formatted(out, |p, n| snprintf(p, n, f, width as i32, value))
    }
}
pub(super) unsafe extern "C" fn format_float(
    out: Ptr,
    value: f64,
    options: Ptr,
    width: u32,
    precision: u32,
) -> Ptr {
    unsafe {
        let mut fmt = spec(text::bytes(options), b'f');
        let f = fmt.as_mut_ptr();
        formatted(out, |p, n| {
            snprintf(p, n, f, width as i32, precision as i32, value)
        })
    }
}

pub(super) trait Number: Copy {
    fn render(self) -> String;
    unsafe fn get(g: Ptr) -> Self;
}
pub(crate) fn general(value: f64) -> String {
    let mut buf = [0u8; 64];
    let n = with_locale(|| unsafe {
        snprintf(buf.as_mut_ptr(), buf.len() as u64, c_text(c"%g"), value)
    });
    assert!((n as usize) < buf.len());
    String::from_utf8(buf[..n as usize].to_vec()).unwrap()
}
macro_rules! number {
    ($ty:ty, $get:ident, $render:expr) => {
        impl Number for $ty {
            fn render(self) -> String {
                ($render)(self)
            }
            unsafe fn get(g: Ptr) -> Self {
                unsafe { $get(g, 0) as $ty }
            }
        }
    };
}
number!(i64, generic_get_arg_q_word, |v: i64| v.to_string());
number!(u64, generic_get_arg_q_word, |v: u64| v.to_string());
number!(f64, generic_get_arg_double, general);
number!(f32, generic_get_arg_float, |v: f32| general(v.into()));
// The stock 2.32 dispatcher passes a full VM stack word, with the
// upper 24 bits unspecified for a bool. Never promise LLVM that those
// bits are zero when called from a stock engine or a third-party tool.
impl Number for u32 {
    fn render(self) -> String {
        (self as u8 != 0).to_string()
    }
    unsafe fn get(g: Ptr) -> Self {
        unsafe { u32::from(generic_get_arg_byte(g, 0)) }
    }
}
pub(super) unsafe extern "C" fn assign<T: Number>(n: T, s: Ptr) -> Ptr {
    let mut v = n.render();
    unsafe { text::assign_n(s, v.as_mut_ptr(), v.len() as u64) }
}
pub(super) unsafe extern "C" fn append<T: Number>(n: T, s: Ptr) -> Ptr {
    let mut v = n.render();
    unsafe { text::append_n(s, v.as_mut_ptr(), v.len() as u64) }
}
pub(super) unsafe extern "C" fn suffix<T: Number>(out: Ptr, s: Ptr, n: T) -> Ptr {
    unsafe {
        text::copy(out, s);
        append(n, out)
    }
}
pub(super) unsafe extern "C" fn prefix<T: Number>(out: Ptr, n: T, s: Ptr) -> Ptr {
    let mut v = n.render();
    unsafe {
        text::from_bytes(out, v.as_mut_ptr(), v.len() as u64);
        text::append(out, s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn signed_parse_preserves_sign_and_modular_overflow() {
        assert_eq!(integer(b"-7a;", 16, true), ((-122i64) as u64, 3));
        assert_eq!(integer(b"+7", 10, false), (0, 0));
        assert_eq!(integer(b"-", 10, true), (0, 1));
        assert_eq!(integer(b"18446744073709551616", 10, false), (0, 20));
        assert_eq!(integer(b" 1", 10, true), (0, 0));
    }
    #[test]
    fn default_stream_precision() {
        assert_eq!(general(1.23456789), "1.23457");
        assert_eq!(general(-0.), "-0");
        assert_eq!(general(1000000.), "1e+06");
    }
}
