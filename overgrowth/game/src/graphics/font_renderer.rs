// SPDX-License-Identifier: Apache-2.0
//! The engine stores a single pointer to its font cache. Files and
//! rasterized glyphs are owned in Rust. An atlas may keep a glyph alive
//! across later lookups, even on another thread.
use super::glyph::{Fonts, Glyph, Pen};
use crate::{Ptr, view};
use lichenthrope_storage::OsStrExt;
use std::{
    ffi::{CStr, OsStr},
    path::PathBuf,
    sync::{Arc, Mutex, MutexGuard},
};

pub(crate) unsafe fn initialize_font_renderer_font_renderer(this: Ptr) {
    let fonts = Box::new(Mutex::new(Fonts::default()));
    unsafe {
        this.cast::<*mut Mutex<Fonts>>().write(Box::into_raw(fonts));
    }
}
pub(crate) unsafe fn destroy_font_renderer_font_renderer(this: Ptr) {
    let p = unsafe {
        this.cast::<*mut Mutex<Fonts>>()
            .replace(std::ptr::null_mut())
    };
    if !p.is_null() {
        drop(unsafe { Box::from_raw(p) });
    }
}
unsafe fn cache<'a>(this: Ptr) -> MutexGuard<'a, Fonts> {
    // SAFETY: the owning engine releases this pointer after the last
    // drawing and loading tasks join. Never hold it across a script call.
    let fonts = unsafe { &*this.cast::<*const Mutex<Fonts>>().read() };
    fonts.lock().unwrap_or_else(|e| e.into_inner())
}
unsafe fn font_path(file: Ptr) -> Option<PathBuf> {
    let mut path = [0u8; 4096];
    let found = unsafe {
        crate::calls::find_file_path_3(
            view::characters(file).first,
            path.as_mut_ptr(),
            path.len() as i32,
            5,
        )
    };
    if found < 0 {
        return None;
    }
    let path = CStr::from_bytes_until_nul(&path).ok()?;
    Some(PathBuf::from(OsStr::from_bytes(path.to_bytes())))
}
pub(crate) unsafe fn font_renderer_get_font_face_id(this: Ptr, file: Ptr, px: i32) -> i32 {
    let Some(path) = (unsafe { font_path(file) }) else {
        return -1;
    };
    unsafe { cache(this) }
        .face(path.clone(), px)
        .unwrap_or_else(|| {
            eprintln!("Could not read font {}", path.display());
            -1
        })
}
pub(crate) unsafe fn font_renderer_pre_load_font(this: Ptr, file: Ptr) {
    if let Some(path) = unsafe { font_path(file) } {
        unsafe { cache(this) }.load(&path);
    }
}
pub(crate) unsafe fn font_renderer_set_transform(this: Ptr, id: i32, matrix: Ptr, vector: Ptr) {
    let mut pen = Pen::default();
    if !matrix.is_null() {
        pen.matrix = unsafe { matrix.cast::<[i64; 4]>().read_unaligned() };
    }
    if !vector.is_null() {
        pen.origin = unsafe { vector.cast::<[i64; 2]>().read_unaligned() };
    }
    unsafe { cache(this) }.transform(id, pen);
}
pub(super) unsafe fn font_renderer_render_character_bitmap(
    this: Ptr,
    id: i32,
    c: u32,
    flags: u32,
) -> Arc<Glyph> {
    unsafe { cache(this) }.glyph(id, c, flags & 2 != 0, false)
}
pub(super) unsafe fn font_renderer_render_atlas_character_bitmap(
    this: Ptr,
    id: i32,
    c: u32,
) -> Arc<Glyph> {
    unsafe { cache(this) }.glyph(id, c, true, true)
}
pub(crate) unsafe fn font_renderer_get_kerning(this: Ptr, id: i32, a: i8, b: i8, output: Ptr) {
    let kern = unsafe { cache(this) }.kerning(id, a as u8, b as u8);
    unsafe { output.cast::<[i64; 2]>().write_unaligned([kern, 0]) };
}
pub(crate) unsafe fn font_renderer_get_font_info(this: Ptr, id: i32, kind: u32) -> i32 {
    unsafe { cache(this) }.info(id, kind)
}
