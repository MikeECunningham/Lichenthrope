//! Graphics/heightmap from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: heightmap.cpp
//      Developer: Wolfire Games LLC
//    Description:
//        License: Read below
//-----------------------------------------------------------------------------
//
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

#[rustfmt::skip]
#[path = "bindings/heightmap.rs"]
mod ffi;
use crate::{NULL, Ptr, Storage, c_text, view};

const HEIGHTMAP_IMAGE_WIDTH: usize = 4;
const HEIGHTMAP_IMAGE_DEPTH: usize = 8;
const HEIGHTMAP_IMAGE_CHECKSUM: usize = 12;
const HEIGHTMAP_IMAGE_HEIGHT_DATA: usize = 16;
const HEIGHTMAP_IMAGE_REL_PATH: usize = 40;
const HEIGHTMAP_IMAGE_MODSOURCE: usize = 0;
const WARNING: u32 = 8u32;
const DOWNSAMPLED: u32 = 1u32;
const K_DATA_PATHS: u32 = 1u32;
const K_MOD_PATHS: u32 = 4u32;

mod samples;
use lichenthrope_storage::OsStrExt;
use samples::{Grid, Header};
use std::{ffi::OsStr, path::Path};

/// Both views are valid only until a change to the corresponding SDK
/// string or vector. No engine callbacks occur while these are borrowed.
unsafe fn path<'a>(file: Ptr) -> &'a Path {
    Path::new(OsStr::from_bytes(unsafe {
        view::characters(file).read_slice()
    }))
}

unsafe fn grid<'a>(this: Ptr) -> Option<Grid<'a>> {
    unsafe {
        let width = this.add(HEIGHTMAP_IMAGE_WIDTH).cast::<i32>().read();
        let depth = this.add(HEIGHTMAP_IMAGE_DEPTH).cast::<i32>().read();
        let values = view::elements::<4>(this.add(HEIGHTMAP_IMAGE_HEIGHT_DATA));
        if width <= 0 || depth <= 0 || values.len() != width as u64 * depth as u64 {
            return None;
        }
        Some(Grid {
            width,
            depth,
            data: values.read_slice(),
        })
    }
}

unsafe fn write_cache(this: Ptr, file: Ptr) -> bool {
    unsafe {
        let Some(grid) = grid(this) else { return false };
        let header = Header {
            width: grid.width,
            depth: grid.depth,
            checksum: this.add(HEIGHTMAP_IMAGE_CHECKSUM).cast::<u16>().read(),
        };
        header.count() == Some(grid.data.len())
            && samples::save_cache(path(file), &header, grid.data).is_ok()
    }
}

const FLOATS: view::vector::Ops = view::vector::Ops::plain(size_of::<f32>());

// Therium uses a grayscale image stored as RGBA for flat terrain.
// Heights retain the original channel count and full 16-bit precision.
// Compact only images with an unambiguous height. Alpha is not elevation.
fn grayscale(samples: &mut [u16], channels: usize) -> bool {
    if !(1..=4).contains(&channels) || !samples.len().is_multiple_of(channels) {
        return false;
    }
    if channels == 1 {
        return true;
    }
    for i in 0..samples.len() / channels {
        let offset = i * channels;
        let height = samples[offset];
        if channels >= 3 && (samples[offset + 1] != height || samples[offset + 2] != height) {
            return false;
        }
        samples[i] = height;
    }
    true
}

fn height_channels(data: &mut [u16], w: i32, h: i32, components: usize) -> bool {
    w > 0
        && h > 0
        && (w as usize)
            .checked_mul(h as usize)
            .and_then(|n| n.checked_mul(components))
            == Some(data.len())
        && grayscale(data, components)
}

unsafe fn decode(data: &[u16], w: i32, h: i32, width: i32, depth: i32, target: Ptr) -> bool {
    let Some(count) = (Header {
        width,
        depth,
        checksum: 0,
    })
    .count() else {
        return false;
    };
    unsafe {
        let pixels = &data[..w as usize * h as usize];
        FLOATS.resize(target, count as u64);
        let samples = view::elements::<4>(target).write_slice();
        samples::resample(
            pixels,
            w as usize,
            h as usize,
            samples,
            width as usize,
            depth as usize,
        );
    }
    true
}

// HeightmapImage::ReadCacheFile
pub(crate) unsafe extern "C" fn heightmap_image_read_cache_file(
    this: Ptr,
    file: Ptr,
    expected: u16,
) -> bool {
    unsafe {
        let Some((header, samples)) = samples::read_cache(path(file), expected) else {
            return false;
        };
        let data = this.add(HEIGHTMAP_IMAGE_HEIGHT_DATA);
        FLOATS.resize(data, samples.len() as u64);
        view::elements::<4>(data)
            .write_slice()
            .copy_from_slice(&samples);
        this.add(HEIGHTMAP_IMAGE_WIDTH)
            .cast::<i32>()
            .write(header.width);
        this.add(HEIGHTMAP_IMAGE_DEPTH)
            .cast::<i32>()
            .write(header.depth);
        this.add(HEIGHTMAP_IMAGE_CHECKSUM)
            .cast::<u16>()
            .write(header.checksum);
        true
    }
}

// HeightmapImage::WriteCacheFile
pub(crate) unsafe extern "C" fn heightmap_image_write_cache_file(this: Ptr, file: Ptr) {
    unsafe {
        if !write_cache(this, file) {
            {
                crate::logging::Line::new(WARNING, b"__", b"heightmap.cpp", 59)
                    .bytes(b"Unable to write height cache ")
                    .text(file)
                    .newline();
            }
        }
    }
}

// HeightmapImage::GetHeight
pub(crate) unsafe extern "C" fn heightmap_image_get_height(this: Ptr, x: i32, z: i32) -> f32 {
    unsafe { grid(this).map_or(0., |grid| grid.at(x, z)) }
}

// HeightmapImage::LoadData
pub(crate) unsafe extern "C" fn heightmap_image_load_data(
    this: Ptr,
    rel_path: Ptr,
    scaled: u32,
) -> bool {
    unsafe {
        ffi::vector_clear(this.add(HEIGHTMAP_IMAGE_HEIGHT_DATA));
        ffi::basic_string_assign(this.add(HEIGHTMAP_IMAGE_REL_PATH), rel_path);
        let cache_suffix_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let cache_suffix = cache_suffix_storage.create(|dst| {
            ffi::init_basic_string(dst, c_text(c"_hmcache"));
        });
        if (scaled as i32) == (DOWNSAMPLED as i32) {
            ffi::basic_string_add_assign(cache_suffix, c_text(c"_scaled"));
        }
        let load_path_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let load_path = load_path_storage.create(|dst| {
            ffi::init_basic_string_2(dst);
        });
        let load_modsource_storage = std::pin::pin!(Storage::<4>::new(None));
        let load_modsource = load_modsource_storage.create(|dst| {
            ffi::init_mod_id(dst);
        });
        if ffi::cache_file_check_for_cache(
            this.add(HEIGHTMAP_IMAGE_REL_PATH),
            cache_suffix,
            load_path,
            load_modsource,
            this.add(HEIGHTMAP_IMAGE_CHECKSUM),
        ) {
            if ffi::heightmap_image_read_cache_file(
                this,
                load_path,
                *this.add(HEIGHTMAP_IMAGE_CHECKSUM).cast::<u16>(),
            ) {
                ffi::mod_id_assign(this.add(HEIGHTMAP_IMAGE_MODSOURCE), load_modsource);
                return true;
            }
        }
        let abs_path_storage = std::pin::pin!(Storage::<2048>::new(None));
        let abs_path = abs_path_storage.zeroed();
        let modsource_storage = std::pin::pin!(Storage::<4>::new(None));
        let modsource = modsource_storage.create(|dst| {
            ffi::init_mod_id(dst);
        });
        ffi::find_file_path(
            view::characters(rel_path).first,
            abs_path,
            2048i32,
            (K_DATA_PATHS as i32) | (K_MOD_PATHS as i32),
            true,
            NULL,
            modsource,
        );
        ffi::mod_id_assign(this.add(HEIGHTMAP_IMAGE_MODSOURCE), modsource);
        let Some(mut image) =
            crate::images::raster::heights(crate::images::raster::filename(abs_path))
        else {
            ffi::fatal_error(
                c_text(c"Error"),
                c_text(c"Could not load heightmap: %s"),
                view::characters(rel_path).first,
            );
            return false;
        };
        let (data, img_width, img_height, num_comp) =
            (&mut image.pixels, image.width, image.height, image.channels);
        if scaled != 0u32 {
            *this.add(HEIGHTMAP_IMAGE_WIDTH).cast::<i32>() = 1024i32;
            *this.add(HEIGHTMAP_IMAGE_DEPTH).cast::<i32>() = 1024i32;
        } else {
            *this.add(HEIGHTMAP_IMAGE_WIDTH).cast::<i32>() = img_width;
            *this.add(HEIGHTMAP_IMAGE_DEPTH).cast::<i32>() = img_height;
        }
        if !height_channels(data, img_width, img_height, num_comp)
            || !decode(
                data,
                img_width,
                img_height,
                *this.add(HEIGHTMAP_IMAGE_WIDTH).cast::<i32>(),
                *this.add(HEIGHTMAP_IMAGE_DEPTH).cast::<i32>(),
                this.add(HEIGHTMAP_IMAGE_HEIGHT_DATA),
            )
        {
            drop(image);
            ffi::fatal_error_2(
                c_text(c"Error"),
                c_text(c"Expected a 16-bit grayscale heightmap with valid dimensions."),
            );
            false
        } else {
            drop(image);
            let path_storage = std::pin::pin!(Storage::<2048>::new(None));
            let path = path_storage.zeroed();
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::format_string(
                    path,
                    2048i32,
                    c_text(c"%s%s%s"),
                    view::characters(tmp.create(|dst| {
                        ffi::get_write_path(dst, modsource);
                    }))
                    .first,
                    view::characters(rel_path).first,
                    view::characters(cache_suffix).first,
                );
            }
            {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::heightmap_image_write_cache_file(
                    this,
                    tmp_2.create(|dst| {
                        ffi::init_basic_string(dst, path);
                    }),
                );
            }
            true
        }
    }
}

/// The height map is embedded at the front of both full and minimal terrain.
pub(crate) unsafe extern "C" fn init_image(dst: Ptr) {
    unsafe {
        dst.write_bytes(0, 72);
        dst.add(HEIGHTMAP_IMAGE_MODSOURCE).cast::<i32>().write(-1);
        crate::text::empty(dst.add(HEIGHTMAP_IMAGE_REL_PATH));
    }
}

pub(crate) unsafe extern "C" fn release_image(dst: Ptr) {
    use crate::view::nodes::{Array, Field};
    unsafe {
        crate::text::destroy(dst.add(HEIGHTMAP_IMAGE_REL_PATH));
        Array::<4>::release(dst.add(HEIGHTMAP_IMAGE_HEIGHT_DATA));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn height_is_independent_of_alpha_and_storage_channels() {
        for count in 1..=4 {
            let mut samples = Vec::new();
            let expected = [0, 129, 3008, u16::MAX];
            for height in expected {
                samples.extend(std::iter::repeat_n(height, if count >= 3 { 3 } else { 1 }));
                if count % 2 == 0 {
                    samples.push(!height)
                }
            }
            assert!(grayscale(&mut samples, count));
            assert_eq!(samples[..expected.len()], expected);
        }
    }

    #[test]
    fn reject_color_bad_stride_and_dimensions_before_sampling() {
        assert!(!grayscale(&mut [9, 9, 9, 7, 8, 9], 3));
        assert!(!grayscale(&mut [2, 2, 2, 0, 2, 2, 3, 0], 4));
        assert!(!grayscale(&mut [0; 3], 2));
        assert!(!grayscale(&mut [], 0));
        assert!(!grayscale(&mut [], 5));
        assert!(!height_channels(&mut [], -1, 1, 4));
        assert!(!height_channels(&mut [], i32::MAX, 1, 2));
    }
}
