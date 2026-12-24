//! Opt-in wall clock diagnostics for a fixed step. Sampling lives on the
//! simulation thread, outside the state passed to game code and the timeline.
//! Phases are measured at barriers, so worker overlap is counted once.
use std::{sync::OnceLock, time::Instant};

#[derive(Default)]
pub(super) struct Sample(Option<Marks>);

struct Marks {
    frame: u64,
    kind: &'static str,
    previous: Instant,
    costs: [u64; 7],
}

impl Sample {
    pub fn enabled() -> bool {
        static ENABLED: OnceLock<bool> = OnceLock::new();
        *ENABLED.get_or_init(|| std::env::var_os("LICH_TRACE_TICK_TIME").is_some())
    }

    pub fn begin(&mut self, tick: super::ticks::Tick) {
        self.0 = Some(Marks {
            frame: if tick.fixed {
                crate::chronicle::script_tick(true).unwrap_or_default()
            } else {
                0
            },
            kind: if tick.replay {
                "retry"
            } else if tick.paired {
                "link"
            } else if tick.capture {
                "record"
            } else if tick.streaming {
                "playback"
            } else {
                "live"
            },
            previous: Instant::now(),
            costs: [0; 7],
        });
    }

    #[inline]
    pub fn mark(&mut self, slot: usize) {
        if let Some(marks) = &mut self.0 {
            let now = Instant::now();
            marks.costs[slot] = (now - marks.previous).as_nanos() as u64;
            marks.previous = now;
        }
    }

    pub fn finish(&mut self) {
        self.mark(6);
        if let Some(marks) = self.0.take() {
            let [inputs, scene, scripts, retire, observe, reduce, commit] =
                marks.costs.map(|ns| ns / 1000);
            let us = marks.costs.iter().sum::<u64>() / 1000;
            // The benchmark combines stdout and stderr. Submit the entire
            // sample together so worker diagnostics can't split the numbers.
            use std::io::Write;
            let line = format!(
                "Simulation {} {} {us} us inputs={inputs} scene={scene} scripts={scripts} retire={retire} observe={observe} reduce={reduce} commit={commit}\n",
                marks.kind, marks.frame
            );
            let _ = std::io::stderr().write_all(line.as_bytes());
        }
    }
}
