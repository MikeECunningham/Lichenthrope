// SPDX-License-Identifier: Apache-2.0
//! Image decoding and export. Keep owned, typed pixels all the way to
//! the destination, including the original precision of height fields.
use image::{
    DynamicImage, ExtendedColorType, ImageEncoder, ImageReader,
    codecs::{jpeg::JpegEncoder, png::PngEncoder},
};
use std::{
    fs,
    io::{BufWriter, Read, Write},
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
};

static FLIP: AtomicBool = AtomicBool::new(false);

pub(crate) fn set_flip(value: bool) {
    FLIP.store(value, Ordering::Release);
}

pub(crate) struct Raster<T> {
    pub(crate) width: i32,
    pub(crate) height: i32,
    pub(crate) channels: usize,
    pub(crate) pixels: Vec<T>,
}

pub(super) fn source(path: &Path) -> Result<DynamicImage, String> {
    if path
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("psd"))
    {
        let bytes = fs::read(path).map_err(|e| e.to_string())?;
        let doc = psd::Psd::from_bytes(&bytes).map_err(|e| format!("{e:?}"))?;
        return image::RgbaImage::from_raw(doc.width(), doc.height(), doc.rgba())
            .map(DynamicImage::ImageRgba8)
            .ok_or_else(|| "Invalid Photoshop pixel buffer".into());
    }
    let reader = ImageReader::open(path)
        .and_then(ImageReader::with_guessed_format)
        .map_err(|e| e.to_string())?;
    reader.decode().map_err(|e| e.to_string())
}

fn oriented(im: DynamicImage, flip: bool) -> DynamicImage {
    if flip { im.flipv() } else { im }
}

pub(super) fn samples(im: DynamicImage) -> Vec<u8> {
    // The original sampler discards low bits of 16-bit images.
    match im {
        DynamicImage::ImageLuma16(_)
        | DynamicImage::ImageLumaA16(_)
        | DynamicImage::ImageRgb16(_)
        | DynamicImage::ImageRgba16(_) => im
            .into_rgba16()
            .into_raw()
            .into_iter()
            .map(|s| (s >> 8) as u8)
            .collect(),
        _ => im.into_rgba8().into_raw(),
    }
}
fn read(path: &Path) -> Option<DynamicImage> {
    let result = source(path)
        .inspect_err(|e| eprintln!("Image {}: {e}", path.display()))
        .ok()?;
    (result.width() > 0
        && result.height() > 0
        && result.width() <= i32::MAX as u32
        && result.height() <= i32::MAX as u32)
        .then(|| oriented(result, FLIP.load(Ordering::Acquire)))
}

/// A common sharpness/footstep map is already stored bottom-up, just
/// as the sampler needs it. Keep the general decoder for every other
/// layout, including palettes, RLE, alternate origins and high precision.
fn packed_bgra<'a>(
    mut input: impl Read,
    size: u64,
    output: impl FnOnce(usize) -> &'a mut [[u8; 4]],
) -> Option<(u32, u32)> {
    let mut header = [0u8; 18];
    input.read_exact(&mut header).ok()?;
    if header[..3] != [0, 0, 2] || header[16..] != [32, 8] {
        return None;
    }
    let w = u16::from_le_bytes([header[12], header[13]]) as u32;
    let h = u16::from_le_bytes([header[14], header[15]]) as u32;
    let count = w * h;
    if count == 0 || count > 8192 * 8192 || size < 18 + u64::from(count) * 4 {
        return None;
    }
    let pixels = output(count as usize);
    input.read_exact(pixels.as_flattened_mut()).ok()?;
    for pixel in pixels {
        pixel.swap(0, 2);
    }
    Some((w, h))
}

pub(crate) fn sample_into<'a>(
    path: &Path,
    mut allocate: impl FnMut(usize) -> &'a mut [[u8; 4]],
) -> Option<(i32, i32)> {
    if FLIP.load(Ordering::Acquire)
        && path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("tga"))
        && let Ok(file) = fs::File::open(path)
        && let Ok(meta) = file.metadata()
        && let Some((w, h)) = packed_bgra(file, meta.len(), &mut allocate)
    {
        return Some((w as i32, h as i32));
    }
    let image = read(path)?;
    let size = (image.width() as i32, image.height() as i32);
    let bytes = samples(image);
    let pixels = bytes.as_chunks::<4>().0;
    allocate(pixels.len()).copy_from_slice(pixels);
    Some(size)
}

fn elevation(image: DynamicImage) -> Raster<u16> {
    let (width, height, channels) = (
        image.width() as i32,
        image.height() as i32,
        image.color().channel_count() as usize,
    );
    let pixels = match channels {
        1 => image.into_luma16().into_raw(),
        2 => image.into_luma_alpha16().into_raw(),
        3 => image.into_rgb16().into_raw(),
        _ => image.into_rgba16().into_raw(),
    };
    Raster {
        width,
        height,
        channels,
        pixels,
    }
}
pub(crate) fn heights(path: &Path) -> Option<Raster<u16>> {
    read(path).map(elevation)
}

fn dimensions(width: u64, height: u64, channels: usize) -> Option<(u32, u32, usize)> {
    let width = u32::try_from(width).ok()?;
    let height = u32::try_from(height).ok()?;
    let bytes = (width as usize)
        .checked_mul(height as usize)?
        .checked_mul(channels)?;
    (bytes > 0 && bytes <= isize::MAX as usize).then_some((width, height, bytes))
}

pub(super) fn scaled(
    rgba: &[u8],
    width: u64,
    height: u64,
    levels: u16,
) -> Option<(u32, u32, Vec<u8>)> {
    let (w, h, size) = dimensions(width, height, 4)?;
    if rgba.len() != size {
        return None;
    }
    if levels == 0 {
        return Some((w, h, rgba.to_vec()));
    }
    let factor = 1u32.checked_shl(levels.into())?;
    let (new_w, new_h, bytes) = dimensions(
        w.checked_mul(factor)? as u64,
        h.checked_mul(factor)? as u64,
        4,
    )?;
    let mut expanded = Vec::new();
    expanded.try_reserve_exact(bytes).ok()?;
    for row in rgba.chunks_exact(w as usize * 4) {
        let start = expanded.len();
        for pixel in row.chunks_exact(4) {
            for _ in 0..factor {
                expanded.extend_from_slice(pixel)
            }
        }
        let end = expanded.len();
        for _ in 1..factor {
            expanded.extend_from_within(start..end)
        }
    }
    Some((new_w, new_h, expanded))
}

pub(crate) fn jpeg(rgb: &[u8], w: u32, h: u32, quality: u8) -> Option<Vec<u8>> {
    if dimensions(w.into(), h.into(), 3)?.2 != rgb.len() || w > 65535 || h > 65535 {
        return None;
    }
    let mut encoded = Vec::new();
    JpegEncoder::new_with_quality(&mut encoded, quality)
        .encode(rgb, w, h, ExtendedColorType::Rgb8)
        .ok()?;
    Some(encoded)
}

#[derive(Copy, Clone)]
pub(super) enum Capture {
    Bgra(u16),
    Transparent(u16),
    Screenshot,
    Jpeg,
}

pub(super) fn write(
    path: &Path,
    data: &[u8],
    width: u64,
    height: u64,
    kind: Capture,
) -> image::ImageResult<()> {
    use Capture::*;
    let invalid = || std::io::Error::from(std::io::ErrorKind::InvalidInput);
    let channels = match kind {
        Bgra(_) | Transparent(_) => 4,
        _ => 3,
    };
    let (w, h, n) = dimensions(width, height, channels).ok_or_else(invalid)?;
    if data.len() != n {
        return Err(invalid().into());
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    if matches!(kind, Jpeg) {
        return Ok(fs::write(path, jpeg(data, w, h, 85).ok_or_else(invalid)?)?);
    }
    let (w, h, bytes, color) = match kind {
        Screenshot => {
            let pixels = data
                .chunks_exact(3 * w as usize)
                .rev()
                .flat_map(|row| {
                    row.as_chunks::<3>()
                        .0
                        .iter()
                        .flat_map(|&[b, g, r]| [r, g, b])
                })
                .collect();
            (w, h, pixels, ExtendedColorType::Rgb8)
        }
        Transparent(levels) => {
            let (w, h, mut pix) = scaled(data, width, height, levels).ok_or_else(invalid)?;
            for p in pix.chunks_exact_mut(4) {
                let alpha = p[3] as f32 / 255.;
                for c in &mut p[..3] {
                    *c = if alpha == 0. {
                        0
                    } else {
                        (*c as f32 / 255. / alpha * 255.) as u8
                    };
                }
            }
            (w, h, pix, ExtendedColorType::Rgba8)
        }
        Bgra(levels) => {
            let up;
            let (w, h, pix) = if levels == 0 {
                (w, h, data)
            } else {
                up = scaled(data, width, height, levels).ok_or_else(invalid)?;
                (up.0, up.1, &up.2[..])
            };
            let rgb = pix
                .as_chunks::<4>()
                .0
                .iter()
                .flat_map(|&[b, g, r, _]| [r, g, b])
                .collect();
            (w, h, rgb, ExtendedColorType::Rgb8)
        }
        Jpeg => unreachable!(),
    };
    let mut file = BufWriter::new(fs::File::create(path)?);
    PngEncoder::new(&mut file).write_image(&bytes, w, h, color)?;
    Ok(file.flush()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packed_bottom_up_sampler_matches_the_general_decoder() {
        let mut data = vec![0u8; 18];
        data[2] = 2;
        data[12] = 37;
        data[14] = 3;
        data[16] = 32;
        data[17] = 8;
        data.extend((0..37 * 3 * 4).map(|v| (v * 31) as u8));
        let reference =
            image::load_from_memory_with_format(&data, image::ImageFormat::Tga).unwrap();
        let mut pixels = Vec::new();
        let dimensions = packed_bgra(data.as_slice(), data.len() as u64, |n| {
            pixels.resize(n, [0; 4]);
            &mut pixels
        });
        assert_eq!(dimensions, Some((37, 3)));
        assert_eq!(pixels.as_flattened(), samples(reference.flipv()));
        for (k, val) in [(0, 1), (1, 1), (2, 10), (14, 0), (16, 24), (17, 40)] {
            let mut unsupported = data.clone();
            unsupported[k] = val;
            assert_eq!(
                packed_bgra(unsupported.as_slice(), u64::MAX, |_| panic!()),
                None
            );
        }
        assert_eq!(
            packed_bgra(data.as_slice(), data.len() as u64 - 1, |_| panic!()),
            None
        );
    }
    #[test]
    fn precision_and_flip() {
        let gray =
            DynamicImage::ImageLuma8(image::GrayImage::from_raw(1, 2, vec![0, 127]).unwrap());
        assert_eq!(elevation(oriented(gray, true)).pixels, [127 * 257, 0]);
        let full = DynamicImage::ImageLuma16(
            image::ImageBuffer::from_raw(2, 1, vec![12345, 0xff]).unwrap(),
        );
        assert_eq!(samples(full.clone()), [48, 48, 48, 255, 0, 0, 0, 255]);
        assert_eq!(elevation(full).pixels, [12345, 255]);
    }
    #[test]
    fn save_screen_and_terrain() {
        let path = std::env::temp_dir().join(format!("lt-export-{}.png", std::process::id()));
        write(
            &path,
            &[0, 10, 255, 100, 200, 51],
            1,
            2,
            Capture::Screenshot,
        )
        .unwrap();
        assert_eq!(
            source(&path).unwrap().to_rgb8().into_raw(),
            [51, 200, 100, 255, 10, 0]
        );
        write(&path, &[1, 2, 3, 0], 1, 1, Capture::Bgra(1)).unwrap();
        assert_eq!(
            source(&path).unwrap().to_rgb8().into_raw(),
            [3, 2, 1].repeat(4)
        );
        fs::remove_file(&path).unwrap();
        assert!(scaled(&[1; 4], 1, 1, 32).is_none());
        assert!(jpeg(&[0; 4], 2, 2, 85).is_none());
        assert_eq!(
            image::load_from_memory(&jpeg(&[7; 36], 3, 4, 80).unwrap())
                .unwrap()
                .height(),
            4
        );
    }
}

/// The caller owns the NUL-terminated path and must keep it alive for
/// the duration of this read. Non-UTF-8 names never pass through String.
pub(crate) unsafe fn filename<'a>(file: crate::Ptr) -> &'a Path {
    use lichenthrope_storage::OsStrExt;
    use std::ffi::{CStr, OsStr};
    Path::new(OsStr::from_bytes(
        unsafe { CStr::from_ptr(file.cast()) }.to_bytes(),
    ))
}
