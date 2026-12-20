//! Overgrowth music pipeline, © Wolfire Games LLC, Apache-2.0.
//! The decoder supplies native-endian 16-bit samples. Mix in the engine's
//! 32-bit domain, then narrow exactly once at the OpenAL boundary.
use crate::audio::{Pcm, SAMPLES, Wide};

#[unsafe(no_mangle)]
extern "C" fn lich_audio_widen(out: &mut Wide, input: &Pcm) {
    out.rate = input.rate;
    out.channels = input.channels;
    for (i, &v) in input.data().iter().enumerate() {
        out.write(i, v as i32);
    }
    out.bytes = input.data().len() * 4;
}
#[unsafe(no_mangle)]
extern "C" fn lich_audio_narrow(out: &mut Pcm, input: &Wide) {
    out.rate = input.rate;
    out.channels = input.channels;
    for (i, &v) in input.data().iter().enumerate() {
        out.write(i, v as i16);
    }
    out.bytes = input.data().len() * 2;
}

#[unsafe(no_mangle)]
extern "C" fn lich_audio_add(out: &mut Wide, input: &Wide, enabled: bool) {
    if enabled {
        for (a, b) in out.data_mut().iter_mut().zip(input.data()) {
            *a = a.wrapping_add(*b);
        }
    }
}

struct Ramp {
    start: usize,
    end: usize,
    from: f32,
    target: f32,
}
impl Ramp {
    fn gain(&self, offset: usize) -> f32 {
        let d = if self.end == 0 {
            1.
        } else {
            ((self.start + offset) as f32 / self.end as f32).min(1.)
        };
        self.from * (1. - d) + self.target * d
    }
    fn advance(self, bytes: usize, from: &mut f32, step: &mut i32) {
        let pos = self.start.saturating_add(bytes);
        if pos > self.end {
            *from = self.target;
        }
        *step = pos.min(self.end) as i32;
    }
}

#[unsafe(no_mangle)]
extern "C" fn lich_channel_gain(
    b: &mut Pcm,
    step: &mut i32,
    from: &mut f32,
    target: f32,
    current: &mut f32,
    speed: f32,
) {
    if b.bytes == 0 || b.channels == 0 || b.channels > SAMPLES {
        return;
    }
    let ramp = Ramp {
        start: *step as usize,
        end: ((*from - target) * speed * b.rate as f32 * b.channels as f32 * 2.).abs() as usize,
        from: *from,
        target,
    };
    let channels = b.channels;
    for (i, frame) in b.data_mut().chunks_exact_mut(channels).enumerate() {
        *current = ramp.gain(i * channels * 2);
        for v in frame {
            *v = (*v as f32 * *current) as i32 as i16;
        }
    }
    ramp.advance(b.bytes, from, step);
}

#[unsafe(no_mangle)]
extern "C" fn lich_master_gain(
    b: &mut Wide,
    step: &mut i32,
    from: &mut f32,
    target: f32,
    speed: f32,
) {
    let ramp = Ramp {
        start: *step as usize,
        end: ((*from - target) * speed * b.rate as f32).abs() as usize,
        from: *from,
        target,
    };
    // The original master gain samples by frame but advances by bytes.
    // This differs from a track's own fade, which uses bytes in both places.
    let channels = b.channels;
    if (1..=SAMPLES).contains(&channels) {
        for (i, frame) in b.data_mut().chunks_exact_mut(channels).enumerate() {
            let g = ramp.gain(i * channels);
            for v in frame {
                *v = (*v as f32 * g) as i32;
            }
        }
    }
    ramp.advance(b.bytes, from, step);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn layer_and_narrow() {
        let mut block = Pcm::empty();
        for (i, v) in [-32768, 32767, 0, 1].into_iter().enumerate() {
            block.write(i, v);
        }
        block.bytes = 8;
        block.rate = 44100;
        block.channels = 2;
        let mut first = Wide::empty();
        let mut second = Wide::empty();
        lich_audio_widen(&mut first, &block);
        lich_audio_widen(&mut second, &block);
        lich_audio_add(&mut first, &second, false);
        assert_eq!(first.data(), [-32768, 32767, 0, 1]);
        lich_audio_add(&mut first, &second, true);
        assert_eq!(first.data(), [-65536, 65534, 0, 2]);
        lich_audio_narrow(&mut block, &first);
        assert_eq!(block.data(), [0, -2, 0, 2]);
        assert_eq!((block.channels, block.rate), (2, 44100));
    }
    #[test]
    fn stereo_master_ramp() {
        let mut block = Wide::empty();
        for i in 0..8 {
            block.write(i, 800);
        }
        block.bytes = 32;
        block.channels = 2;
        block.rate = 8;
        let mut start = 0.;
        let mut step = 0;
        lich_master_gain(&mut block, &mut step, &mut start, 1., 1.);
        assert_eq!(block.data(), [0, 0, 200, 200, 400, 400, 600, 600]);
        assert_eq!((start, step), (1., 8));
    }
}
