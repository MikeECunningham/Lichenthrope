//! Optional costs at the main-thread checkpoint barrier. Clock readings
//! must never enter a saved state, prediction decision or checksum.
use std::{sync::OnceLock, time::Instant};

pub(super) struct Sample(Option<Timer>);

struct Timer {
    start: Instant,
    previous: Instant,
    parts: String,
}

impl Sample {
    pub(super) fn start() -> Self {
        static ENABLED: OnceLock<bool> = OnceLock::new();
        let enabled =
            *ENABLED.get_or_init(|| std::env::var_os("LICH_TRACE_CHECKPOINT_TIME").is_some());
        Self(enabled.then(|| {
            let start = Instant::now();
            Timer {
                start,
                previous: start,
                parts: String::new(),
            }
        }))
    }

    pub(super) fn mark(&mut self, name: &str) {
        use std::fmt::Write;
        if let Some(t) = &mut self.0 {
            let now = Instant::now();
            let micros = (now - t.previous).as_micros();
            let _ = write!(t.parts, " {name}={micros}");
            t.previous = now;
        }
    }

    pub(super) fn finish(mut self, archive: &super::Archive) {
        self.mark("rules");
        if let Some(t) = self.0 {
            let operation = if archive.reading {
                "restore"
            } else {
                "capture"
            };
            let size = archive.size_in_bytes();
            let (mounted, ranges) = archive.inherited.as_ref().map_or((0, 0), |r| r.counts());
            let time = (t.previous - t.start).as_micros();
            eprintln!(
                "Checkpoint {operation} {size} bytes {time} us{} mounted={mounted} ranges={ranges}",
                t.parts
            );
        }
    }
}
