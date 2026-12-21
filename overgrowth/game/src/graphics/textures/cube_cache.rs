// SPDX-License-Identifier: Apache-2.0
//! Overgrowth v2 reflection caches contain six BGRA32F faces at every
//! level down to 2x2. The format omits the terminal 1x1 mip.
//! Validate the complete byte count before allocating a texture. A single
//! face of scratch space suffices for either upload or readback.
#![forbid(unsafe_code)]

use std::{
    fs::File,
    io::{self, Read, Write},
    path::Path,
};

const HEADER: u64 = 12;
const VERSION: u32 = 2;

#[derive(Copy, Clone, Debug)]
pub(super) struct Layout {
    pub width: i32,
    floats: u32,
}

fn invalid() -> io::Error {
    io::ErrorKind::InvalidData.into()
}

impl Layout {
    pub fn new(width: i32) -> io::Result<Self> {
        let mut side = u32::try_from(width).map_err(|_| invalid())?;
        if side < 2 {
            return Err(invalid());
        }
        let mut floats = 0u64;
        while side > 1 {
            let face_size = u64::from(side).pow(2);
            // The graphics driver accepts a signed byte count.
            if face_size > i32::MAX as u64 / 16 {
                return Err(invalid());
            }
            floats += 6 * 4 * face_size;
            side /= 2;
        }
        Ok(Self {
            width,
            floats: u32::try_from(floats).map_err(|_| invalid())?,
        })
    }

    fn read(mut input: impl Read, len: u64) -> io::Result<Self> {
        let mut header = [0u32; 3];
        input.read_exact(bytemuck::cast_slice_mut(&mut header))?;
        let [version, count, width] = header.map(u32::from_le);
        if version != VERSION || HEADER + u64::from(count) * 4 != len {
            return Err(invalid());
        }
        let layout = Self::new(width as i32)?;
        if layout.floats != count {
            return Err(invalid());
        }
        Ok(layout)
    }

    fn faces(
        self,
        mut visit: impl FnMut(i32, i32, i32, &mut [f32]) -> io::Result<()>,
    ) -> io::Result<()> {
        let mut side = self.width;
        let mut level = 0;
        let mut pixels = vec![0.; side as usize * side as usize * 4];
        while side > 1 {
            pixels.truncate(side as usize * side as usize * 4);
            for face in 0..6 {
                visit(level, face, side, &mut pixels)?;
            }
            side /= 2;
            level += 1;
        }
        Ok(())
    }

    fn encode(
        self,
        mut output: impl Write,
        mut read: impl FnMut(i32, i32, i32, &mut [f32]),
    ) -> io::Result<()> {
        for x in [VERSION, self.floats, self.width as u32] {
            output.write_all(&x.to_le_bytes())?;
        }
        self.faces(|level, face, side, data| {
            read(level, face, side, data);
            output.write_all(bytemuck::cast_slice(data))
        })
    }

    pub fn save(self, path: &Path, read: impl FnMut(i32, i32, i32, &mut [f32])) -> io::Result<()> {
        let mut name = path.as_os_str().to_owned();
        name.push(".hdrcube");
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        self.encode(File::create(name)?, read)
    }
}

pub(super) struct Cache {
    input: File,
    pub layout: Layout,
}
impl Cache {
    pub fn open(path: &Path) -> io::Result<Self> {
        let mut input = File::open(path)?;
        let len = input.metadata()?.len();
        let layout = Layout::read(&mut input, len)?;
        Ok(Self { input, layout })
    }
    pub fn upload(mut self, mut submit: impl FnMut(i32, i32, i32, &mut [f32])) -> io::Result<()> {
        self.layout.faces(|level, face, side, data| {
            self.input.read_exact(bytemuck::cast_slice_mut(data))?;
            submit(level, face, side, data);
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reference_order_and_exact_size() {
        let mut bytes = vec![];
        Layout::new(8)
            .unwrap()
            .encode(&mut bytes, |m, f, w, values| {
                assert_eq!(w, 8 >> m);
                values.fill((6 * m + f) as f32);
            })
            .unwrap();
        let count = 6 * 4 * (64 + 16 + 4);
        assert_eq!(bytes.len(), HEADER as usize + count * 4);
        let mut input = &bytes[..];
        let layout = Layout::read(&mut input, bytes.len() as u64).unwrap();
        assert_eq!(layout.floats, count as u32);
        layout
            .faces(|m, f, _, data| {
                input.read_exact(bytemuck::cast_slice_mut(data))?;
                assert!(data.iter().all(|v| *v == (6 * m + f) as f32));
                Ok(())
            })
            .unwrap();
        assert!(input.is_empty());
    }
    #[test]
    fn wrong_version_size_and_overflow_are_cache_misses() {
        for (version, n, side, len) in [
            (0u32, 96u32, 2u32, 396u64),
            (2, 96, 2, 395),
            (2, 96, 4, 396),
            (2, 0, 0, 12),
            (2, 0, u32::MAX, 12),
            (2, 0, i32::MAX as u32, 12),
        ] {
            let header = [version, n, side].map(u32::to_le);
            assert!(Layout::read(bytemuck::cast_slice(&header), len).is_err());
        }
    }
}
