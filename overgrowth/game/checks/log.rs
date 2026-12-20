#![allow(dead_code)]
type Ptr = *mut u8;
#[path = "../src/text/buffer.rs"]
mod buffer;
#[path = "../src/internal/path/record.rs"]
pub mod path;
pub use buffer::Buffer as EngineText;

mod internal {
    pub use crate::path;
    pub mod printing {
        unsafe extern "C" {
            pub fn snprintf(buf: *mut u8, n: u64, fmt: *mut u8, ...) -> i32;
        }
    }
}
#[path = "../src/logging/music.rs"]
mod music;
#[path = "../src/logging/value.rs"]
mod value;
#[path = "../src/view/contiguous.rs"]
mod view;

// Compare the bytes observable by handlers, including overflow and early NUL.
// The reference's cursor can advance past the end of its allocation. The
// Rust buffer never needs to represent that out-of-bounds position.
#[unsafe(no_mangle)]
unsafe extern "C" fn render(tag: usize, pos: usize, enabled: bool, obj: Ptr, dest: Ptr) -> usize {
    let mut output = value::Message::new(true);
    output.bytes(&[b'!'; 8192][..pos.min(8192)]);
    if enabled {
        unsafe {
            match tag {
                0 => output.number(obj.cast::<i32>().read()),
                1 => output.number(obj.cast::<u32>().read()),
                2 => output.number(obj.cast::<i64>().read()),
                3 => output.number(obj.cast::<u64>().read()),
                4 => output.number(obj.cast::<u16>().read()),
                5 => output.number(obj.read()),
                6 => output.float(obj.cast::<f32>().read()),
                7 => output.bytes(&[obj.read()]),
                8 => output.optional_string(obj.cast::<Ptr>().read()),
                9 => output.pointer(obj.cast::<Ptr>().read()),
                10 => output.ivec2(obj.cast::<[i32; 2]>().read()),
                11 => output.vector(b"vec3(", obj.cast::<[f32; 3]>().read()),
                12 => output.vector(b"vec4(", obj.cast::<[f32; 4]>().read()),
                13 => output.vector(b"quat(", obj.cast::<[f32; 4]>().read()),
                14 => output.c_string(obj),
                15 => output.path(&*obj.cast()),
                16 => output.detail(music::segment, obj),
                17 => output.detail(music::song, obj),
                _ => unreachable!(),
            };
        }
    }
    let result = output.finish();
    unsafe {
        dest.copy_from_nonoverlapping(result.as_ptr(), result.len());
    }
    result.len()
}
