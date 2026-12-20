//! Images/texture_data from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: texture_data.cpp
//      Developer: Wolfire Games LLC
//         Author: Phillip Isola
//    Description: Generic storage texture image data.
//                 Reading and writing from/to various image formats.
//        License: Read below
//-----------------------------------------------------------------------------
//
//   Copyright 2022 Wolfire Games LLC
//
//   Licensed under the Apache License, Version 2.0 (the "License");
//   you may not use this file except in compliance with the License.
//   You may obtain a copy of the License at
//
//       http://www.apache.org/licenses/LICENSE-2.0
//
//   Unless required by applicable law or agreed to in writing, software
//   distributed under the License is distributed on an "AS IS" BASIS,
//   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
//   See the License for the specific language governing permissions and
//   limitations under the License.
//
//-----------------------------------------------------------------------------

use super::raster;
use crate::{NULL, Ptr};
mod readback;
pub(crate) mod surface;
use surface::Texture;
const PIXEL_FMT_A8_R8_G8_B8: u32 = 1094862674u32;
const PIXEL_FMT_DXT1: u32 = 827611204u32;
const PIXEL_FMT_DXT1_A: u32 = 1093752900u32;
const PIXEL_FMT_DXT2: u32 = 844388420u32;
const PIXEL_FMT_DXT3: u32 = 861165636u32;
const PIXEL_FMT_DXT4: u32 = 877942852u32;
const PIXEL_FMT_DXT5: u32 = 894720068u32;
const PIXEL_FMT_R8_G8_B8: u32 = 2017609554u32;
pub(crate) unsafe fn is_pow2(v: i32) -> bool {
    (v & v.wrapping_sub(1)) == 0
}
pub(crate) unsafe fn texture_data_is_cube(this: Ptr) -> bool {
    let t = unsafe { &*this.cast::<Texture>() };
    t.faces == 6
}
pub(crate) unsafe fn texture_data_is_compressed(this: Ptr) -> bool {
    let t = unsafe { &*this.cast::<Texture>() };
    t.compressed()
}
pub(crate) unsafe fn texture_data_has_mipmaps(this: Ptr) -> bool {
    let t = unsafe { &*this.cast::<Texture>() };
    t.levels > 1
}
pub(crate) unsafe fn texture_data_get_width(this: Ptr) -> u32 {
    let t = unsafe { &*this.cast::<Texture>() };
    t.plane(0, 0).map_or(0, |p| p.size.width)
}
pub(crate) unsafe fn texture_data_get_height(this: Ptr) -> u32 {
    let t = unsafe { &*this.cast::<Texture>() };
    t.plane(0, 0).map_or(0, |p| p.size.height)
}
pub(crate) unsafe fn texture_data_get_mip_width(this: Ptr, mip: u32) -> u32 {
    let t = unsafe { &*this.cast::<Texture>() };
    t.plane(0, mip).map_or(0, |p| p.size.width)
}
pub(crate) unsafe fn texture_data_get_mip_height(this: Ptr, mip: u32) -> u32 {
    let t = unsafe { &*this.cast::<Texture>() };
    t.plane(0, mip).map_or(0, |p| p.size.height)
}
pub(crate) unsafe fn texture_data_get_num_faces(this: Ptr) -> u32 {
    let t = unsafe { &*this.cast::<Texture>() };
    t.faces
}
pub(crate) unsafe fn texture_data_get_mip_levels(this: Ptr) -> u32 {
    let t = unsafe { &*this.cast::<Texture>() };
    t.levels
}
pub(crate) unsafe fn texture_data_get_gl_base_format(this: Ptr) -> u32 {
    let t = unsafe { &*this.cast::<Texture>() };
    t.gl().0
}
pub(crate) unsafe fn texture_data_get_gl_internal_format(this: Ptr) -> u32 {
    let t = unsafe { &*this.cast::<Texture>() };
    t.gl().1
}
pub(crate) unsafe fn texture_data_get_gl_type(this: Ptr) -> u32 {
    let t = unsafe { &*this.cast::<Texture>() };
    t.gl().2
}
pub(crate) unsafe fn texture_data_get_mip_data_size(this: Ptr, face: u32, mip: u32) -> u32 {
    let t = unsafe { &*this.cast::<Texture>() };
    t.plane(face, mip).map_or(0, |p| p.range.len() as u32)
}
pub(crate) unsafe fn texture_data_get_mip_data(this: Ptr, face: u32, mip: u32) -> Ptr {
    let t = unsafe { &*this.cast::<Texture>() };
    t.data(face, mip).map_or(NULL, |b| b.as_ptr().cast_mut())
}
pub(crate) unsafe fn texture_data_load(this: Ptr, abs_path: Ptr) -> bool {
    let t = unsafe { &mut *this.cast::<Texture>() };
    let path = unsafe { raster::filename(abs_path) };
    match Texture::load(path) {
        Ok(next) => {
            *t = next;
            true
        }
        Err(e) => {
            eprintln!("Failed to load texture {} ({e})", path.display());
            false
        }
    }
}
pub(crate) unsafe fn texture_data_ensure_in_ram(this: Ptr) -> bool {
    let t = unsafe { &mut *this.cast::<Texture>() };
    if t.pixels.is_some() {
        return true;
    }
    let Ok(mut next) = Texture::load(&t.source) else {
        return false;
    };
    next.color_space = t.color_space;
    *t = next;
    true
}
pub(crate) unsafe fn texture_data_set_color_space(this: Ptr, color_space: u32) {
    let t = unsafe { &mut *this.cast::<Texture>() };
    t.color_space = color_space;
}
pub(crate) unsafe fn texture_data_generate_mipmaps(this: Ptr) -> bool {
    let t = unsafe { &mut *this.cast::<Texture>() };
    t.mipmaps().is_ok()
}
pub(crate) unsafe fn texture_data_convert_dxt(this: Ptr, format: u32, quality: u32) -> bool {
    let t = unsafe { &mut *this.cast::<Texture>() };
    t.convert(format, quality).is_ok()
}
pub(crate) unsafe fn texture_data_save_dds(this: Ptr, abs_path: Ptr) -> bool {
    let t = unsafe { &*this.cast::<Texture>() };
    t.save(unsafe { raster::filename(abs_path) }, false).is_ok()
}
pub(crate) unsafe fn texture_data_unload_data(this: Ptr) {
    let t = unsafe { &mut *this.cast::<Texture>() };
    t.pixels = None;
}
pub(crate) unsafe fn texture_data_get_color_space(this: Ptr) -> u32 {
    unsafe { (*this.cast::<Texture>()).color_space }
}

// GL upload base format, internal format and component type. Compressed
// uploads take only an internal format. DXT2/DXT4 retain their stored
// premultiplication while using the DXT3/DXT5 block layouts.
fn upload_format(format: u32, linear: bool) -> Option<(u32, u32, u32)> {
    let compressed = if linear { 0x83f0 } else { 0x8c4c };
    Some(match format {
        PIXEL_FMT_DXT1 => (0, compressed, 0),
        PIXEL_FMT_DXT1_A => (0, compressed + 1, 0),
        PIXEL_FMT_DXT2 | PIXEL_FMT_DXT3 => (0, compressed + 2, 0),
        PIXEL_FMT_DXT4 | PIXEL_FMT_DXT5 => (0, compressed + 3, 0),
        PIXEL_FMT_R8_G8_B8 => (0x1907, if linear { 0x8051 } else { 0x8c41 }, 0x1401),
        PIXEL_FMT_A8_R8_G8_B8 => (0x1908, if linear { 0x8058 } else { 0x8c43 }, 0x8367),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gl_uploads_match_both_color_spaces() {
        for (format, internal, srgb) in [
            (PIXEL_FMT_DXT1, 33776, 35916),
            (PIXEL_FMT_DXT1_A, 33777, 35917),
            (PIXEL_FMT_DXT2, 33778, 35918),
            (PIXEL_FMT_DXT3, 33778, 35918),
            (PIXEL_FMT_DXT4, 33779, 35919),
            (PIXEL_FMT_DXT5, 33779, 35919),
        ] {
            assert_eq!(upload_format(format, true), Some((0, internal, 0)));
            assert_eq!(upload_format(format, false), Some((0, srgb, 0)));
        }
        for (linear, rgb, rgba) in [(true, 32849, 32856), (false, 35905, 35907)] {
            assert_eq!(
                upload_format(PIXEL_FMT_R8_G8_B8, linear),
                Some((6407, rgb, 5121))
            );
            assert_eq!(
                upload_format(PIXEL_FMT_A8_R8_G8_B8, linear),
                Some((6408, rgba, 33639))
            );
            assert_eq!(upload_format(0, linear), None);
        }
    }
}

pub(crate) mod lifetime;
