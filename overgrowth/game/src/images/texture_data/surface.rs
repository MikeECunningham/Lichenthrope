// SPDX-License-Identifier: Apache-2.0
//! A texture is a face-major list of planes into a single allocation.
//! Compressed DDS planes are uploaded verbatim. Mips share storage across
//! copies and converting a texture atomically replaces its chain.
use super::*;
use dds::{
    ColorFormat, CompressionQuality, EncodeOptions, Format, ImageView, ImageViewMut, Size,
    header::{Header, ParseOptions},
};
use std::{
    borrow::Cow,
    fs,
    io::{self, Write},
    ops::Range,
    path::Path,
    sync::Arc,
};

const MAX_BYTES: usize = 1 << 30;
fn invalid() -> io::Error {
    io::ErrorKind::InvalidData.into()
}
fn bad(e: impl ToString) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, e.to_string())
}

fn size(w: u32, h: u32) -> io::Result<Size> {
    if w == 0
        || h == 0
        || w > 32768
        || h > 32768
        || u64::from(w) * u64::from(h) * 4 > MAX_BYTES as u64
    {
        return Err(invalid());
    }
    Ok(Size {
        width: w,
        height: h,
    })
}
fn format(id: u32) -> Format {
    match id {
        PIXEL_FMT_DXT1 | PIXEL_FMT_DXT1_A => Format::BC1_UNORM,
        PIXEL_FMT_DXT2 | PIXEL_FMT_DXT3 => Format::BC2_UNORM,
        PIXEL_FMT_DXT4 | PIXEL_FMT_DXT5 => Format::BC3_UNORM,
        _ => Format::R8G8B8A8_UNORM,
    }
}
fn bc(id: u32) -> bool {
    matches!(
        id,
        PIXEL_FMT_DXT1
            | PIXEL_FMT_DXT1_A
            | PIXEL_FMT_DXT2
            | PIXEL_FMT_DXT3
            | PIXEL_FMT_DXT4
            | PIXEL_FMT_DXT5
    )
}

#[derive(Debug, Clone)]
pub(crate) struct Plane {
    pub size: Size,
    pub range: Range<usize>,
}
impl Plane {
    fn rgba<'a>(&self, format_id: u32, src: &'a [u8]) -> io::Result<Cow<'a, [u8]>> {
        let mut data = src.get(self.range.clone()).ok_or_else(invalid)?;
        if !bc(format_id) {
            return Ok(Cow::Borrowed(data));
        }
        let mut result = vec![0; self.size.pixels() as usize * 4];
        let view =
            ImageViewMut::new(&mut result, self.size, ColorFormat::RGBA_U8).ok_or_else(invalid)?;
        dds::decode(&mut data, view, format(format_id), &Default::default()).map_err(bad)?;
        Ok(Cow::Owned(result))
    }
}

#[derive(Clone, Default)]
pub(crate) struct Texture {
    pub source: std::path::PathBuf,
    pub faces: u32,
    pub levels: u32,
    pub id: u32,
    pub color_space: u32,
    pub planes: Vec<Plane>,
    pub pixels: Option<Arc<Vec<u8>>>,
}
impl Texture {
    pub fn plane(&self, face: u32, level: u32) -> Option<&Plane> {
        if face >= self.faces || level >= self.levels {
            return None;
        }
        self.planes.get((face * self.levels + level) as usize)
    }
    pub fn data(&self, face: u32, level: u32) -> Option<&[u8]> {
        self.pixels
            .as_ref()?
            .get(self.plane(face, level)?.range.clone())
    }
    pub fn compressed(&self) -> bool {
        bc(self.id)
    }
    pub fn gl(&self) -> (u32, u32, u32) {
        upload_format(self.id, self.color_space == 0).unwrap_or_default()
    }
    fn new_rgba(sz: Size, data: Vec<u8>) -> io::Result<Self> {
        if data.len() != sz.pixels() as usize * 4 {
            return Err(invalid());
        }
        Ok(Self {
            faces: 1,
            levels: 1,
            id: PIXEL_FMT_A8_R8_G8_B8,
            planes: vec![Plane {
                size: sz,
                range: 0..data.len(),
            }],
            pixels: Some(Arc::new(data)),
            ..Default::default()
        })
    }
    pub fn load(path: &Path) -> io::Result<Self> {
        let ext = path.extension().unwrap_or_default().to_ascii_lowercase();
        let mut texture = if ext == "dds" || ext == "ddz" || ext == "crn" {
            if fs::metadata(path)?.len() > MAX_BYTES as u64 {
                return Err(invalid());
            }
            let bytes = fs::read(path)?;
            if bytes.starts_with(b"DDS ") {
                Self::dds(bytes)?
            } else if bytes.starts_with(b"LTZ1") {
                let n = u32::from_le_bytes(bytes.get(4..8).ok_or_else(invalid)?.try_into().unwrap())
                    as usize;
                let payload = bytes.get(8..8 + n).ok_or_else(invalid)?;
                let raw = crate::online::message::wire::compression::unpack(payload, MAX_BYTES)
                    .ok_or_else(invalid)?;
                Self::dds(raw)?
            } else {
                let mut info = texture2ddecoder::CrnTextureInfo::default();
                if !info.crnd_get_texture_info(&bytes, bytes.len() as u32) || info.faces != 1 {
                    return Err(invalid());
                }
                let sz = size(info.width, info.height)?;
                let mut out = vec![0u32; sz.pixels() as usize];
                texture2ddecoder::decode_crunch(
                    &bytes,
                    sz.width as usize,
                    sz.height as usize,
                    &mut out,
                )
                .map_err(bad)?;
                let mut rgba = Vec::with_capacity(out.len() * 4);
                for c in out {
                    let [b, g, r, a] = c.to_le_bytes();
                    rgba.extend([r, g, b, a]);
                }
                let mut tex = Self::new_rgba(sz, rgba)?;
                if info.levels > 1 {
                    tex.mipmaps()?;
                }
                tex
            }
        } else {
            let image = raster::source(path).map_err(bad)?;
            let sz = size(image.width(), image.height())?;
            Self::new_rgba(sz, raster::samples(image))?
        };
        texture.source = path.to_owned();
        let name = path.to_string_lossy().to_ascii_lowercase();
        texture.color_space = u32::from(name.contains("_c.") || name.contains("_color."));
        Ok(texture)
    }
    fn dds(bytes: Vec<u8>) -> io::Result<Self> {
        let mut rest = &bytes[..];
        let header = Header::read(
            &mut rest,
            &ParseOptions::new_permissive(Some(bytes.len() as u64)),
        )
        .map_err(bad)?;
        let dims = size(header.width(), header.height())?;
        let levels = header.mipmap_count().get();
        if header.is_volume()
            || header.array_size() != 1
            || levels > 1 + dims.width.max(dims.height).ilog2()
        {
            return Err(invalid());
        }
        let faces = if header.is_cube_map() { 6 } else { 1 };
        let encoding = Format::from_header(&header).map_err(bad)?;
        let mut id = match encoding {
            Format::BC1_UNORM => PIXEL_FMT_DXT1,
            Format::BC2_UNORM => PIXEL_FMT_DXT3,
            Format::BC3_UNORM => PIXEL_FMT_DXT5,
            Format::BC2_UNORM_PREMULTIPLIED_ALPHA => PIXEL_FMT_DXT2,
            Format::BC3_UNORM_PREMULTIPLIED_ALPHA => PIXEL_FMT_DXT4,
            _ => PIXEL_FMT_A8_R8_G8_B8,
        };
        let mut planes = Vec::with_capacity((faces * levels) as usize);
        let mut unpacked = Vec::new();
        for _ in 0..faces {
            for i in 0..levels {
                let sz = Size {
                    width: (dims.width >> i).max(1),
                    height: (dims.height >> i).max(1),
                };
                let range = if bc(id) {
                    let stride = if matches!(id, PIXEL_FMT_DXT1 | PIXEL_FMT_DXT1_A) {
                        8
                    } else {
                        16
                    };
                    let len =
                        sz.width.div_ceil(4) as usize * sz.height.div_ceil(4) as usize * stride;
                    let start = bytes.len() - rest.len();
                    let (blocks, tail) = rest.split_at_checked(len).ok_or_else(invalid)?;
                    if id == PIXEL_FMT_DXT1
                        && blocks.chunks_exact(8).any(|b| {
                            u16::from_le_bytes([b[0], b[1]]) <= u16::from_le_bytes([b[2], b[3]])
                                && b[4..].iter().any(|&b| (b & (b >> 1) & 0x55) != 0)
                        })
                    {
                        id = PIXEL_FMT_DXT1_A;
                    }
                    rest = tail;
                    start..start + len
                } else {
                    let start = unpacked.len();
                    let end = start + sz.pixels() as usize * 4;
                    if end > MAX_BYTES {
                        return Err(invalid());
                    }
                    unpacked.resize(end, 0);
                    let dest = ImageViewMut::new(&mut unpacked[start..], sz, ColorFormat::RGBA_U8)
                        .ok_or_else(invalid)?;
                    dds::decode(&mut rest, dest, encoding, &Default::default()).map_err(bad)?;
                    start..end
                };
                planes.push(Plane { size: sz, range });
            }
        }
        let pixels = if bc(id) { bytes } else { unpacked };
        Ok(Self {
            id,
            levels,
            faces,
            planes,
            pixels: Some(Arc::new(pixels)),
            ..Default::default()
        })
    }
    pub fn bgra(&self) -> io::Result<Vec<u8>> {
        let plane = self.plane(0, 0).ok_or_else(invalid)?;
        let src = self.data(0, 0).ok_or_else(invalid)?;
        let (w, h) = (plane.size.width as usize, plane.size.height as usize);
        readback::bgra(self.id, w, h, src).ok_or_else(invalid)
    }

    pub fn average(&self) -> io::Result<[f32; 4]> {
        let bytes = self.bgra()?;
        // Keep the original left-to-right sums. Grouping partial sums changes
        // the winning material for colors close to a threshold.
        let pixels = bytes.as_chunks::<4>().0;
        let mut sum = [0.0_f32; 4];
        for pixel in pixels {
            for (total, &component) in sum.iter_mut().zip(pixel) {
                *total += f32::from(component);
            }
        }
        Ok(sum.map(|n| n / pixels.len() as f32))
    }

    pub fn mipmaps(&mut self) -> io::Result<()> {
        let data = self.pixels.as_deref().ok_or_else(invalid)?;
        let first = self.plane(0, 0).ok_or_else(invalid)?.size;
        let levels = first.width.max(first.height).ilog2() + 1;
        if self.levels == levels {
            return Ok(());
        }
        let mut planes = Vec::new();
        let mut pixels = Vec::new();
        for face in 0..self.faces {
            let plane = self.plane(face, 0).ok_or_else(invalid)?;
            let mut sz = plane.size;
            let mut img = plane.rgba(self.id, data)?;
            for i in 0..levels {
                let start = pixels.len();
                if start + img.len() > MAX_BYTES {
                    return Err(invalid());
                }
                pixels.extend_from_slice(&img);
                planes.push(Plane {
                    size: sz,
                    range: start..pixels.len(),
                });
                if i + 1 < levels {
                    let small = Size {
                        width: (sz.width / 2).max(1),
                        height: (sz.height / 2).max(1),
                    };
                    let src = image::ImageBuffer::<image::Rgba<u8>, _>::from_raw(
                        sz.width,
                        sz.height,
                        &img[..],
                    )
                    .ok_or_else(invalid)?;
                    img = Cow::Owned(
                        image::imageops::resize(
                            &src,
                            small.width,
                            small.height,
                            image::imageops::FilterType::Triangle,
                        )
                        .into_raw(),
                    );
                    sz = small;
                }
            }
        }
        self.id = PIXEL_FMT_A8_R8_G8_B8;
        self.levels = levels;
        self.planes = planes;
        self.pixels = Some(Arc::new(pixels));
        Ok(())
    }
    pub fn convert(&mut self, id: u32, quality: u32) -> io::Result<()> {
        let data = self.pixels.as_deref().ok_or_else(invalid)?;
        if id == self.id {
            return Ok(());
        }
        if !bc(id) {
            return Err(invalid());
        }
        let mut options = EncodeOptions::default();
        options.quality = if quality == 0 {
            CompressionQuality::High
        } else {
            CompressionQuality::Fast
        };
        let mut output = Vec::with_capacity(data.len() / 4);
        let mut planes = Vec::with_capacity(self.planes.len());
        for plane in &self.planes {
            let image = plane.rgba(self.id, data)?;
            let view =
                ImageView::new(&image, plane.size, ColorFormat::RGBA_U8).ok_or_else(invalid)?;
            let start = output.len();
            dds::encode(&mut output, view, format(id), None, &options).map_err(bad)?;
            planes.push(Plane {
                size: plane.size,
                range: start..output.len(),
            });
        }
        self.id = id;
        self.planes = planes;
        self.pixels = Some(Arc::new(output));
        Ok(())
    }
    fn serialize(&self, mut dest: impl Write) -> io::Result<()> {
        let sz = self.plane(0, 0).ok_or_else(invalid)?.size;
        let fmt = format(self.id);
        let header = if self.faces == 6 {
            Header::new_cube_map(sz.width, sz.height, fmt)
        } else {
            Header::new_image(sz.width, sz.height, fmt)
        }
        .with_mipmap_count(self.levels);
        let header = header.to_dx9().map(Header::Dx9).unwrap_or(header);
        header.write(&mut dest)?;
        let data = self.pixels.as_deref().ok_or_else(invalid)?;
        for plane in &self.planes {
            dest.write_all(&data[plane.range.clone()])?;
        }
        dest.flush()
    }
    pub fn save(&self, path: &Path, compact: bool) -> io::Result<()> {
        let mut file = io::BufWriter::new(fs::File::create(path)?);
        if compact {
            let mut dds = Vec::new();
            self.serialize(&mut dds)?;
            let frame = zstd_native::compress(&dds, 5).map_err(bad)?;
            file.write_all(b"LTZ1")?;
            file.write_all(&(frame.len() as u32).to_le_bytes())?;
            file.write_all(&frame)?;
            file.flush()
        } else {
            self.serialize(file)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dds_chain_preserves_block_bytes_and_independent_cpu_ownership() {
        for (w, h) in [(1, 1), (8, 8), (19, 5)] {
            let sz = size(w, h).unwrap();
            let mut image =
                Texture::new_rgba(sz, [10, 124, 249, 255].repeat((w * h) as usize)).unwrap();
            assert_eq!(&image.bgra().unwrap()[..4], &[249, 124, 10, 255]);
            image.mipmaps().unwrap();
            assert_eq!(image.levels, w.max(h).ilog2() + 1);
            image.convert(PIXEL_FMT_DXT5, 1).unwrap();
            let mut dds = Vec::new();
            image.serialize(&mut dds).unwrap();
            assert!(Texture::dds(dds[..dds.len() - 1].to_vec()).is_err());
            let tex = Texture::dds(dds).unwrap();
            let mut copy = tex.clone();
            copy.pixels = None;
            assert!(copy.data(0, 0).is_none());
            for i in 0..tex.levels {
                assert_eq!(tex.data(0, i), image.data(0, i));
            }
            assert!(tex.data(1, 0).is_none());
            assert_eq!(tex.bgra().unwrap().len(), (w * h * 4) as usize);
            let path = std::env::temp_dir().join(format!("lt-{}.ddz", std::process::id()));
            tex.save(&path, true).unwrap();
            assert_eq!(Texture::load(&path).unwrap().data(0, 0), image.data(0, 0));
            fs::remove_file(path).unwrap();
        }
    }
    #[test]
    fn installed_dds_surfaces() {
        let Some(path) = std::env::var_os("LICH_TEST_DDS") else {
            return;
        };
        fn visit(path: &Path, count: &mut usize) {
            for entry in fs::read_dir(path).unwrap().flatten() {
                let path = entry.path();
                if entry.file_type().unwrap().is_dir() {
                    visit(&path, count)
                } else if path
                    .extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case("dds"))
                {
                    let t =
                        Texture::load(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
                    assert!(t.data(0, 0).is_some());
                    *count += 1;
                }
            }
        }
        let mut count = 0;
        visit(Path::new(&path), &mut count);
        assert!(count > 0);
        eprintln!("Checked {count} DDS textures");
    }
}
