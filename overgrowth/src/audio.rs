//! PCM buffers and filters for Overgrowth's music streamer.
//! Original implementation © Wolfire Games LLC, Apache-2.0.
use crate::physics::scalar;
use std::{mem::MaybeUninit, slice};

pub(super) const SAMPLES: usize = 8192;
// The C++ buffers contain uninitialized storage after the last sample.
// Keep it untyped until the corresponding data_size has been written.
#[repr(C)]
pub(super) struct Block<T> {
    pub rate: usize,
    pub channels: usize,
    bytes: usize,
    error: i32,
    buf: [MaybeUninit<T>; SAMPLES],
}
pub(super) type Pcm = Block<i16>;
pub(super) type Wide = Block<i32>;

impl<T: Copy> Block<T> {
    pub fn empty() -> Self {
        Self {
            rate: 0,
            channels: 0,
            bytes: 0,
            error: 0,
            buf: [const { MaybeUninit::uninit() }; SAMPLES],
        }
    }
    pub fn len(&self) -> usize {
        self.bytes / size_of::<T>()
    }
    fn frames(&self) -> usize {
        self.len().checked_div(self.channels).unwrap_or(0)
    }
    pub fn bytes(&self) -> usize {
        self.bytes
    }

    // Rust writers publish the length only after initializing the prefix.
    // Native probe callers have the same obligation. No slice includes the
    // uninitialized tail, even on a short final packet or a decode error.
    pub fn data(&self) -> &[T] {
        unsafe { slice::from_raw_parts(self.buf.as_ptr().cast(), self.len().min(SAMPLES)) }
    }
    pub fn data_mut(&mut self) -> &mut [T] {
        unsafe { slice::from_raw_parts_mut(self.buf.as_mut_ptr().cast(), self.len().min(SAMPLES)) }
    }

    #[inline]
    pub fn replace(&mut self, samples: impl IntoIterator<Item = T>) {
        let mut written = 0;
        for (slot, value) in self.buf.iter_mut().zip(samples) {
            slot.write(value);
            written += 1;
        }
        self.bytes = written * size_of::<T>();
    }

    #[inline]
    pub fn append(&mut self, samples: &[T]) {
        let start = self.len();
        self.buf[start..start + samples.len()].write_copy_of_slice(samples);
        self.bytes += size_of_val(samples);
    }

    fn clear(&mut self) {
        self.channels = 0;
        self.bytes = 0;
    }
}

#[cfg_attr(not(lich_client), unsafe(export_name = "_ZN13BufferSegmentC1Ev"))]
pub(crate) extern "C" fn pcm(dst: &mut MaybeUninit<Pcm>) {
    dst.write(Block::empty());
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_ZN13BufferSegmentC2Ev"))]
extern "C" fn pcm_base(dst: &mut MaybeUninit<Pcm>) {
    pcm(dst);
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_ZNK13BufferSegment10SampleSizeEv"))]
extern "C" fn pcm_width(_b: &Pcm) -> usize {
    2
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_ZNK13BufferSegment15FullSampleCountEv"))]
pub(crate) extern "C" fn pcm_count(b: &Pcm) -> usize {
    b.frames()
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_ZNK13BufferSegment15FlatSampleCountEv"))]
extern "C" fn pcm_flat(b: &Pcm) -> usize {
    b.len()
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_ZN20HighResBufferSegmentC1Ev"))]
pub(crate) extern "C" fn wide(dst: &mut MaybeUninit<Wide>) {
    dst.write(Block::empty());
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_ZN20HighResBufferSegmentC2Ev"))]
extern "C" fn wide_base(dst: &mut MaybeUninit<Wide>) {
    wide(dst);
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_ZNK20HighResBufferSegment10SampleSizeEv"))]
pub(crate) extern "C" fn wide_width(_b: &Wide) -> usize {
    4
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_ZNK20HighResBufferSegment15FullSampleCountEv"))]
extern "C" fn wide_count(b: &Wide) -> usize {
    b.frames()
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_ZNK20HighResBufferSegment15FlatSampleCountEv"))]
pub(crate) extern "C" fn wide_flat(b: &Wide) -> usize {
    b.len()
}

#[repr(C)]
pub(crate) struct Mixer {
    mode: i32,
    seconds: f32,
    position: usize,
}

#[cfg_attr(not(lich_client), unsafe(export_name = "_ZN15TransitionMixerC1ENS_14TransitionTypeEf"))]
pub(crate) extern "C" fn mixer(dst: &mut MaybeUninit<Mixer>, mode: i32, seconds: f32) {
    dst.write(Mixer {
        mode,
        seconds,
        position: 0,
    });
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_ZN15TransitionMixerC2ENS_14TransitionTypeEf"))]
extern "C" fn mixer_base(dst: &mut MaybeUninit<Mixer>, mode: i32, seconds: f32) {
    mixer(dst, mode, seconds);
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_ZN15TransitionMixer5ResetEv"))]
pub(crate) extern "C" fn rewind(state: &mut Mixer) {
    state.position = 0;
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_ZN15TransitionMixer4StepEP20HighResBufferSegmentPKS0_S3_"))]
pub(crate) extern "C" fn mix(state: &mut Mixer, out: &mut Wide, first: &Wide, second: &Wide) -> bool {
    let left = first.data();
    let right = second.data();
    let end = (state.seconds * first.rate as f32 * first.channels as f32) as usize;
    let n = left.len().max(right.len());
    out.rate = first.rate;
    out.channels = first.channels;
    out.replace((0..n).map(|i| {
        let f = if end == 0 {
            1.
        } else {
            ((state.position + i) as f32 / end as f32).min(1.)
        };
        let (a, b) = match state.mode {
            0 => (1. - f, f),
            1 => {
                let phase = f * std::f32::consts::PI * 0.5;
                (scalar::cos(phase), scalar::sin(phase))
            }
            _ => (0., 1.),
        };
        let x = left.get(i).copied().unwrap_or(0) as f32;
        let y = right.get(i).copied().unwrap_or(0) as f32;
        (x * a + y * b) as i32
    }));
    state.position = state.position.saturating_add(n).min(end);
    state.position == end
}

#[repr(C)]
pub(crate) struct Limiter {
    gain: f32,
    target: f32,
    hold: i32,
    // Occupies the original alignment gap before the two sample blocks.
    read_first: bool,
    next: Wide,
    delayed: Wide,
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_ZN18LimiterAudioFilterC1Ev"))]
pub(crate) unsafe extern "C" fn limiter(dst: *mut Limiter) {
    // The old constructor left the hold counter uninitialized until the
    // first peak. A fresh filter always starts with no pending hold.
    unsafe {
        dst.write_bytes(0, 1);
        reset(&mut *dst);
    }
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_ZN18LimiterAudioFilterC2Ev"))]
unsafe extern "C" fn limiter_base(dst: *mut Limiter) {
    unsafe {
        limiter(dst);
    }
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_ZN18LimiterAudioFilter5ResetEv"))]
extern "C" fn reset(filter: &mut Limiter) {
    filter.gain = 0.5;
    filter.target = 1.;
    filter.read_first = false;
    filter.next.clear();
    filter.delayed.clear();
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_ZN18LimiterAudioFilter4StepEP20HighResBufferSegment"))]
pub(crate) extern "C" fn limit(filter: &mut Limiter, block: &mut Wide) -> bool {
    let peak = block
        .data()
        .iter()
        .map(|n| n.unsigned_abs())
        .max()
        .unwrap_or_default();
    if peak > 30_000 {
        filter.target = 30_000. / peak as f32;
        filter.hold = 3;
    } else {
        filter.target = 1.;
    }
    // The peaking decision uses the incoming block, but the audible
    // samples are from the previous block.
    // Alternate the two existing blocks. Only the live samples are copied,
    // once. The next call will read from the block being written here.
    let (previous, incoming) = if filter.read_first {
        (&filter.next, &mut filter.delayed)
    } else {
        (&filter.delayed, &mut filter.next)
    };
    filter.read_first = !filter.read_first;
    incoming.rate = block.rate;
    incoming.channels = block.channels;
    incoming.bytes = 0;
    incoming.append(block.data());
    block.rate = previous.rate;
    block.channels = previous.channels;
    let channels = previous.channels.max(1);
    block.replace(previous.data().iter().enumerate().map(|(i, &sample)| {
        if i % channels == 0 {
            if filter.target < filter.gain {
                filter.gain = (filter.gain - 0.01).max(filter.target);
            } else if filter.target > filter.gain && filter.hold <= 0 {
                filter.gain = (filter.gain + 0.005).min(filter.target);
            }
        }
        // The original filter casts the gain *before* multiplying.
        sample.wrapping_mul(filter.gain as i32)
    }));
    if filter.hold > 0 {
        filter.hold -= 1;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn layout() {
        assert_eq!(std::mem::offset_of!(Wide, buf), 28);
        assert_eq!(size_of::<Pcm>(), 16416);
        assert_eq!(size_of::<Wide>(), 32800);
        assert_eq!(size_of::<Limiter>(), 65616);
        assert_eq!(std::mem::offset_of!(Limiter, next), 16);
        assert_eq!(std::mem::offset_of!(Limiter, delayed), 32816);
        assert_eq!(size_of::<Mixer>(), 16);
    }
    fn samples(data: &[i32]) -> Wide {
        let mut b = Wide::empty();
        b.channels = 2;
        b.rate = 2;
        b.append(data);
        b
    }
    #[test]
    fn crossfade_advances_per_channel_and_zero_fills() {
        let mut state = Mixer {
            mode: 0,
            seconds: 1.,
            position: 0,
        };
        let mut b = Wide::empty();
        assert!(!mix(
            &mut state,
            &mut b,
            &samples(&[40, 40]),
            &samples(&[80, 80])
        ));
        assert_eq!(b.data(), [40, 50]);
        assert!(mix(
            &mut state,
            &mut b,
            &samples(&[40]),
            &samples(&[80, 80, 80])
        ));
        assert_eq!(b.data(), [60, 60, 80]);
        rewind(&mut state);
        assert_eq!(state.position, 0);
    }
    #[test]
    fn limiter_looks_ahead_one_block() {
        let mut storage = MaybeUninit::uninit();
        let filter = unsafe {
            limiter(storage.as_mut_ptr());
            storage.assume_init_mut()
        };
        let mut b = samples(&[100; 256]);
        limit(filter, &mut b);
        assert_eq!(b.bytes, 0);
        b = samples(&[100; 256]);
        limit(filter, &mut b);
        assert_eq!(b.data()[255], 100);
        b = samples(&[80000; 2]);
        limit(filter, &mut b);
        assert_eq!(filter.hold, 2);
        limit(filter, &mut b);
        assert_eq!(b.data(), [0, 0]);
    }
}

#[cfg(test)]
#[path = "audio/verify.rs"]
mod verify;
