//! Asset/Asset/image_sampler from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: image_sampler.cpp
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
#[path = "bindings/image_sampler.rs"]
mod ffi;
const SUFFIX: &std::ffi::CStr = c"_image_sample_cache";
use crate::{NULL, Ptr, Storage, c_text, view};

const IMAGE_SAMPLER_PIXELS: usize = 64;
const IMAGE_SAMPLER_WIDTH: usize = 88;
const IMAGE_SAMPLER_HEIGHT: usize = 92;
const ASSET_PATH: usize = 16;
const IMAGE_SAMPLER_CHECKSUM: usize = 96;
const IMAGE_SAMPLER_MODSOURCE: usize = 60;
const IMAGE_SAMPLER_SUB_ERROR: usize = 56;
const INFO: u32 = 4u32;
const K_DATA_PATHS: u32 = 1u32;
const K_MOD_PATHS: u32 = 4u32;
const K_WRITE_DIR: u32 = 2u32;
const K_MOD_WRITE_DIRS: u32 = 16u32;

/// Borrowed only for a scoped job batch while the surface owns the asset.
pub(crate) unsafe fn weights<'a>(this: Ptr) -> crate::detail::Weights<'a> {
    unsafe {
        let pixels = view::elements::<4>(this.add(IMAGE_SAMPLER_PIXELS));
        crate::detail::Weights {
            pixels: crate::mesh::input(pixels.first.cast(), pixels.len() as usize),
            width: this.add(IMAGE_SAMPLER_WIDTH).cast::<i32>().read(),
            height: this.add(IMAGE_SAMPLER_HEIGHT).cast::<i32>().read(),
        }
    }
}

// ImageSampler::GetInterpolatedColorUV
pub(crate) unsafe extern "C" fn image_sampler_get_interpolated_color_uv(
    this: Ptr,
    x: f32,
    y: f32,
) -> crate::view::Components<4> {
    unsafe {
        let color_storage = std::pin::pin!(Storage::<16>::new(None));
        let color = color_storage.create(|dst| {
            (view::Components::<4>([0.0, 0.0, 0.0, 1.0])).store(dst);
        });
        ffi::lich_detail_sample(
            view::elements::<4>(this.add(IMAGE_SAMPLER_PIXELS)).first,
            view::elements::<4>(this.add(IMAGE_SAMPLER_PIXELS)).len(),
            *this.add(IMAGE_SAMPLER_WIDTH).cast::<i32>(),
            *this.add(IMAGE_SAMPLER_HEIGHT).cast::<i32>(),
            x,
            y,
            true,
            color,
        );
        crate::view::Components::<4>::load(color)
    }
}

// Some shipped terrain colour maps (Therium's snowy_c, for example) only
// have a converted DDS. The CPU sampler needs the original top-level RGBA
// layout. Decode the base mip directly, ignoring lower mips and the optional
// cache trailer. No renderer, GPU readback or texture quality setting enters
// the result.
fn converted_rgba(input: impl std::io::Read) -> Option<image::RgbaImage> {
    use image::{DynamicImage, ImageDecoder, codecs::dds::DdsDecoder};
    let decoder = DdsDecoder::new(input).ok()?;
    let (width, height) = decoder.dimensions();
    if width == 0 || height == 0 || u64::from(width) * u64::from(height) > 8192 * 8192 {
        return None;
    }
    Some(DynamicImage::from_decoder(decoder).ok()?.into_rgba8())
}

fn read_converted(path: &std::ffi::CStr) -> Option<image::RgbaImage> {
    #[cfg(unix)]
    let path = {
        use lichenthrope_storage::OsStrExt;
        std::ffi::OsStr::from_bytes(path.to_bytes())
    };
    #[cfg(not(unix))]
    let path = path.to_str().ok()?;
    converted_rgba(std::io::BufReader::new(std::fs::File::open(path).ok()?))
}

// ImageSampler::Load
pub(crate) unsafe extern "C" fn image_sampler_load(this: Ptr, path: Ptr, _load_flags: u32) -> i32 {
    unsafe {
        // Error descriptions are queried even if the file search fails,
        // before the decoder has opened the image.
        *this.add(IMAGE_SAMPLER_SUB_ERROR).cast::<i32>() = 0;
        let load_path_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let load_path = load_path_storage.create(|dst| {
            ffi::init_basic_string(dst);
        });
        let cache_modsource_storage = std::pin::pin!(Storage::<4>::new(None));
        let cache_modsource = cache_modsource_storage.create(|dst| {
            ffi::init_mod_id(dst);
        });
        let mut loaded_cache: bool = false;
        if {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::cache_file_check_for_cache(
                this.add(ASSET_PATH),
                tmp.create(|dst| {
                    ffi::init_basic_string_2(dst, crate::c_text(SUFFIX));
                }),
                load_path,
                cache_modsource,
                this.add(IMAGE_SAMPLER_CHECKSUM),
            )
        } {
            if ffi::image_sampler_read_cache_file(
                this,
                load_path,
                *this.add(IMAGE_SAMPLER_CHECKSUM).cast::<u16>(),
            ) {
                loaded_cache = true;
                {
                    crate::logging::Line::new(INFO, b"__", b"image_sampler.cpp", 73)
                        .bytes(b"Loaded cache file ")
                        .text(load_path)
                        .newline();
                }
                ffi::mod_id_assign(this.add(IMAGE_SAMPLER_MODSOURCE), cache_modsource);
            }
        }
        if (loaded_cache as i32) == (false as i32) {
            let abs_path_storage = std::pin::pin!(Storage::<2048>::new(None));
            let abs_path = abs_path_storage.zeroed();
            let modsource_storage = std::pin::pin!(Storage::<4>::new(None));
            let modsource = modsource_storage.create(|dst| {
                ffi::init_mod_id(dst);
            });
            if ffi::find_image_path(
                view::characters(path).first,
                abs_path,
                2048i32,
                (((K_DATA_PATHS as i32) | (K_MOD_PATHS as i32)) | (K_WRITE_DIR as i32))
                    | (K_MOD_WRITE_DIRS as i32),
                true,
                NULL,
                false,
                false,
                modsource,
            ) == 1i32.wrapping_neg()
            {
                // Preserve original-file precedence, including user mods.
                // Never cache the lossy fallback as if it were the source.
                if ffi::find_image_path(
                    view::characters(path).first,
                    abs_path,
                    2048,
                    (K_DATA_PATHS | K_MOD_PATHS | K_WRITE_DIR | K_MOD_WRITE_DIRS) as i32,
                    false,
                    NULL,
                    false,
                    true,
                    modsource,
                ) == -1
                {
                    return 2;
                }
                let Some(rgba) = read_converted(std::ffi::CStr::from_ptr(abs_path.cast())) else {
                    *this.add(IMAGE_SAMPLER_SUB_ERROR).cast::<i32>() = 2;
                    return 7;
                };
                *this.add(IMAGE_SAMPLER_WIDTH).cast::<i32>() = rgba.width() as i32;
                *this.add(IMAGE_SAMPLER_HEIGHT).cast::<i32>() = rgba.height() as i32;
                let pixels = this.add(IMAGE_SAMPLER_PIXELS);
                ffi::vector_resize(pixels, (rgba.width() * rgba.height()) as u64);
                std::ptr::copy_nonoverlapping(
                    rgba.as_ptr(),
                    view::elements::<4>(pixels).first,
                    rgba.len(),
                );
                ffi::mod_id_assign(this.add(IMAGE_SAMPLER_MODSOURCE), modsource);
                return 0;
            }
            {
                crate::logging::Line::new(INFO, b"__", b"image_sampler.cpp", 84)
                    .bytes(b"Loading ")
                    .c_string(abs_path)
                    .newline();
            }
            let Some(image) =
                crate::images::raster::rgba(crate::images::raster::filename(abs_path))
            else {
                *this.add(IMAGE_SAMPLER_SUB_ERROR).cast::<i32>() = 1;
                return 7;
            };
            *this.add(IMAGE_SAMPLER_WIDTH).cast::<i32>() = image.width;
            *this.add(IMAGE_SAMPLER_HEIGHT).cast::<i32>() = image.height;
            let pixels = this.add(IMAGE_SAMPLER_PIXELS);
            ffi::vector_resize(pixels, (image.pixels.len() / 4) as u64);
            view::elements::<4>(pixels)
                .write_slice::<[u8; 4]>()
                .copy_from_slice(image.pixels.as_chunks::<4>().0);
            drop(image);
            let write_path_storage = std::pin::pin!(Storage::<2048>::new(None));
            let write_path = write_path_storage.zeroed();
            {
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::format_string(
                    write_path,
                    2048i32,
                    c_text(c"%s%s%s"),
                    view::characters(tmp_4.create(|dst| {
                        ffi::get_write_path(dst, modsource);
                    }))
                    .first,
                    view::characters(path).first,
                    crate::c_text(SUFFIX),
                );
            }
            ffi::mod_id_assign(this.add(IMAGE_SAMPLER_MODSOURCE), modsource);
            {
                let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::image_sampler_write_cache_file(
                    this,
                    tmp_5.create(|dst| {
                        ffi::init_basic_string_2(dst, write_path);
                    }),
                );
            }
        }
        0i32
    }
}

// ImageSampler::GetLoadErrorString
pub(crate) unsafe extern "C" fn image_sampler_get_load_error_string(this: Ptr) -> Ptr {
    unsafe {
        {
            match *this.add(IMAGE_SAMPLER_SUB_ERROR).cast::<i32>() {
                0 => c_text(c""),
                2 => c_text(c"Invalid or unsupported converted DDS image"),
                _ => c_text(c"Invalid or unsupported image"),
            }
        }
    }
}

// ImageSampler::Unload
pub(crate) unsafe extern "C" fn image_sampler_unload(_this: Ptr) {
    {}
}

// ImageSampler::ReportLoad
pub(crate) unsafe extern "C" fn image_sampler_report_load(_this: Ptr) {
    {}
}

// ImageSampler::ReadCacheFile
pub(crate) unsafe extern "C" fn image_sampler_read_cache_file(
    this: Ptr,
    path: Ptr,
    checksum: u16,
) -> bool {
    unsafe {
        let file: Ptr = ffi::my_fopen(view::characters(path).first, c_text(c"rb"));
        if file.is_null() {
            return false;
        }
        let file_closer_storage =
            std::pin::pin!(Storage::<8>::new(Some(ffi::drop_scoped_file_closer)));
        let _file_closer = file_closer_storage.create(|dst| {
            ffi::init_scoped_file_closer(dst, file);
        });
        let mut version: u8 = 0u8;
        ffi::fread((&raw mut version).cast::<u8>(), 1u64, 1i32 as u64, file);
        if (version as i32) != 2i32 {
            return false;
        }
        let mut file_checksum: u16 = 0u16;
        ffi::fread(
            (&raw mut file_checksum).cast::<u8>(),
            2u64,
            1i32 as u64,
            file,
        );
        if ((checksum as i32) != 0i32) && ((checksum as i32) != (file_checksum as i32)) {
            return false;
        }
        ffi::fread(this.add(IMAGE_SAMPLER_WIDTH), 4u64, 1i32 as u64, file);
        ffi::fread(this.add(IMAGE_SAMPLER_HEIGHT), 4u64, 1i32 as u64, file);
        if (*this.add(IMAGE_SAMPLER_WIDTH).cast::<i32>() <= 0i32)
            || (*this.add(IMAGE_SAMPLER_HEIGHT).cast::<i32>() <= 0i32)
        {
            return false;
        }
        ffi::vector_resize(
            this.add(IMAGE_SAMPLER_PIXELS),
            (*this.add(IMAGE_SAMPLER_WIDTH).cast::<i32>())
                .wrapping_mul(*this.add(IMAGE_SAMPLER_HEIGHT).cast::<i32>()) as u64,
        );
        ffi::fread(
            view::elements::<4>(this.add(IMAGE_SAMPLER_PIXELS)).get(0i32 as u64),
            (4u64.wrapping_mul(*this.add(IMAGE_SAMPLER_WIDTH).cast::<i32>() as u64))
                .wrapping_mul(*this.add(IMAGE_SAMPLER_HEIGHT).cast::<i32>() as u64),
            1i32 as u64,
            file,
        );
        true
    }
}

// ImageSampler::WriteCacheFile
pub(crate) unsafe extern "C" fn image_sampler_write_cache_file(this: Ptr, path: Ptr) {
    unsafe {
        let file: Ptr = ffi::my_fopen(view::characters(path).first, c_text(c"wb"));
        if file.is_null() {
            ffi::fatal_error(
                c_text(c"Error"),
                c_text(c"Could not write file \x22%s\x22 because of error \x22%s\x22"),
                view::characters(path).first,
                ffi::strerror(*ffi::errno_location().cast::<i32>()),
            );
        }
        let file_closer_storage =
            std::pin::pin!(Storage::<8>::new(Some(ffi::drop_scoped_file_closer)));
        let _file_closer = file_closer_storage.create(|dst| {
            ffi::init_scoped_file_closer(dst, file);
        });
        let mut version: u8 = 2i32 as u8;
        ffi::fwrite((&raw mut version).cast::<u8>(), 1u64, 1i32 as u64, file);
        ffi::fwrite(this.add(IMAGE_SAMPLER_CHECKSUM), 2u64, 1i32 as u64, file);
        ffi::fwrite(this.add(IMAGE_SAMPLER_WIDTH), 4u64, 1i32 as u64, file);
        ffi::fwrite(this.add(IMAGE_SAMPLER_HEIGHT), 4u64, 1i32 as u64, file);
        ffi::fwrite(
            view::elements::<4>(this.add(IMAGE_SAMPLER_PIXELS)).get(0i32 as u64),
            4u64,
            (*this.add(IMAGE_SAMPLER_WIDTH).cast::<i32>())
                .wrapping_mul(*this.add(IMAGE_SAMPLER_HEIGHT).cast::<i32>()) as u64,
            file,
        );
    }
}

// ImageSampler::NewLoader
pub(crate) unsafe extern "C" fn image_sampler_new_loader(_this: Ptr) -> Ptr {
    unsafe { crate::asset::assetloaderbase::image_sampler() }
}

#[cfg(test)]
mod tests {
    use super::converted_rgba;

    fn sample() -> Vec<u8> {
        let mut bytes = vec![0; 128];
        bytes[0..4].copy_from_slice(b"DDS ");
        for (field, value) in [
            (4, 124u32),
            (8, 0x81007),
            (12, 8),
            (16, 4),
            (20, 32),
            (76, 32),
            (80, 4),
            (108, 0x1000),
        ] {
            bytes[field..field + 4].copy_from_slice(&value.to_le_bytes());
        }
        bytes[84..88].copy_from_slice(b"DXT5");
        // Top and bottom blocks have different colour and alpha.
        for (alpha, rgb) in [(217, 0xf800u16), (83, 0x001f)] {
            bytes.extend_from_slice(&[alpha, 0, 0, 0, 0, 0, 0, 0]);
            bytes.extend_from_slice(&rgb.to_le_bytes());
            bytes.extend_from_slice(&[0; 6]);
        }
        bytes
    }

    #[test]
    fn converted_sampler_keeps_source_orientation_channels_and_alpha() {
        let mut bytes = sample();
        bytes.extend_from_slice(b"cache trailer");
        let image = converted_rgba(&bytes[..]).unwrap();
        assert_eq!(image.dimensions(), (4, 8));
        assert_eq!(image.get_pixel(3, 0).0, [255, 0, 0, 217]);
        assert_eq!(image.get_pixel(0, 7).0, [0, 0, 255, 83]);
    }

    #[test]
    fn rejects_truncated_and_oversized_converted_images() {
        let mut bytes = sample();
        assert!(converted_rgba(&bytes[..159]).is_none());
        bytes[12..16].copy_from_slice(&65536u32.to_le_bytes());
        bytes[16..20].copy_from_slice(&65536u32.to_le_bytes());
        assert!(converted_rgba(&bytes[..]).is_none());
    }
}

crate::asset::lifetime::asset!(
    "12ImageSampler", "5Asset", 104;
    super::image_sampler_report_load, super::image_sampler_new_loader;
    members {
        60 => crate::view::nodes::Unassigned,
        64 => crate::view::nodes::Array<4>,
    }
);
