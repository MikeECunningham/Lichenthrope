//! Monotonic timestamps for render diagnostics, IO throttling and real network
//! timeouts. Never sample them for gameplay or simulated timers. The same
//! signed nanosecond epoch is used by the remaining platform libraries.
#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
#[repr(transparent)]
pub(crate) struct Time(i64);

const SECOND: i64 = 1_000_000_000;
const MS: i64 = 1_000_000;

#[cfg(unix)]
fn read(clock: libc::clockid_t) -> Time {
    let mut stamp = std::mem::MaybeUninit::<libc::timespec>::uninit();
    // SAFETY: both clock ids have process lifetime. clock_gettime fills
    // both members on success and the result never leaves this call.
    let status = unsafe { libc::clock_gettime(clock, stamp.as_mut_ptr()) };
    assert_eq!(status, 0, "platform clock unavailable");
    let stamp = unsafe { stamp.assume_init() };
    Time(
        stamp
            .tv_sec
            .wrapping_mul(SECOND)
            .wrapping_add(stamp.tv_nsec),
    )
}

#[cfg(unix)]
pub(crate) fn now() -> Time {
    read(libc::CLOCK_MONOTONIC)
}

#[cfg(unix)]
pub(crate) fn epoch_ms() -> i64 {
    read(libc::CLOCK_REALTIME).whole_ms()
}

#[cfg(windows)]
pub(crate) fn now() -> Time {
    static EPOCH: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    let start = EPOCH.get_or_init(std::time::Instant::now);
    Time(start.elapsed().as_nanos() as i64)
}

#[cfg(windows)]
pub(crate) fn epoch_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |dt| dt.as_millis() as i64)
}

impl Time {
    pub fn seconds(self) -> f64 {
        self.0 as f64 / SECOND as f64
    }
    pub fn after_second(self) -> Time {
        Self(self.0.wrapping_add(SECOND))
    }
    pub fn ms(self) -> f64 {
        self.0 as f64 / MS as f64
    }
    pub fn ms_f32(self) -> f32 {
        self.0 as f32 / MS as f32
    }
    pub fn whole_ms(self) -> i64 {
        self.0 / MS
    }
    pub fn elapsed(self) -> Time {
        now() - self
    }
}

impl std::ops::Sub for Time {
    type Output = Self;
    fn sub(self, then: Self) -> Self {
        Self(self.0.wrapping_sub(then.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn subtract_before_converting_large_timestamps() {
        let a = Time(141_209_876_543_210_000);
        let b = Time(a.0 + 1_999_999);
        assert_eq!((b - a).ms(), 1.999999);
        assert_eq!((a - b).whole_ms(), -1);
        assert_eq!((b.after_second() - b).ms_f32(), 1000.);
        assert_eq!((b.after_second() - b).seconds(), 1.);
        assert_eq!((a - b).ms_f32(), -1.999999);
        let now = now();
        assert!(now.elapsed().0 >= 0);
    }
}
