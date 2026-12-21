// SPDX-License-Identifier: Apache-2.0
//! Stereo mix and resampling for effects, music and ambient streams. Game
//! code owns clip replacement and retirement. The device thread advances
//! playheads in bounded blocks without decoding or allocating.
#![forbid(unsafe_code)]
use cpal::{
    FromSample, Sample, SizedSample,
    traits::{DeviceTrait, HostTrait, StreamTrait},
};
use std::{
    collections::{HashMap, VecDeque},
    sync::{
        Arc, LazyLock, Mutex, OnceLock,
        atomic::{AtomicU32, Ordering},
    },
};

type Point = [f32; 3];
fn dot(a: Point, b: Point) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn difference(a: Point, b: Point) -> Point {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn right(a: Point, b: Point) -> Point {
    let v = [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ];
    let mag = dot(v, v).sqrt();
    if mag > 1e-6 {
        v.map(|x| x / mag)
    } else {
        [1., 0., 0.]
    }
}

#[derive(Clone)]
struct Clip {
    rate: u32,
    channels: usize,
    data: Arc<[f32]>,
}
impl Clip {
    fn new(format: i32, bytes: &[u8], rate: i32) -> Option<Self> {
        let (channels, width) = match format {
            4352 => (1, 1),
            4353 => (1, 2),
            4354 => (2, 1),
            4355 => (2, 2),
            _ => return None,
        };
        if bytes.is_empty() || !bytes.len().is_multiple_of(width * channels) || rate <= 0 {
            return None;
        }
        let data = if width == 1 {
            bytes.iter().map(|&v| (v as f32 - 128.) / 128.).collect()
        } else {
            bytes
                .chunks_exact(2)
                .map(|b| i16::from_le_bytes([b[0], b[1]]) as f32 / 32768.)
                .collect()
        };
        Some(Self {
            rate: rate as u32,
            channels,
            data,
        })
    }
    fn frames(&self) -> usize {
        self.data.len() / self.channels
    }
    fn frame(&self, n: usize) -> [f32; 2] {
        let i = self.channels * n;
        [self.data[i], self.data[i + self.channels - 1]]
    }
}

#[derive(Clone, Copy)]
struct Listener {
    pos: Point,
    velocity: Point,
    right: Point,
    gain: f32,
    model: i32,
}
impl Default for Listener {
    fn default() -> Self {
        Self {
            pos: [0.; 3],
            velocity: [0.; 3],
            right: [1., 0., 0.],
            gain: 1.,
            model: 0xd002,
        }
    }
}

struct Voice {
    pos: Point,
    velocity: Point,
    relative: bool,
    reference: f32,
    rolloff: f32,
    max_distance: f32,
    gain: f32,
    minimum: f32,
    maximum: f32,
    pitch: f32,
    looping: bool,
    playing: bool,
    stream: bool,
    clips: VecDeque<Clip>,
    completed: usize,
    cursor: f64,
}
impl Default for Voice {
    fn default() -> Self {
        Self {
            pos: [0.; 3],
            velocity: [0.; 3],
            relative: false,
            reference: 1.,
            rolloff: 1.,
            max_distance: f32::MAX,
            gain: 1.,
            minimum: 0.,
            maximum: 1.,
            pitch: 1.,
            looping: false,
            playing: false,
            stream: false,
            clips: VecDeque::new(),
            completed: 0,
            cursor: 0.,
        }
    }
}
impl Voice {
    fn stop(&mut self) {
        self.playing = false;
        self.completed = self.clips.len();
        self.cursor = 0.;
    }
    fn start(&mut self) {
        if self.completed >= self.clips.len() {
            self.completed = 0;
            self.cursor = 0.;
        }
        self.playing = !self.clips.is_empty();
    }
    fn bind(&mut self, clip: Option<Clip>) {
        self.stop();
        self.stream = false;
        self.clips.clear();
        self.completed = 0;
        self.clips.extend(clip);
    }
    fn queue(&mut self, clip: Clip) {
        if !self.stream {
            self.bind(None);
            self.stream = true;
            self.looping = false;
        }
        self.clips.push_back(clip);
    }
    fn recycle(&mut self) -> usize {
        if !self.stream {
            return 0;
        }
        let n = std::mem::take(&mut self.completed);
        self.clips.drain(..n);
        n
    }
    fn spatial(&self, listener: &Listener, stereo: bool) -> ([f32; 2], f64) {
        let gain = |att: f32| (self.gain * att).max(self.minimum).min(self.maximum) * listener.gain;
        if stereo {
            return ([gain(1.); 2], self.pitch as f64);
        }
        let (delta, axis, velocity) = if self.relative {
            (self.pos, [1., 0., 0.], [0.; 3])
        } else {
            (
                difference(self.pos, listener.pos),
                listener.right,
                listener.velocity,
            )
        };
        let d = dot(delta, delta).sqrt();
        let dir = if d > 1e-5 {
            delta.map(|v| v / d)
        } else {
            [0.; 3]
        };
        let pan = dot(dir, axis).clamp(-1., 1.);
        let dist = if listener.model & 1 == 0 {
            d.max(self.reference).min(self.max_distance)
        } else {
            d
        };
        let att = match listener.model {
            0xd001 | 0xd002 => {
                self.reference / (self.reference + self.rolloff * (dist - self.reference)).max(1e-6)
            }
            0xd003 | 0xd004 => {
                1. - self.rolloff * (dist - self.reference)
                    / (self.max_distance - self.reference).max(1e-6)
            }
            0xd005 | 0xd006 => (dist / self.reference.max(1e-6))
                .max(1e-6)
                .powf(-self.rolloff),
            _ => 1.,
        };
        let volume = gain(att.max(0.));
        let doppler = (343.3 + dot(velocity, dir).clamp(-300., 300.))
            / (343.3 + dot(self.velocity, dir).clamp(-300., 300.));
        (
            [
                volume * ((1. - pan) * 0.5).sqrt(),
                volume * ((1. + pan) * 0.5).sqrt(),
            ],
            f64::from(self.pitch * doppler.clamp(0.5, 2.)),
        )
    }
    fn mix(&mut self, out: &mut [[f32; 2]], rate: u32, listener: &Listener, audible: bool) {
        if !self.playing {
            return;
        }
        let Some(first) = self.clips.get(self.completed) else {
            self.stop();
            return;
        };
        let (gains, speed) = self.spatial(listener, first.channels == 2);
        if !speed.is_finite() || speed <= 0. {
            return;
        }
        let mut start = 0;
        while start < out.len() {
            let Some(clip) = self.clips.get(self.completed) else {
                self.stop();
                break;
            };
            let n = clip.frames();
            let step = speed * f64::from(clip.rate) / f64::from(rate);
            let looping = self.looping && !self.stream;
            // Round up to the last output frame, allowing for roundoff when
            // an exact boundary falls just above an integer (e.g. 44.1 → 48 kHz).
            // Use this same boundary for rendering and retiring the buffer.
            let remaining = ((n as f64 - self.cursor) / step - 1e-8).ceil() as usize;
            let count = remaining.min(out.len() - start);
            let end = start + count;
            if audible && gains != [0., 0.] {
                let after = if looping {
                    Some(clip)
                } else {
                    self.clips.get(self.completed + 1)
                };
                for (i, frame) in out[start..end].iter_mut().enumerate() {
                    let position = self.cursor + step * i as f64;
                    let left = (position as usize).min(n - 1);
                    let a = clip.frame(left);
                    let b = if left + 1 < n {
                        clip.frame(left + 1)
                    } else {
                        after.map_or(a, |c| c.frame(0))
                    };
                    let t = (position - left as f64).clamp(0., 1.) as f32;
                    for ear in 0..2 {
                        frame[ear] += (a[ear] + (b[ear] - a[ear]) * t) * gains[ear];
                    }
                }
            }
            self.cursor += step * count as f64;
            start = end;
            if count == remaining {
                self.cursor = (self.cursor - n as f64).max(0.);
                if looping {
                    self.cursor %= n as f64;
                } else {
                    self.completed += 1;
                    if self.completed == self.clips.len() {
                        self.stop();
                        break;
                    }
                }
            }
        }
    }
}

#[derive(Default)]
struct Mixer {
    listener: Listener,
    voices: HashMap<u32, Voice>,
    clips: HashMap<u32, Option<Clip>>,
    serial: u32,
    error: i32,
}
impl Mixer {
    fn render(&mut self, out: &mut [[f32; 2]], rate: u32, audible: bool) {
        if audible {
            out.fill([0.; 2]);
        }
        for source in self.voices.values_mut() {
            if source.playing {
                source.mix(out, rate, &self.listener, audible);
            }
        }
    }
    fn id(&mut self) -> u32 {
        loop {
            self.serial = self.serial.wrapping_add(1);
            if self.serial != 0
                && self.serial != u32::MAX
                && !self.voices.contains_key(&self.serial)
                && !self.clips.contains_key(&self.serial)
            {
                return self.serial;
            }
        }
    }
}

const BATCH: usize = 256;
static STATE: LazyLock<Mutex<Mixer>> = LazyLock::new(Default::default);
fn state() -> std::sync::MutexGuard<'static, Mixer> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

fn write<T: Sample + FromSample<f32>>(out: &mut [T], rate: u32, channels: usize) {
    let _audio = crate::job::presentation(true);
    let mut block = [[0.; 2]; BATCH];
    for chunk in out.chunks_mut(BATCH * channels) {
        let frames = &mut block[..chunk.len() / channels];
        state().render(frames, rate, true);
        for (frame, [l, r]) in chunk.chunks_exact_mut(channels).zip(frames.iter().copied()) {
            let sample = |v: f32| T::from_sample(v.clamp(-1., 1.));
            if channels == 1 {
                frame[0] = sample((l + r) * 0.5)
            } else {
                frame[0] = sample(l);
                frame[1] = sample(r);
                frame[2..].fill(T::EQUILIBRIUM);
            }
        }
    }
}

// The sound worker owns the output stream. While it exists the callback is
// the only playback clock. ALSA prepares the stream again after an xrun and
// calls us for more samples, so switching clocks on that notification would
// also consume (and discard) an entire game timestep of music every update.
#[derive(Default)]
struct StreamHealth {
    underruns: AtomicU32,
    failed: OnceLock<cpal::StreamError>,
}

impl StreamHealth {
    fn report(&self, error: cpal::StreamError) {
        // No logging, device teardown or mixer lock on the callback thread.
        if error == cpal::StreamError::BufferUnderrun {
            self.underruns.fetch_add(1, Ordering::Relaxed);
        } else {
            let _ = self.failed.set(error);
        }
    }
}

struct Output {
    _stream: cpal::Stream,
    health: Arc<StreamHealth>,
    warned: bool,
    #[cfg(target_os = "linux")]
    resize: Option<AlsaResize>,
}

thread_local! {
    static OUTPUT: std::cell::RefCell<Option<Output>> = const { std::cell::RefCell::new(None) };
}

fn device_clock() -> bool {
    OUTPUT.with_borrow_mut(|slot| {
        let Some(output) = slot else { return false };
        if let Some(error) = output.health.failed.get() {
            eprintln!("Audio output failed ({error}). Continuing silently.");
            // Drop joins the device callback before silent advancement begins.
            *slot = None;
            return false;
        }
        let count = output.health.underruns.swap(0, Ordering::Relaxed);
        if count == 0 {
            return true;
        }
        if !output.warned {
            eprintln!("Audio buffer underrun. Recovering on the device clock.");
            output.warned = true;
        }
        #[cfg(target_os = "linux")]
        if let Some(resize) = output
            .resize
            .take_if(|resize| resize.needed(count, std::time::Instant::now()))
        {
            // Stop and join the old callback before the new one can consume
            // any samples. Keep the mixer and its queued music intact.
            *slot = None;
            *slot = resize.reopen();
        }
        slot.is_some()
    })
}

fn stream<T: SizedSample + FromSample<f32>>(
    dev: &cpal::Device,
    config: &cpal::StreamConfig,
    health: Arc<StreamHealth>,
) -> Result<cpal::Stream, String> {
    let channels = usize::from(config.channels);
    let rate = config.sample_rate;
    if channels == 0 || rate == 0 {
        return Err("empty output format".to_string());
    }
    dev.build_output_stream(
        config,
        move |data: &mut [T], _| write(data, rate, channels),
        move |e| health.report(e),
        None,
    )
    .map_err(|e| e.to_string())
}

fn play_stream(
    device: &cpal::Device,
    supported: &cpal::SupportedStreamConfig,
    period: cpal::BufferSize,
) -> Result<Output, String> {
    let config = &cpal::StreamConfig {
        buffer_size: period,
        ..supported.config()
    };
    let format = supported.sample_format();
    let health = Arc::new(StreamHealth::default());
    let stream = match format {
        cpal::SampleFormat::F32 => stream::<f32>(device, config, health.clone()),
        cpal::SampleFormat::I16 => stream::<i16>(device, config, health.clone()),
        cpal::SampleFormat::U16 => stream::<u16>(device, config, health.clone()),
        cpal::SampleFormat::I32 => stream::<i32>(device, config, health.clone()),
        cpal::SampleFormat::F64 => stream::<f64>(device, config, health.clone()),
        other => return Err(format!("unsupported output {other}")),
    }?;
    stream.play().map_err(|e| e.to_string())?;
    Ok(Output {
        _stream: stream,
        health,
        warned: false,
        #[cfg(target_os = "linux")]
        resize: AlsaResize::new(device, supported, period),
    })
}

// CPAL's ALSA backend uses two periods. Its default (often 512 frames)
// can run dry when PipeWire wakes every 1024 frames, especially if the
// graph has to resample. Keep the device format and give it a full period
// of slack. Grow only after repeated dropouts on a slower graph.
#[cfg(target_os = "linux")]
fn alsa_period(supported: &cpal::SupportedStreamConfig, requested: u32) -> cpal::BufferSize {
    match *supported.buffer_size() {
        cpal::SupportedBufferSize::Range { min, max }
            if max > 0 && min <= max && min <= u32::MAX / 2 =>
        {
            cpal::BufferSize::Fixed(requested.clamp(min, max))
        }
        cpal::SupportedBufferSize::Unknown => cpal::BufferSize::Fixed(requested),
        _ => cpal::BufferSize::Default,
    }
}

#[cfg(target_os = "linux")]
struct AlsaResize {
    device: cpal::Device,
    supported: cpal::SupportedStreamConfig,
    current: cpal::BufferSize,
    next: u32,
    since: std::time::Instant,
    underruns: u32,
}

#[cfg(target_os = "linux")]
impl AlsaResize {
    fn new(
        device: &cpal::Device,
        supported: &cpal::SupportedStreamConfig,
        current: cpal::BufferSize,
    ) -> Option<Self> {
        let cpal::BufferSize::Fixed(frames) = current else {
            return None;
        };
        let cpal::BufferSize::Fixed(next) =
            alsa_period(supported, frames.saturating_mul(2).min(4096))
        else {
            return None;
        };
        (next > frames).then(|| Self {
            device: device.clone(),
            supported: supported.clone(),
            current,
            next,
            since: std::time::Instant::now(),
            underruns: 0,
        })
    }

    fn needed(&mut self, count: u32, now: std::time::Instant) -> bool {
        if self.underruns == 0 || now.duration_since(self.since) > std::time::Duration::from_secs(3)
        {
            self.since = now;
            self.underruns = 0;
        }
        self.underruns = self.underruns.saturating_add(count);
        self.underruns >= 3
    }

    fn reopen(self) -> Option<Output> {
        eprintln!(
            "Repeated audio underruns. Increasing the ALSA period to {} frames.",
            self.next
        );
        let open = |size| play_stream(&self.device, &self.supported, size);
        open(cpal::BufferSize::Fixed(self.next))
            .or_else(|err| {
                eprintln!("Audio buffer change failed ({err}). Restoring previous configuration.");
                // Do not keep trying a size this device refused.
                open(self.current).map(|mut output| {
                    output.resize = None;
                    output
                })
            })
            .inspect_err(|err| eprintln!("Audio output failed ({err}). Continuing silently."))
            .ok()
    }
}

fn open_device(device: &cpal::Device) -> Result<Output, String> {
    let default = device.default_output_config().map_err(|e| e.to_string())?;
    #[cfg(target_os = "linux")]
    if let cpal::BufferSize::Fixed(frames) = alsa_period(&default, 1024) {
        match play_stream(device, &default, cpal::BufferSize::Fixed(frames)) {
            Ok(output) => return Ok(output),
            Err(e) => {
                eprintln!(
                    "Audio period of {frames} frames unavailable ({e}). Trying the device default."
                )
            }
        }
    }
    play_stream(device, &default, cpal::BufferSize::Default)
}

fn label(dev: &cpal::Device) -> String {
    dev.description()
        .map(|d| d.name().to_owned())
        .unwrap_or_else(|_| "Default output".into())
}

pub(super) fn start(preferred: &str) -> (Vec<String>, String) {
    shutdown();
    if std::env::var_os("LICH_NO_AUDIO").is_some()
        || std::env::var("ALSOFT_DRIVERS").as_deref() == Ok("null")
    {
        return (vec![], "Silent".into());
    }
    start_output(|| discover(preferred))
}

type Devices = (Vec<String>, Option<(String, Output)>);

// CPAL can panic while constructing its Windows device enumerator when
// the audio service is missing. Contain that inside Rust, before control
// returns to the engine callback. Only publish a completely opened stream.
fn start_output(probe: impl FnOnce() -> Devices + std::panic::UnwindSafe) -> (Vec<String>, String) {
    let (names, selected) = std::panic::catch_unwind(probe).unwrap_or_default();
    if let Some((name, output)) = selected {
        OUTPUT.set(Some(output));
        return (names, name);
    }
    eprintln!("No audio output. Streaming clocks will continue silently.");
    (names, "Silent".into())
}

fn discover(preferred: &str) -> Devices {
    let host = cpal::default_host();
    let devices: Vec<_> = host.output_devices().into_iter().flatten().collect();
    let names = devices.iter().map(label).collect::<Vec<_>>();
    let chosen = names
        .iter()
        .position(|s| s == preferred)
        .map(|i| &devices[i]);
    let default = host.default_output_device();
    for device in chosen.into_iter().chain(default.as_ref()) {
        let name = label(device);
        match open_device(device) {
            Ok(output) => return (names, Some((name, output))),
            Err(e) => eprintln!("Could not start {name} ({e})"),
        }
    }
    (names, None)
}
pub(super) fn shutdown() {
    OUTPUT.set(None);
    *state() = Mixer::default();
}
pub(super) fn advance_silent(dt: f32) {
    if device_clock() {
        return;
    }
    let mut count = (dt.clamp(0., 0.25) * 48000.).round() as usize;
    let mut block = [[0.; 2]; BATCH];
    let mut mixer = state();
    while count != 0 {
        let n = count.min(BATCH);
        mixer.render(&mut block[..n], 48000, false);
        count -= n;
    }
}
pub(super) fn create_buffer() -> u32 {
    let mut m = state();
    let id = m.id();
    m.clips.insert(id, None);
    id
}
pub(super) fn destroy_buffer(id: u32) {
    state().clips.remove(&id);
}
pub(super) fn has_buffer(id: u32) -> bool {
    state().clips.contains_key(&id)
}
pub(super) fn upload(id: u32, format: i32, bytes: &[u8], rate: i32) {
    let clip = Clip::new(format, bytes, rate);
    let mut m = state();
    if clip.is_none() {
        m.error = 0xa003;
    }
    if let Some(p) = m.clips.get_mut(&id) {
        *p = clip
    }
}
pub(super) fn error() -> i32 {
    std::mem::take(&mut state().error)
}
pub(super) fn create_voice() -> u32 {
    let mut m = state();
    let id = m.id();
    m.voices.insert(id, Voice::default());
    id
}
pub(super) fn destroy_voice(id: u32) {
    state().voices.remove(&id);
}
pub(super) fn has_voice(id: u32) -> bool {
    state().voices.contains_key(&id)
}
fn voice(id: u32, f: impl FnOnce(&mut Voice)) {
    if let Some(v) = state().voices.get_mut(&id) {
        f(v)
    }
}
pub(super) fn play(id: u32) {
    voice(id, Voice::start)
}
pub(super) fn stop(id: u32) {
    voice(id, Voice::stop)
}
pub(super) fn bind(id: u32, buffer: u32) {
    let mut m = state();
    let clip = m.clips.get(&buffer).cloned().flatten();
    if let Some(v) = m.voices.get_mut(&id) {
        v.bind(clip)
    }
}
pub(super) fn queue(id: u32, buffer: u32) -> bool {
    let mut m = state();
    let Some(Some(clip)) = m.clips.get(&buffer).cloned() else {
        return false;
    };
    if let Some(v) = m.voices.get_mut(&id) {
        v.queue(clip);
        return true;
    }
    false
}
pub(super) fn recycle(id: u32) -> usize {
    state().voices.get_mut(&id).map_or(0, Voice::recycle)
}
pub(super) fn query(id: u32, prop: i32) -> i32 {
    let m = state();
    let Some(v) = m.voices.get(&id) else { return 0 };
    match prop {
        4112 => {
            if v.playing {
                4114
            } else {
                4116
            }
        }
        4117 => v.clips.len() as i32,
        4118 => v.completed as i32,
        _ => 0,
    }
}
pub(super) fn param(id: u32, property: i32, value: f32) {
    if !value.is_finite() {
        return;
    }
    voice(id, |v| match property {
        514 => v.relative = value != 0.,
        4099 => v.pitch = value.clamp(0., 32.),
        4103 => v.looping = value != 0.,
        4106 => v.gain = value.max(0.),
        4109 => v.minimum = value.clamp(0., 1.),
        4110 => v.maximum = value.clamp(0., 1.),
        4128 => v.reference = value.max(1e-6),
        4129 => v.rolloff = value.max(0.),
        4131 => v.max_distance = value.max(0.),
        _ => {}
    })
}
pub(super) fn vector(id: u32, prop: i32, point: Point) {
    if point.iter().all(|v| v.is_finite()) {
        voice(id, |v| match prop {
            4100 => v.pos = point,
            4102 => v.velocity = point,
            _ => {}
        })
    }
}
pub(super) fn reset_listener() {
    state().listener = Listener::default()
}
pub(super) fn set_position(p: Point) {
    state().listener.pos = p
}
pub(super) fn set_velocity(p: Point) {
    state().listener.velocity = p
}
pub(super) fn orientation(f: Point, u: Point) {
    state().listener.right = right(f, u)
}
pub(super) fn gain(v: f32) {
    state().listener.gain = v.max(0.)
}
pub(super) fn model(m: i32) {
    state().listener.model = m
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_failed_enumerator_falls_back_to_the_silent_clock() {
        let (choices, current) = start_output(|| panic!("endpoint enumerator unavailable"));
        assert!(choices.is_empty());
        assert_eq!(current, "Silent");
        assert!(!device_clock());
        let (choices, _) = start_output(|| (vec!["Headphones".into()], None));
        assert_eq!(choices, ["Headphones"]);
        assert!(!device_clock());
    }

    fn mono(frames: usize) -> Clip {
        Clip::new(4353, &[0u8, 64].repeat(frames), 48000).unwrap()
    }
    #[test]
    fn listener_follows_camera_without_drifting_center() {
        let mut v = Voice::default();
        v.bind(Some(mono(8)));
        v.start();
        let mut listener = Listener::default();
        listener.pos = [100., 0., 0.];
        let mut frames = [[0.; 2]; 1];
        for (p, pan) in [(100., 0.), (101., 1.), (99., -1.)] {
            v.pos = [p, 0., 0.];
            frames.fill([0.; 2]);
            v.mix(&mut frames, 48000, &listener, true);
            assert_eq!((frames[0][1] - frames[0][0]) * 2., pan);
        }
        listener.right = right([0., 0., 1.], [0., 1., 0.]);
        assert_eq!(v.spatial(&listener, false).0, [0., 1.]);
        v.pos = [98., 0., 0.];
        assert_eq!(v.spatial(&listener, false).0, [0., 0.5]);
        v.relative = true;
        v.pos = [0.; 3];
        let [l, r] = v.spatial(&listener, false).0;
        assert_eq!(l, r);
    }
    #[test]
    fn continuous_stream_recycles_only_consumed_clips() {
        let mut v = Voice::default();
        v.queue(mono(3));
        v.queue(mono(7));
        v.start();
        let mut frames = [[0.; 2]; 5];
        v.mix(&mut frames, 48000, &Listener::default(), true);
        assert!(v.playing);
        assert_eq!(v.recycle(), 1);
        v.mix(&mut frames, 48000, &Listener::default(), true);
        assert!(!v.playing);
        assert_eq!(v.recycle(), 1);
        assert!(v.clips.is_empty());
    }
    #[test]
    fn stereo_retains_channel_order_and_pitch() {
        let mut v = Voice::default();
        v.pos = [-500., 0., 0.];
        v.bind(Clip::new(4355, &[0, 64, 0, 0, 0, 0, 0, 64], 24000));
        v.start();
        let mut frames = [[0.; 2]; 4];
        v.mix(&mut frames, 48000, &Listener::default(), true);
        assert_eq!(frames[..3], [[0.5, 0.], [0.25, 0.25], [0., 0.5]]);
        assert!(!v.playing);
        v.looping = true;
        v.pitch = 2.;
        v.start();
        frames.fill([0.; 2]);
        v.mix(&mut frames, 48000, &Listener::default(), true);
        assert_eq!(frames[0], frames[2]);
        assert!(v.playing);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn alsa_period_respects_the_supported_device_range() {
        use cpal::{BufferSize, SampleFormat, SupportedBufferSize, SupportedStreamConfig};
        let range = |min, max| {
            SupportedStreamConfig::new(
                2,
                44_100,
                SupportedBufferSize::Range { min, max },
                SampleFormat::F32,
            )
        };
        assert_eq!(alsa_period(&range(1, 8192), 1024), BufferSize::Fixed(1024));
        assert_eq!(alsa_period(&range(64, 512), 1024), BufferSize::Fixed(512));
        assert_eq!(
            alsa_period(&range(2048, 4096), 1024),
            BufferSize::Fixed(2048)
        );
        assert_eq!(alsa_period(&range(0, 0), 1024), BufferSize::Default);
    }

    #[test]
    fn streamed_music_keeps_its_duration_across_rates_and_buffer_boundaries() {
        // One second of stereo at the menu track's sample rate, split at
        // boundaries that do not line up with the output callback.
        let pcm = [0, 32, 0, 64].repeat(44_100);
        for batch in [127, BATCH, 1024, 48_001] {
            let mut v = Voice::default();
            for bytes in pcm.chunks(4096 * 4) {
                v.queue(Clip::new(4355, bytes, 44_100).unwrap());
            }
            v.start();
            let mut output = vec![[0.; 2]; 48_000 + BATCH];
            for out in output.chunks_mut(batch) {
                v.mix(out, 48_000, &Listener::default(), true);
                v.recycle();
            }
            assert!(output[..48_000].iter().all(|p| *p == [0.25, 0.5]));
            assert!(output[48_000..].iter().all(|p| *p == [0.; 2]));
            assert!(v.clips.is_empty());
        }
    }

    #[test]
    fn recoverable_underruns_never_signal_device_loss() {
        let health = StreamHealth::default();
        for _ in 0..300 {
            health.report(cpal::StreamError::BufferUnderrun);
        }
        assert_eq!(health.underruns.load(Ordering::Relaxed), 300);
        assert!(health.failed.get().is_none());
        health.report(cpal::StreamError::DeviceNotAvailable);
        assert_eq!(
            health.failed.get(),
            Some(&cpal::StreamError::DeviceNotAvailable)
        );
    }

    /// Use with a private test device (e.g. ALSA's null PCM). Exercise the
    /// actual stream callback, never the simulation's silent fallback.
    #[test]
    #[ignore = "requires an isolated audio sink via LICH_TEST_AUDIO"]
    fn device_callback_consumes_a_voice() {
        assert!(std::env::var_os("LICH_TEST_AUDIO").is_some());
        let (_, device) = start("");
        assert!(device_clock(), "no output on {device}");
        OUTPUT.with_borrow(|slot| {
            slot.as_ref()
                .unwrap()
                .health
                .report(cpal::StreamError::BufferUnderrun);
        });
        assert!(device_clock(), "an xrun switched to the silent clock");
        let id = create_voice();
        let buffer = create_buffer();
        upload(buffer, 4353, &[0, 64, 0, 192].repeat(2400), 48000);
        bind(id, buffer);
        assert_eq!(query(id, 4117), 1);
        play(id);
        let expire = std::time::Instant::now() + std::time::Duration::from_secs(3);
        while query(id, 4118) == 0 && std::time::Instant::now() < expire {
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        assert_eq!(query(id, 4118), 1, "{device} failed to finish the clip");
        assert_eq!(query(id, 4112), 4116);
        #[cfg(target_os = "linux")]
        if let Some(old) = OUTPUT.with_borrow(|slot| {
            let output = slot.as_ref()?;
            output.resize.as_ref()?;
            Some(output.health.clone())
        }) {
            // Trigger a real restart on drivers offering larger periods.
            for _ in 0..3 {
                old.report(cpal::StreamError::BufferUnderrun);
            }
            assert!(device_clock());
            assert!(has_voice(id) && has_buffer(buffer));
            old.report(cpal::StreamError::DeviceNotAvailable);
            assert!(device_clock(), "retired stream affected its replacement");
        }
        OUTPUT.with_borrow(|slot| {
            slot.as_ref()
                .unwrap()
                .health
                .report(cpal::StreamError::StreamInvalidated);
        });
        assert!(!device_clock());
        OUTPUT.with_borrow(|slot| assert!(slot.is_none()));
        shutdown();
        assert!(!has_voice(id));
        assert!(!has_buffer(buffer));
    }
}
