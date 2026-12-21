// SPDX-License-Identifier: Apache-2.0
//! Only clip metadata affects particle lifetime. Decode on demand for a
//! displayed frame, never to drive time or a simulation decision.
#![forbid(unsafe_code)]

use std::{
    fs::File,
    io::{Cursor, Read},
    path::Path,
    sync::Arc,
};
use theora_nrp::OgvReader;

type Reader = OgvReader<Cursor<Arc<[u8]>>>;
const MAX_BYTES: u64 = 64 * 1024 * 1024;
const MAX_PIXELS: u64 = 4096 * 4096;

pub(crate) struct Clip {
    data: Option<Arc<[u8]>>,
    frames: u64,
    fps: f64,
}

impl Clip {
    pub fn sequence(count: u32, rate: u32) -> Option<Self> {
        (count > 0 && rate > 0).then_some(Self {
            frames: count.into(),
            fps: rate.into(),
            data: None,
        })
    }

    pub fn open(path: &Path) -> Result<Self, String> {
        let mut bytes = Vec::new();
        File::open(path)
            .and_then(|f| f.take(MAX_BYTES + 1).read_to_end(&mut bytes))
            .map_err(|e| e.to_string())?;
        if bytes.len() as u64 > MAX_BYTES {
            return Err("particle movie exceeds size limit".into());
        }
        let data: Arc<[u8]> = bytes.into();
        let mut stream = reader(data.clone())?;
        let info = stream.info();
        let (num, den) = (info.fps_numerator, info.fps_denominator);
        let frames = stream
            .total_frames()
            .map_err(|e| e.to_string())?
            .unwrap_or(0);
        if num == 0 || den == 0 || frames == 0 {
            return Err("missing video frame count or frame rate".into());
        }
        Ok(Self {
            data: Some(data),
            frames,
            fps: f64::from(num) / f64::from(den),
        })
    }

    pub fn index(&self, elapsed: f64) -> Option<u64> {
        let index = (elapsed * self.fps) as u64;
        (index < self.frames).then_some(index)
    }

    pub fn is_movie(&self) -> bool {
        self.data.is_some()
    }
}

fn reader(bytes: Arc<[u8]>) -> Result<Reader, String> {
    OgvReader::open_with_max_pixels(Cursor::new(bytes), MAX_PIXELS).map_err(|e| e.to_string())
}

/// One compressed stream and one reusable upload buffer per visible movie.
/// Multiple viewports share the most recent decoded frame.
pub(crate) struct Decoder {
    stream: Reader,
    index: Option<u64>,
    pub extent: [u32; 2],
    pixels: Vec<u8>,
}

impl Decoder {
    pub fn open(clip: &Clip) -> Result<Self, String> {
        let stream = reader(clip.data.clone().ok_or("not a video clip")?)?;
        let (width, height) = stream.picture_dimensions();
        let count = u64::from(width) * u64::from(height);
        if !(1..=MAX_PIXELS).contains(&count) {
            return Err("invalid video dimensions".into());
        }
        Ok(Self {
            stream,
            extent: [width, height],
            index: None,
            pixels: vec![0; count as usize * 4],
        })
    }

    /// None means the GPU already holds this picture.
    pub fn frame(&mut self, index: u64) -> Result<Option<&[u8]>, String> {
        if self.index == Some(index) {
            return Ok(None);
        }
        let mut next = self.index.map_or(0, |n| n + 1);
        if index < next || index - next > 12 {
            next = self
                .stream
                .seek_to_frame(index)
                .map_err(|e| e.to_string())?;
            if next > index {
                return Err("video seek went past the requested frame".into());
            }
        }
        for _ in next..=index {
            self.stream
                .next_video_frame()
                .map_err(|e| e.to_string())?
                .ok_or("early end of video")?;
        }
        self.stream
            .picture_rgba(&mut self.pixels, self.extent[0] as usize * 4)
            .map_err(|e| e.to_string())?;
        self.index = Some(index);
        Ok(Some(&self.pixels))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn simulation_time_selects_frames_even_without_a_decoder() {
        assert!(Clip::sequence(0, 30).is_none());
        assert!(Clip::sequence(4, 0).is_none());
        let seq = Clip::sequence(4, 30).unwrap();
        for tick in 0..20 {
            let expected = (tick < 16).then_some(tick / 4);
            assert_eq!(seq.index(tick as f64 / 120.), expected);
        }
        assert!(!seq.is_movie());
        assert!(reader(Arc::from(b"not an Ogg stream".as_slice())).is_err());
    }

    #[test]
    #[ignore = "requires the installed particle movies via LICH_TEST_GAME"]
    fn installed_clips_expire_and_seek_to_the_same_picture() {
        let root = std::env::var_os("LICH_TEST_GAME").unwrap();
        let dir = Path::new(&root).join("Data/Textures/anims");
        let mut count = 0;
        for file in dir.read_dir().unwrap().flatten() {
            let path = file.path();
            if !path.extension().is_some_and(|ext| ext == "ogv") {
                continue;
            }
            let clip = Clip::open(&path).unwrap();
            let mut player = Decoder::open(&clip).unwrap();
            let target = clip.frames / 2;
            let mut middle = Vec::new();
            for i in 0..clip.frames {
                let p = player.frame(i).unwrap().unwrap();
                if i == target {
                    middle = p.to_vec();
                }
                assert!(player.frame(i).unwrap().is_none());
            }
            assert!(clip.index((clip.frames as f64 + 0.5) / clip.fps).is_none());
            let reverse = player.frame(target).unwrap().unwrap();
            assert!(reverse == middle, "reverse seek in {path:?}");
            let mut forward = Decoder::open(&clip).unwrap();
            assert!(
                forward.frame(target).unwrap().unwrap() == middle,
                "forward seek in {path:?}"
            );
            count += 1;
        }
        assert!(count > 0);
    }
}
