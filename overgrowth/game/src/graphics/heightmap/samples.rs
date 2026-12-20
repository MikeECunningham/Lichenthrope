//! HeightmapImage from Graphics/heightmap.cpp (Wolfire Games, Apache-2.0).
//! The v1 file layout is a version byte, a u16 checksum, two i32 dimensions
//! and a densely packed array of little-endian single precision samples.
use std::{
    fs::{self, File},
    io::{self, BufWriter, Read, Write},
    path::Path,
};
const VERSION: u8 = 1;
const HEADER: usize = 11;
#[derive(Debug, PartialEq)]
pub(super) struct Header {
    pub(super) checksum: u16,
    pub(super) width: i32,
    pub(super) depth: i32,
}
impl Header {
    fn encode(&self) -> [u8; HEADER] {
        let mut buffer = [0; HEADER];
        buffer[0] = VERSION;
        buffer[1..3].copy_from_slice(&self.checksum.to_le_bytes());
        buffer[3..7].copy_from_slice(&self.width.to_le_bytes());
        buffer[7..11].copy_from_slice(&self.depth.to_le_bytes());
        buffer
    }
    pub(super) fn count(&self) -> Option<usize> {
        // Existing callers use signed 32-bit offsets for all three axes.
        if self.width <= 0 || self.depth <= 0 {
            return None;
        }
        let n = self.width.checked_mul(self.depth)?;
        n.checked_mul(3)?;
        Some(n as usize)
    }
    fn decode(bytes: &[u8; HEADER], expected: u16, size: u64) -> Option<Self> {
        let checksum = u16::from_le_bytes(bytes[1..3].try_into().ok()?);
        if bytes[0] != VERSION || (expected != 0 && checksum != expected) {
            return None;
        }
        let header = Self {
            checksum,
            width: i32::from_le_bytes(bytes[3..7].try_into().ok()?),
            depth: i32::from_le_bytes(bytes[7..11].try_into().ok()?),
        };
        if size != HEADER as u64 + 4 * header.count()? as u64 {
            return None;
        }
        Some(header)
    }
}
pub(super) fn read_cache(path: &Path, expected: u16) -> Option<(Header, Vec<f32>)> {
    let mut f = File::open(path).ok()?;
    let mut bytes = [0; HEADER];
    f.read_exact(&mut bytes).ok()?;
    let header = Header::decode(&bytes, expected, f.metadata().ok()?.len())?;
    let count = header.count()?;
    let mut samples = Vec::new();
    samples.try_reserve_exact(count).ok()?;
    let mut buffer = [0; 16 * 1024];
    while samples.len() < count {
        let len = buffer.len().min((count - samples.len()) * 4);
        f.read_exact(&mut buffer[..len]).ok()?;
        samples.extend(
            buffer[..len]
                .as_chunks::<4>()
                .0
                .iter()
                .map(|v| f32::from_le_bytes(*v)),
        );
    }
    Some((header, samples))
}
pub(super) fn save_cache(path: &Path, h: &Header, samples: &[f32]) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let mut writer = BufWriter::new(File::create(path)?);
    writer.write_all(&h.encode())?;
    for height in samples {
        writer.write_all(&height.to_le_bytes())?;
    }
    writer.flush()
}
pub(super) fn resample(
    pixels: &[u16],
    w: usize,
    h: usize,
    dst: &mut [f32],
    width: usize,
    depth: usize,
) {
    let sx = w as f32 / width as f32;
    let sz = h as f32 / depth as f32;
    // The original assumed a square PNG. Use the actual row stride so
    // rectangular mod textures cannot read past the end of the image.
    for (z, row) in dst.chunks_exact_mut(width).rev().enumerate() {
        let start = ((z as f32 * sz) as usize).min(h - 1) * w;
        for (x, sample) in row.iter_mut().enumerate() {
            *sample = pixels[start + ((x as f32 * sx) as usize).min(w - 1)] as f32 / 32.;
        }
    }
}
pub(super) struct Grid<'a> {
    pub(super) data: &'a [f32],
    pub(super) width: i32,
    pub(super) depth: i32,
}
impl Grid<'_> {
    pub(super) fn at(&self, x: i32, z: i32) -> f32 {
        let x = x.clamp(0, self.width - 1);
        let z = z.clamp(0, self.depth - 1);
        self.data[x as usize + z as usize * self.width as usize]
    }
    pub(super) fn sample(&self, x: f32, z: f32) -> f32 {
        fn axis(v: f32, n: i32) -> (i32, f32) {
            let v = if v >= n as f32 {
                (n - 1) as f32
            } else {
                v.max(0.)
            };
            let i = v as i32;
            (i, 1. - (v - i as f32))
        }
        let (i, u) = axis(x, self.width);
        let (j, v) = axis(z, self.depth);
        let [a, b, c, d] = [u * v, (1. - u) * v, u * (1. - v), (1. - u) * (1. - v)];
        let total = a + b + c + d;
        self.at(i, j) * (a / total)
            + self.at(i + 1, j) * (b / total)
            + self.at(i, j + 1) * (c / total)
            + self.at(i + 1, j + 1) * (d / total)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn flip_and_interpolate_rectangular_map() {
        let mut data = [0.; 6];
        resample(&[0, 32, 64, 96, 128, 160], 3, 2, &mut data, 3, 2);
        assert_eq!(data, [3., 4., 5., 0., 1., 2.]);
        let g = Grid {
            data: &data,
            width: 3,
            depth: 2,
        };
        assert_eq!(g.at(-20, 90), 0.);
        assert_eq!(g.sample(1.5, 0.5), 3.);
        assert_eq!(g.sample(2.75, -1.), 5.);
    }
    #[test]
    fn truncated_or_stale_cache_reverts_to_source() {
        let h = Header {
            width: 4,
            depth: 3,
            checksum: 10,
        };
        let data = h.encode();
        assert_eq!(Header::decode(&data, 0, 59), Some(h));
        assert!(Header::decode(&data, 11, 59).is_none());
        assert!(Header::decode(&data, 10, 58).is_none());
        assert!(
            Header {
                checksum: 0,
                width: i32::MAX,
                depth: i32::MAX
            }
            .count()
            .is_none()
        );
    }
    #[test]
    fn cached_heights_keep_all_bits() {
        let file = std::env::temp_dir().join(format!("lich-height-{}.test", std::process::id()));
        let heights = [0.0, -0.0, 100.25, 2.0f32.powi(-25)];
        let h = Header {
            width: 2,
            depth: 2,
            checksum: 123,
        };
        save_cache(&file, &h, &heights).unwrap();
        let (actual, values) = read_cache(&file, 123).unwrap();
        fs::remove_file(file).unwrap();
        assert_eq!(actual, h);
        assert!(
            values
                .iter()
                .zip(heights)
                .all(|(a, b)| a.to_bits() == b.to_bits())
        );
    }
}
