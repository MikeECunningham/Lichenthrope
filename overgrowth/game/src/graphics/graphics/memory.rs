//! OpenGL driver counters are diagnostics. In particular, llvmpipe can
//! advertise both extensions but return undefined storage as memory sizes.
use super::*;
use crate::graphics::drivers::gl;
use std::ffi::CStr;

const RENDERER: u32 = 0x1f01;
const DEDICATED: u32 = 0x9047;
const AVAILABLE: u32 = 0x9049;
const EVICTIONS: u32 = 0x904a;
const EVICTED: u32 = 0x904b;
const TEXTURE: u32 = 0x87fc;
const BUFFER: u32 = 0x87fb;

fn counters(
    renderer: &[u8],
    nvx: bool,
    mut read: impl FnMut(u32) -> [i32; 4],
) -> Option<(i32, String)> {
    let software = [
        "llvmpipe",
        "softpipe",
        "swrast",
        "software rasterizer",
        "swiftshader",
    ];
    if renderer.is_empty()
        || software.iter().any(|driver| {
            renderer
                .windows(driver.len())
                .any(|s| s.eq_ignore_ascii_case(driver.as_bytes()))
        })
    {
        return None;
    }
    if nvx {
        let dedicated = read(DEDICATED)[0];
        let available = read(AVAILABLE)[0];
        let count = read(EVICTIONS)[0];
        let evicted = read(EVICTED)[0];
        if dedicated <= 0 || available < 0 || count < 0 || evicted < 0 {
            return None;
        }
        Some((
            2158,
            format!(
                "{} of {} MB free, {count} evictions ({} MB)",
                available / 1024,
                dedicated / 1024,
                evicted / 1024
            ),
        ))
    } else {
        let [free, largest, shared, _] = read(TEXTURE);
        let buffers = read(BUFFER)[0];
        if free < 0 || largest < 0 || shared < 0 || buffers < 0 {
            return None;
        }
        Some((
            2164,
            format!(
                "textures {} MB free (largest block {}, shared {}), buffers {} MB free",
                free / 1024,
                largest / 1024,
                shared / 1024,
                buffers / 1024
            ),
        ))
    }
}

pub(super) unsafe fn report(when: Ptr) {
    unsafe {
        let nvx = ffi::global_gl_nvx_gpu_memory_info();
        if !nvx && !ffi::global_gl_ati_meminfo() {
            return;
        }
        let name = gl(|gl| gl.GetString(RENDERER));
        if name.is_null() {
            return;
        }
        let Some((line, description)) =
            counters(CStr::from_ptr(name.cast()).to_bytes(), nvx, |key| {
                let mut value = [0i32; 4];
                gl(|gl| gl.GetIntegerv(key, value.as_mut_ptr()));
                value
            })
        else {
            return;
        };
        crate::logging::Line::new(INFO, b"__", b"graphics.cpp", line)
            .bytes(b"GPU memory ")
            .c_string(when)
            .bytes(b": ")
            .bytes(description.as_bytes())
            .newline();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn software_never_reads_device_memory_counters() {
        for nvx in [false, true] {
            for name in [
                b"llvmpipe (LLVM 22.1.2, 256 bits)".as_slice(),
                b"Mesa Software Rasterizer",
                b"softpipe",
                b"",
            ] {
                assert_eq!(
                    counters(name, nvx, |_| panic!("not a hardware counter")),
                    None
                );
            }
        }
    }

    #[test]
    fn native_counters_keep_kibibytes_and_counts_distinct() {
        let (_, nv) = counters(b"GeForce", true, |name| {
            [match name {
                DEDICATED => 8 * 1024,
                AVAILABLE => 5 * 1024,
                EVICTIONS => 7,
                EVICTED => 1024,
                _ => unreachable!(),
            }; 4]
        })
        .unwrap();
        assert_eq!(nv, "5 of 8 MB free, 7 evictions (1 MB)");
        let (_, ati) = counters(b"Radeon", false, |name| match name {
            TEXTURE => [2048, 1024, 5120, 0],
            BUFFER => [8192, 0, 0, 0],
            _ => unreachable!(),
        })
        .unwrap();
        assert_eq!(
            ati,
            "textures 2 MB free (largest block 1, shared 5), buffers 8 MB free"
        );
        assert!(counters(b"GeForce", true, |_| [-1; 4]).is_none());
    }
}
