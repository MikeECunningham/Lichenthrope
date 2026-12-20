//! Engine formatting. The SDK still exports C++ variadic entry points for
//! external callers. Translated code knows its argument types, so it can
//! call the same C runtime formatter directly, without manufacturing a va_list.
use super::error;
use crate::Ptr;

unsafe extern "C" {
    pub(crate) fn snprintf(buf: Ptr, n: u64, format: Ptr, ...) -> i32;
    fn sprintf(buf: Ptr, format: Ptr, ...) -> i32;
    pub(crate) fn putchar(value: i32) -> i32;
    pub(crate) fn vsnprintf(buf: Ptr, n: u64, format: Ptr, args: Ptr) -> i32;
}

#[cfg(unix)]
unsafe extern "C" {
    fn __printf_chk(level: i32, format: Ptr, ...) -> i32;
    fn __fprintf_chk(stream: Ptr, level: i32, format: Ptr, ...) -> i32;
    fn __vprintf_chk(level: i32, format: Ptr, args: Ptr) -> i32;
}

#[cfg(windows)]
unsafe extern "C" {
    fn printf(format: Ptr, ...) -> i32;
    fn fprintf(stream: Ptr, format: Ptr, ...) -> i32;
    fn vprintf(format: Ptr, args: Ptr) -> i32;
}

pub(crate) unsafe fn stdout_list(format: Ptr, args: Ptr) -> i32 {
    #[cfg(windows)]
    unsafe {
        vprintf(format, args)
    }
    #[cfg(unix)]
    unsafe {
        __vprintf_chk(1, format, args)
    }
}

unsafe fn bounded(out: Ptr, capacity: i32, write: impl FnOnce(Ptr, u64) -> i32) {
    if capacity <= 0 {
        return;
    }
    let len = write(out, capacity as u64);
    if len < 0 || len >= capacity {
        unsafe { out.add(capacity as usize - 1).write(0) }
        static REPORT: std::sync::Once = std::sync::Once::new();
        REPORT.call_once(|| eprintln!("A formatted engine message exceeded its buffer. Further messages will be truncated."));
    }
}

pub(crate) unsafe extern "C" fn from_list(out: Ptr, capacity: i32, format: Ptr, args: Ptr) {
    unsafe { bounded(out, capacity, |p, n| vsnprintf(p, n, format, args)) }
}

pub(crate) unsafe extern "C" fn prompt(title: Ptr, body: Ptr) -> u32 {
    unsafe { error::display_error(title, body, 1, true) }
}
pub(crate) unsafe extern "C" fn prompt_kind(title: Ptr, body: Ptr, kind: u32) -> u32 {
    unsafe { error::display_error(title, body, kind, true) }
}

macro_rules! render {
    (out, $name:ident $(, $a:ident:$t:ty)*) => {
        pub(crate) unsafe extern "C" fn $name(fmt:Ptr, $($a:$t),*) -> i32 {
            #[cfg(windows)]
            unsafe { printf(fmt $(, $a)*) }
            #[cfg(unix)]
            unsafe { __printf_chk(2, fmt $(, $a)*) }
        }
    };
    (file, $name:ident $(, $a:ident:$t:ty)*) => {
        pub(crate) unsafe extern "C" fn $name(stream:Ptr, fmt:Ptr, $($a:$t),*) -> i32 {
            #[cfg(windows)]
            unsafe { fprintf(stream, fmt $(, $a)*) }
            #[cfg(unix)]
            unsafe { __fprintf_chk(stream, 2, fmt $(, $a)*) }
        }
    };
    (format, $name:ident, $($a:ident:$t:ty),*) => {
        pub(crate) unsafe extern "C" fn $name(out:Ptr,size:i32,fmt:Ptr,$($a:$t),*) {
            unsafe { bounded(out,size,|p,n| snprintf(p,n,fmt,$($a),*)) }
        }
    };
    (count, $name:ident, $($a:ident:$t:ty),*) => {
        pub(crate) unsafe extern "C" fn $name(out:Ptr,size:u64,fmt:Ptr,$($a:$t),*) -> i32 {
            unsafe { snprintf(out,size,fmt,$($a),*) }
        }
    };
    (plain, $name:ident, $($a:ident:$t:ty),*) => {
        pub(crate) unsafe extern "C" fn $name(out:Ptr,fmt:Ptr,$($a:$t),*) -> i32 {
            unsafe { sprintf(out,fmt,$($a),*) }
        }
    };
    (error, $name:ident, $($a:ident:$t:ty),*) => {
        pub(crate) unsafe extern "C" fn $name(kind:u32,repeat:bool,title:Ptr,fmt:Ptr,$($a:$t),*) -> u32 {
            let mut buf=[0u8;2048];
            unsafe {
                bounded(buf.as_mut_ptr(),2048,|p,n| snprintf(p,n,fmt,$($a),*));
                error::display_error(title,buf.as_mut_ptr(),kind,repeat)
            }
        }
    };
    (message, $name:ident, $($a:ident:$t:ty),*) => {
        pub(crate) unsafe extern "C" fn $name(title:Ptr,fmt:Ptr,$($a:$t),*) {
            let mut buf=[0u8;2048];
            unsafe {
                bounded(buf.as_mut_ptr(),2048,|p,n| snprintf(p,n,fmt,$($a),*));
                error::display_message(title,buf.as_mut_ptr())
            }
        }
    };
    (fatal, $name:ident, $($a:ident:$t:ty),*) => {
        pub(crate) unsafe extern "C" fn $name(title:Ptr,fmt:Ptr,$($a:$t),*) {
            let mut buf=[0u8;1024];
            unsafe {
                bounded(buf.as_mut_ptr(),1024,|p,n| snprintf(p,n,fmt,$($a),*));
                error::report_fatal(title,buf.as_mut_ptr())
            }
        }
    };
}

render!(count, count_d, a0:f64);
render!(count, count_dd, a0:f64, a1:f64);
render!(count, count_i, a0:i32);
render!(count, count_ii, a0:i32, a1:i32);
render!(count, count_iiiss, a0:i32, a1:i32, a2:i32, a3:Ptr, a4:Ptr);
render!(count, count_l, a0:u64);
render!(count, count_s, a0:Ptr);
render!(count, count_si, a0:Ptr, a1:i32);
render!(count, count_sii, a0:Ptr, a1:i32, a2:i32);
render!(error, error_s, a0:Ptr);
render!(error, error_ss, a0:Ptr, a1:Ptr);
render!(error, error_ssss, a0:Ptr, a1:Ptr, a2:Ptr, a3:Ptr);
render!(fatal, fatal_i, a0:i32);
render!(fatal, fatal_is, a0:i32, a1:Ptr);
render!(fatal, fatal_s, a0:Ptr);
render!(fatal, fatal_si, a0:Ptr, a1:i32);
render!(fatal, fatal_ss, a0:Ptr, a1:Ptr);
render!(fatal, fatal_ssi, a0:Ptr, a1:Ptr, a2:i32);
render!(fatal, fatal_sss, a0:Ptr, a1:Ptr, a2:Ptr);
render!(fatal, fatal_text,);
render!(fatal, fatal_u, a0:u32);
render!(format, format_ddd, a0:f64, a1:f64, a2:f64);
render!(format, format_ddddii, a0:f64, a1:f64, a2:f64, a3:f64, a4:i32, a5:i32);
render!(format, format_i, a0:i32);
render!(format, format_ii, a0:i32, a1:i32);
render!(format, format_iii, a0:i32, a1:i32, a2:i32);
render!(format, format_iiii, a0:i32, a1:i32, a2:i32, a3:i32);
render!(format, format_il, a0:i32, a1:u64);
render!(format, format_is, a0:i32, a1:Ptr);
render!(format, format_iss, a0:i32, a1:Ptr, a2:Ptr);
render!(format, format_l, a0:u64);
render!(format, format_s, a0:Ptr);
render!(format, format_si, a0:Ptr, a1:i32);
render!(format, format_sii, a0:Ptr, a1:i32, a2:i32);
render!(format, format_sis, a0:Ptr, a1:i32, a2:Ptr);
render!(format, format_siss, a0:Ptr, a1:i32, a2:Ptr, a3:Ptr);
render!(format, format_sisu, a0:Ptr, a1:i32, a2:Ptr, a3:u32);
render!(format, format_sl, a0:Ptr, a1:u64);
render!(format, format_ss, a0:Ptr, a1:Ptr);
render!(format, format_ssi, a0:Ptr, a1:Ptr, a2:i32);
render!(format, format_ssis, a0:Ptr, a1:Ptr, a2:i32, a3:Ptr);
render!(format, format_sss, a0:Ptr, a1:Ptr, a2:Ptr);
render!(format, format_ssss, a0:Ptr, a1:Ptr, a2:Ptr, a3:Ptr);
render!(format, format_ssuss, a0:Ptr, a1:Ptr, a2:u32, a3:Ptr, a4:Ptr);
render!(format, format_su, a0:Ptr, a1:u32);
render!(format, format_suiiiu, a0:Ptr, a1:u32, a2:i32, a3:i32, a4:i32, a5:u32);
render!(format, format_text,);
render!(format, format_u, a0:u32);
render!(format, format_us, a0:u32, a1:Ptr);
render!(message, message_s, a0:Ptr);
render!(plain, plain_i, a0:i32);
render!(plain, plain_id, a0:i32, a1:f64);
render!(plain, plain_is, a0:i32, a1:Ptr);
render!(plain, plain_s, a0:Ptr);
render!(plain, plain_sdi, a0:Ptr, a1:f64, a2:i32);
render!(plain, plain_sds, a0:Ptr, a1:f64, a2:Ptr);
render!(plain, plain_si, a0:Ptr, a1:i32);
render!(plain, plain_u, a0:u32);

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::CStr;
    fn text(value: &CStr) -> Ptr {
        value.as_ptr().cast_mut().cast()
    }

    #[test]
    fn formatted_engine_labels_keep_promotions_and_widths() {
        let mut msg = [0u8; 96];
        unsafe {
            format_sisu(
                msg.as_mut_ptr(),
                96,
                text(c"%s %d %s %08X"),
                text(c"Actor"),
                -42,
                text(c"tint"),
                0xf00d,
            );
            assert_eq!(
                CStr::from_ptr(msg.as_ptr().cast()),
                c"Actor -42 tint 0000F00D"
            );
            format_sl(
                msg.as_mut_ptr(),
                96,
                text(c"%s %llu"),
                text(c"Frame"),
                u64::MAX,
            );
            assert_eq!(
                CStr::from_ptr(msg.as_ptr().cast()),
                c"Frame 18446744073709551615"
            );
            format_ddd(
                msg.as_mut_ptr(),
                96,
                text(c"%.0f %.0f %.0f"),
                1.4,
                2.6,
                -4.0,
            );
            assert_eq!(CStr::from_ptr(msg.as_ptr().cast()), c"1 3 -4");
        }
    }
    #[test]
    fn truncation_is_terminated_and_never_writes_before_the_buffer() {
        for size in [-1, 0, 1, 4, 7] {
            let mut buf = [b'!'; 10];
            unsafe {
                format_s(buf.as_mut_ptr().add(1), size, text(c"%s"), text(c"abcdef"));
            }
            assert_eq!(buf[0], b'!');
            if size <= 0 {
                assert_eq!(buf, [b'!'; 10]);
                continue;
            }
            let n = size as usize;
            assert_eq!(buf[n], 0);
            assert_eq!(&buf[1..n], &b"abcdef"[..n - 1]);
            assert_eq!(buf[n + 1], b'!');
        }
    }
}

render!(out, stdout_line);
render!(out, stdout_number, a0: i32);
render!(out, stdout_text, a0: Ptr);
render!(out, path_endpoints, a0: f64, a1: f64, a2: f64, a3: f64, a4: f64, a5: f64, a6: i32, a7: i32);
render!(out, path_segment, a0: f64, a1: f64, a2: f64, a3: f64, a4: i32, a5: i32);
render!(out, path_quad, a0: f64, a1: f64, a2: f64, a3: f64, a4: f64, a5: f64, a6: f64, a7: f64, a8: f64, a9: f64, a10: f64, a11: f64, a12: i32, a13: i32);
render!(file, shader_line, a0: i32, a1: Ptr);
render!(file, trace_line);
render!(file, trace_text, a0: Ptr);
