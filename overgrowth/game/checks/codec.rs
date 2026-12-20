#![allow(dead_code)]
use std::ffi::CString;
type Ptr = *mut u8;
#[cfg(rust)]
#[path = "../src/images/stbimage_wrapper.rs"]
mod codec;

unsafe extern "C" {
    fn stbi_write_png(path: Ptr, w: i32, h: i32, n: i32, data: Ptr, stride: i32) -> i32;
    fn stbi_write_bmp(path: Ptr, w: i32, h: i32, n: i32, data: Ptr) -> i32;
    fn stbi_write_tga(path: Ptr, w: i32, h: i32, n: i32, data: Ptr) -> i32;
    fn stbi_set_flip_vertically_on_load(flip: i32);
    fn stbi_load(path: Ptr, w: *mut i32, h: *mut i32, n: *mut i32, want: i32) -> Ptr;
    fn stbi_load_16(path: Ptr, w: *mut i32, h: *mut i32, n: *mut i32, want: i32) -> Ptr;
    fn stbi_image_free(p: Ptr);
}

fn decode(path: &CString, heights: bool) -> Option<Vec<u8>> {
    unsafe {
        let path = path.as_ptr().cast_mut().cast();
        #[cfg(reference)]
        let (width, height, channels, len, pixels) = {
            let (mut w, mut h, mut n) = (0, 0, 0);
            let p = if heights {
                stbi_load_16(path, &mut w, &mut h, &mut n, 0)
            } else {
                stbi_load(path, &mut w, &mut h, &mut n, 4)
            };
            if p.is_null() {
                return None;
            }
            (
                w,
                h,
                n,
                (w * h * if heights { n * 2 } else { 4 }) as usize,
                p,
            )
        };
        #[cfg(rust)]
        let image = if heights {
            codec::heights(path)
        } else {
            codec::rgba(path)
        }?;
        #[cfg(rust)]
        let (width, height, channels, len, pixels) = (
            image.width,
            image.height,
            image.channels,
            image.len,
            image.pixels,
        );
        let mut out = Vec::new();
        for n in [width, height, channels] {
            out.extend_from_slice(&n.to_le_bytes());
        }
        out.extend_from_slice(std::slice::from_raw_parts(pixels, len));
        #[cfg(reference)]
        stbi_image_free(pixels);
        Some(out)
    }
}

fn main() {
    use std::io::Write;
    let files = std::env::args()
        .skip(1)
        .map(|s| CString::new(s).unwrap())
        .collect::<Vec<_>>();
    let p = |i: usize| files[i].as_ptr().cast_mut().cast::<u8>();
    let mut data: Vec<u8> = (0..17 * 35 * 4)
        .map(|i| (i * 9173 ^ (i >> 5)) as u8)
        .collect();
    unsafe {
        assert_eq!(stbi_write_png(p(0), 17, 35, 1, data.as_mut_ptr(), 17), 1);
        assert_eq!(stbi_write_bmp(p(1), 17, 35, 3, data.as_mut_ptr()), 1);
        assert_eq!(stbi_write_tga(p(2), 17, 35, 4, data.as_mut_ptr()), 1);
    }
    for flip in [false, true, false, true] {
        #[cfg(reference)]
        unsafe {
            stbi_set_flip_vertically_on_load(i32::from(flip));
        }
        #[cfg(rust)]
        codec::set_flip(flip);
        std::thread::scope(|s| {
            let jobs: Vec<_> = (0..8)
                .map(|_| {
                    s.spawn(|| {
                        let mut result = Vec::new();
                        for (i, file) in files.iter().enumerate() {
                            for heights in [true, false] {
                                let decoded = decode(file, heights);
                                assert_eq!(decoded.is_some(), i < 3);
                                result.extend(decoded.unwrap_or_default());
                            }
                        }
                        result
                    })
                })
                .collect();
            for job in jobs {
                std::io::stdout().write_all(&job.join().unwrap()).unwrap();
            }
        });
    }
}
