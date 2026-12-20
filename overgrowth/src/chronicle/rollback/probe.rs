//! Reproducible verification of speculative play without a live peer.
//! Run a bounded window using held controls, undo it before consuming a
//! single input from the recording, then verify the authoritative sequence.
//! No extra traces, checkpoints or rewards are committed by the detour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Probe {
    from: u64,
    pub width: u8,
    interval: Option<u64>,
}
impl Probe {
    pub fn parse(spec: Option<&str>) -> Result<Self, String> {
        let invalid = "Use --rollback-check START:DEPTH[:INTERVAL], with 1..=24 speculative ticks.";
        let mut values = spec.ok_or(invalid)?.split(':');
        let from = values.next().and_then(|v| v.parse().ok()).ok_or(invalid)?;
        let width = values
            .next()
            .and_then(|v| v.parse().ok())
            .filter(|n| (1..=24).contains(n))
            .ok_or(invalid)?;
        let interval = values
            .next()
            .map(|s| s.parse().ok().filter(|n| *n != 0).ok_or(invalid))
            .transpose()?;
        if values.next().is_some() {
            return Err(invalid.into());
        }
        Ok(Self {
            from,
            width,
            interval,
        })
    }
    // Use absolute timeline ticks. Speculation before the requested view
    // could otherwise depend on which cached checkpoint was available.
    pub(crate) fn starts_after_seek(self, target: Option<u64>) -> bool {
        self.from >= target.unwrap_or_default()
    }
    fn due(self, tick: u64, end: u64) -> u8 {
        if tick < self.from
            || (tick != self.from
                && !self
                    .interval
                    .is_some_and(|n| (tick - self.from).is_multiple_of(n)))
        {
            return 0;
        }
        u64::from(self.width).min(end.saturating_sub(tick).saturating_sub(1)) as u8
    }
}

pub(crate) fn depth() -> u8 {
    super::super::with(|s| s.probe.map_or(0, |probe| probe.due(s.frame, s.until)))
}
pub(crate) fn failed() {
    super::super::with(|s| {
        s.error
            .get_or_insert_with(|| format!("No rollback anchor at {}", s.frame));
    })
}
pub(super) fn finish(s: &mut super::Session) {
    if s.probe.is_some() {
        if let Some(run) = s.rollback.run.take() {
            eprintln!(
                "Verified rollback restored {} after {} speculative ticks",
                run.first,
                run.rows.len()
            );
            s.rollback.recycle(run.origin);
        }
        super::persistence::predict(false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn probes_never_simulate_the_terminal_tick() {
        for bad in ["1:0", "1:25", "2:3:", "7:3:0", "2:2:3:4", "-1:4"] {
            assert!(Probe::parse(Some(bad)).is_err())
        }
        let p = Probe::parse(Some("88:16:20")).unwrap();
        assert!(p.starts_after_seek(None));
        assert!(p.starts_after_seek(Some(88)));
        assert!(!p.starts_after_seek(Some(89)));
        assert_eq!(
            [67, 88, 89, 108, 128, 148].map(|at| p.due(at, 133)),
            [0, 16, 0, 16, 4, 0]
        );
        let p = Probe::parse(Some("10:6")).unwrap();
        assert_eq!([9, 10, 11].map(|at| p.due(at, 55)), [0, 6, 0]);
    }
}
