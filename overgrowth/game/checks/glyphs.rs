// SPDX-License-Identifier: Apache-2.0
type Ptr = *mut u8;
#[path = "../src/graphics/glyph.rs"]
mod glyph;

#[unsafe(no_mangle)]
unsafe extern "C" fn rust_coverage(bitmap: Ptr, x: i32, y: i32) -> u8 {
    unsafe { glyph::coverage(bitmap, x, y) }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn rust_render(face: Ptr, code: u64) -> i32 {
    unsafe { glyph::render_atlas_glyph(face, code) }
}
