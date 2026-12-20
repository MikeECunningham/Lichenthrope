// Copyright 2022 Wolfire Games LLC. SPDX-License-Identifier: Apache-2.0
//! Source/Online/time_interpolator.cpp. The older wall-clock API is still
//! embedded in environment objects. Character streams use snapshot.rs.

/// Native Timestamps has a pointer followed by two signed 32-bit counts.
/// Rust owns the contiguous allocation between construction and destruction.
#[derive(Default)]
#[repr(C)]
pub struct Timestamps {
    data: *mut f32,
    capacity: i32,
    len: i32,
}

impl Timestamps {
    fn values(&self) -> &[f32] {
        if self.len == 0 {
            &[]
        } else {
            // SAFETY: set_size creates a zeroed f32 array of capacity entries.
            unsafe { std::slice::from_raw_parts(self.data, self.len as usize) }
        }
    }

    fn set_size(&mut self, size: i32) {
        if size <= self.capacity {
            return;
        }
        let mut larger = vec![0.0; size as usize].into_boxed_slice();
        larger[..self.len as usize].copy_from_slice(self.values());
        *self = Self {
            data: Box::into_raw(larger).cast(),
            capacity: size,
            len: self.len,
        };
    }

    fn push(&mut self, value: f32) {
        if self.len == self.capacity {
            self.set_size(
                self.capacity
                    .checked_add(16)
                    .expect("timestamp count exceeded"),
            );
        }
        // SAFETY: there is at least one spare slot after the size check.
        unsafe { *self.data.add(self.len as usize) = value };
        self.len += 1;
    }

    fn pop(&mut self) {
        if self.len > 0 {
            self.len -= 1;
            // The original backwards loop overwrote its own source on
            // windows larger than two. Copy the overlapping range as a unit.
            unsafe { std::ptr::copy(self.data.add(1), self.data, self.len as usize) }
        }
    }
}

impl Drop for Timestamps {
    fn drop(&mut self) {
        if !self.data.is_null() {
            // SAFETY: this is the exclusive allocation from Box::into_raw.
            let data = std::ptr::slice_from_raw_parts_mut(self.data, self.capacity as usize);
            unsafe { drop(Box::from_raw(data)) };
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn lich_timestamps_release(t: &mut Timestamps) {
    *t = Timestamps::default();
}

#[unsafe(no_mangle)]
pub extern "C" fn lich_timestamps_reserve(t: &mut Timestamps, size: i32) {
    t.set_size(size);
}

#[unsafe(no_mangle)]
pub extern "C" fn lich_timestamps_push(t: &mut Timestamps, value: f32) {
    t.push(value);
}

#[unsafe(no_mangle)]
pub extern "C" fn lich_timestamps_pop(t: &mut Timestamps) {
    t.pop();
}

#[derive(Default)]
#[repr(C)]
pub struct Interpolator {
    timestamps: Timestamps,
    virtual_host: f32,
    current: f32,
    offset: f32,
    interpolation_time: f32,
    step: f32,
    full: f32,
    acceleration: f32,
    velocity: f32,
}

#[repr(i32)]
#[derive(PartialEq, Debug)]
pub enum Playback {
    Interpolate,
    Rebased,
    Advance,
    Wait,
    Duplicate,
}

#[unsafe(no_mangle)]
pub extern "C" fn lich_time_interpolate(
    timer: &mut Interpolator,
    now: f32,
    timestep: f32,
    target: i32,
    coefficient: f32,
) -> Playback {
    let times = timer.timestamps.values();
    if times.len() < 2 {
        return Playback::Interpolate;
    }
    timer.current = now;
    timer.virtual_host = now + timer.offset;
    let (first, next) = (times[0], times[1]);
    if first == next {
        timer.timestamps.pop();
        return Playback::Duplicate;
    }

    let target = target.max(1) as usize;
    let behind = timer.virtual_host < first;
    if timer.virtual_host > times[times.len() - 1] || behind {
        if times.len() < 2 * target {
            return Playback::Wait;
        }
        timer.offset = times[times.len() - 1 - target] - now;
        // At large wall times, addition after subtraction can round back
        // below the oldest record. Move halfway to the next record.
        if behind && timer.offset + now < first {
            timer.offset += (next - (timer.offset + now)) / 2.0;
        }
        return Playback::Rebased;
    }
    if timer.virtual_host > next {
        return Playback::Advance;
    }
    timer.step = (timer.virtual_host - first) / (next - first);
    let remaining = times.len() as f32 - timer.step;
    let error = (remaining - target as f32) / target as f32;
    timer.velocity = coefficient * libm::powf(error, 3.0);
    timer.offset += timer.velocity * timestep;
    Playback::Interpolate
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timestamp_window_grows_and_drains_in_order() {
        let mut times = Timestamps::default();
        for i in 0..80 {
            times.push(i as f32);
        }
        for i in 0..80 {
            assert_eq!(times.values()[0], i as f32);
            times.pop();
        }
        times.pop();
        assert!(times.values().is_empty());
        lich_timestamps_release(&mut times);
        assert_eq!(times.capacity, 0);
    }

    #[test]
    fn duplicate_and_short_windows_hold_until_rebase() {
        let mut timer = Interpolator::default();
        let sample = |t: &mut Interpolator| lich_time_interpolate(t, 10.0, 0.125, 2, 1.0);
        assert_eq!(sample(&mut timer), Playback::Interpolate);
        for time in [1., 1., 2., 3.] {
            timer.timestamps.push(time);
        }
        assert_eq!(sample(&mut timer), Playback::Duplicate);
        assert_eq!(timer.timestamps.values(), [1., 2., 3.]);
        assert_eq!(sample(&mut timer), Playback::Wait);
        timer.timestamps.push(4.);
        assert_eq!(sample(&mut timer), Playback::Rebased);
        assert_eq!(timer.offset, -8.0);
        assert_eq!(sample(&mut timer), Playback::Interpolate);
        assert_eq!(timer.step, 1.0);
        assert_eq!(timer.velocity, 0.125);
        assert_eq!(sample(&mut timer), Playback::Advance);
        timer.offset = -12.0;
        assert_eq!(sample(&mut timer), Playback::Rebased);
        assert_eq!(timer.offset, -8.0);
    }
}
