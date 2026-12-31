//! Bounded late-input prediction. Save one world before the first guess,
//! not one full world per speculative tick. Corrections re-use the saved
//! commands and do not touch physical devices, the sender or the tape.
//! Never speculate past a heartbeat or the end of the recording.
pub(crate) mod probe;
use super::{Change, Keys, Session, checkpoint::Archive, link, reduce::Check};
use lichenthrope_game::{CheckpointScene, Transition};
use lichenthrope_game::timeline::persistence;

#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Gate {
    Advance,
    Pause,
    Stop,
    Wait,
    Pin,
    Restore,
    Replay,
}
pub(super) struct Outcome {
    pub changes: Vec<Change>,
    pub hash: Check,
    pub trace: Vec<u8>,
    pub rewards: crate::profiles::PendingAwards,
}
struct Row {
    input: Keys,
    result: Outcome,
}
struct Run {
    first: u64,
    before: Keys,
    origin: Archive,
    rows: Vec<Row>,
    // Set as soon as a correction changes a row. Cleared only after
    // successfully restoring the anchor, never by a second empty poll.
    dirty: bool,
}
impl Run {
    fn end(&self) -> u64 {
        self.first + self.rows.len() as u64
    }
    fn replace(&mut self, at: u64, input: &Keys) -> Result<(), String> {
        let row = at
            .checked_sub(self.first)
            .and_then(|i| self.rows.get_mut(i as usize))
            .ok_or("Late command outside prediction window")?;
        if &row.input != input {
            row.input.clone_from(input);
            self.dirty = true;
        }
        Ok(())
    }

    // While a full window or a barrier already prevents the simulation
    // from advancing, collect consecutive late changes into one restore.
    // Never add latency to a tick that could have been played. A quit or
    // scene change may shorten the run, so it must also bypass this wait.
    fn correction(&self, blocked: bool) -> Option<Gate> {
        self.dirty
            .then_some(if blocked { Gate::Wait } else { Gate::Restore })
    }
}
#[derive(Default)]
pub(super) struct Window {
    max: usize,
    retry_at: u64,
    retry_interval: u64,
    spare: Archive,
    run: Option<Run>,
    predictions: u64,
    corrections: u64,
    repeated: u64,
    longest: usize,
}
impl Window {
    pub fn corrections(&self) -> u64 {
        self.corrections
    }
    pub fn restart(&self) -> Self {
        Self::new(Some(self.max as u8))
    }

    pub fn new(max: Option<u8>) -> Self {
        Self {
            max: max.unwrap_or(6).into(),
            ..Default::default()
        }
    }
    pub fn active(&self) -> bool {
        self.run.is_some()
    }
    pub fn confirmed(&self, next: u64) -> u64 {
        self.run.as_ref().map_or(next, |r| r.first)
    }
    pub fn report(&self) {
        eprintln!(
            "Prediction: {} speculative ticks, {} corrections, {} re-simulated ticks, longest window {}",
            self.predictions, self.corrections, self.repeated, self.longest
        );
    }
    pub fn replay(&self, at: u64) -> Option<&Keys> {
        let run = self.run.as_ref()?;
        let idx = at.checked_sub(run.first)?;
        run.rows.get(idx as usize).map(|r| &r.input)
    }
    pub fn keep(&mut self, at: u64, input: &Keys, result: Outcome) -> Result<(), String> {
        let run = self.run.as_mut().ok_or("Missing prediction anchor")?;
        if at == run.end() {
            if run.rows.len() >= self.max {
                return Err("Exceeded prediction budget".into());
            }
            run.rows.push(Row {
                input: input.clone(),
                result,
            });
            self.predictions += 1;
            self.longest = self.longest.max(run.rows.len());
        } else if (run.first..run.end()).contains(&at) {
            run.rows[(at - run.first) as usize].result = result;
            self.repeated += 1;
        } else {
            return Err("Prediction history lost its place".into());
        }
        Ok(())
    }
    // Temporary scene edges and mod-owned handles can make an otherwise
    // replayable world impossible to checkpoint. Run confirmed commands
    // until the next opportunity. Never change the selected window size.
    fn defer(&mut self, tick: u64) {
        self.retry_interval = (self.retry_interval * 2).clamp(link::PERIOD, 8 * link::PERIOD);
        self.retry_at = tick.saturating_add(self.retry_interval);
    }
    fn recovered(&mut self) {
        self.retry_at = 0;
        self.retry_interval = 0;
    }
    fn recycle(&mut self, mut archive: Archive) {
        archive.reset();
        self.spare = archive;
    }
    fn can_predict(&self, tick: u64, checked: bool) -> bool {
        self.max > 0
            && tick >= self.retry_at
            && !checked
            && self.run.as_ref().is_none_or(|r| r.rows.len() < self.max)
    }
}

impl Session {
    fn poll(&mut self, leaving: bool) -> Result<Gate, String> {
        let Some(link) = &mut self.link else {
            return Ok(Gate::Advance);
        };
        if !leaving && self.rollback.replay(self.frame).is_some() {
            return Ok(Gate::Replay);
        }
        let ready = link.prepare(self.frame, leaving, |at, keys| {
            let run = self
                .rollback
                .run
                .as_mut()
                .ok_or("Missed a command without a prediction")?;
            run.replace(at, keys)
        })?;
        let until = link.return_at;
        let pause = !leaving && link.stop_due(self.frame);
        let checked = link.needs_confirmation(self.frame)?;
        let link_is_catching = link.catching_up();
        self.check_peer()?;
        if let Some(end) = until
            && end < self.frame
        {
            // We may already have predicted through a delayed menu request.
            // Restore the world and replay only the confirmed prefix.
            let run = self
                .rollback
                .run
                .as_mut()
                .ok_or("Late end outside prediction window")?;
            let keep = end.checked_sub(run.first).ok_or("Invalid end tick")?;
            run.rows.truncate(keep as usize);
            run.dirty = true;
        }
        let blocked = !ready
            && (pause
                || self.frame + 1 == self.until
                || leaving
                || link_is_catching
                || persistence::needs_frame()
                || !self.rollback.can_predict(self.frame, checked));
        if let Some(run) = &self.rollback.run
            && let Some(action) = run.correction(blocked && !leaving && until.is_none())
        {
            return Ok(action);
        }
        if ready {
            // All preceding inputs are now confirmed. Never write provisional
            // commands or simulation witnesses even when the guess was right.
            if let Some(run) = self.rollback.run.take() {
                self.rollback.recycle(run.origin);
                persistence::predict(false);
                // A correction can win the level before the end of the
                // original prediction. Those later rows are never committed.
                let count = self.frame.saturating_sub(run.first) as usize;
                for row in run.rows.into_iter().take(count) {
                    self.commit_tick(row.result)?;
                }
            }
            return Ok(if until.is_some() {
                Gate::Stop
            } else if pause {
                eprintln!("Command session paused at tick {}", self.frame);
                Gate::Pause
            } else {
                Gate::Advance
            });
        }
        if blocked {
            return Ok(Gate::Wait);
        }
        Ok(if self.rollback.active() {
            Gate::Advance
        } else {
            Gate::Pin
        })
    }
}
pub(crate) fn hold() -> Gate {
    super::with(|s| {
        let Some(link) = &mut s.link else {
            return Gate::Advance;
        };
        match link.hold(s.frame) {
            Ok(true) => Gate::Pause,
            Ok(false) => Gate::Advance,
            Err(e) => {
                s.error = Some(e);
                Gate::Stop
            }
        }
    })
}
pub(crate) fn gate() -> Gate {
    super::with(|s| match s.poll(false) {
        Ok(gate) => gate,
        Err(e) => {
            s.error = Some(e);
            Gate::Stop
        }
    })
}

// The engine may only consume a script's queued state change after all
// input affecting the decision has arrived. A correction cancels the
// queued actions before running the corrected step again.
pub(crate) fn transition(scene: &mut CheckpointScene) -> Transition {
    let gate = super::with(|s| {
        if !s.rollback.active() || s.error.is_some() {
            return Gate::Advance;
        }
        match s.poll(true) {
            Ok(g) => g,
            Err(e) => {
                s.error = Some(e);
                Gate::Stop
            }
        }
    });
    match gate {
        Gate::Wait => Transition::Wait,
        Gate::Restore if anchor(scene, true) => Transition::Cancel,
        // Never perform a queued map transition if its input was retracted
        // and the correction could not be restored, or a peer has left.
        Gate::Restore | Gate::Stop => Transition::Stop,
        _ => Transition::Advance,
    }
}

pub(crate) fn anchor(scene: &mut CheckpointScene, restore: bool) -> bool {
    super::with(|s| {
        let window = &mut s.rollback;
        if restore {
            let Some(run) = window.run.as_mut() else {
                s.error = Some("No prediction anchor".into());
                return false;
            };
            match run.origin.restore(scene, &mut s.checkpoints.capture) {
                Ok(()) => {
                    run.dirty = false;
                    window.corrections += 1;
                    s.frame = run.first;
                    lichenthrope_game::timeline::advance(s.frame);
                    s.current.clone_from(&run.before);
                }
                Err(e) => s.error = Some(format!("Cannot roll back to tick {}: {e}", run.first)),
            }
            probe::finish(s);
            return s.error.is_none();
        }
        let mut origin = std::mem::take(&mut window.spare);
        if let Err(e) = origin.visit(scene, &mut s.checkpoints.capture) {
            window.recycle(origin);
            if window.retry_interval == 0 {
                eprintln!(
                    "Using confirmed commands until a prediction checkpoint is possible: {e}"
                );
            }
            window.defer(s.frame);
            return false;
        }
        if window.retry_interval != 0 {
            window.recovered();
            eprintln!("Resumed command prediction at tick {}", s.frame);
        }
        persistence::predict(true);
        window.run = Some(Run {
            first: s.frame,
            before: s.current.clone(),
            origin,
            rows: Vec::with_capacity(window.max),
            dirty: false,
        });
        true
    })
}

#[cfg(test)]
mod tests {
    use super::super::{Action, State};
    use super::*;
    fn sample(n: i32) -> Keys {
        Keys::from([(
            Action(1, b"attack".to_vec()),
            State {
                count: n,
                deep: n,
                bits: 1f32.to_bits(),
            },
        )])
    }
    fn result(b: u8) -> Outcome {
        Outcome {
            changes: vec![],
            hash: Check::Ready(Some([b; 16])),
            trace: vec![],
            rewards: Default::default(),
        }
    }
    #[test]
    fn correction_replaces_only_provisional_results_and_preserves_the_hold() {
        let mut w = Window::new(Some(2));
        w.run = Some(Run {
            first: 8,
            before: sample(7),
            origin: Archive::default(),
            rows: vec![],
            dirty: false,
        });
        w.keep(8, &sample(8), result(1)).unwrap();
        w.keep(9, &sample(9), result(2)).unwrap();
        assert!(!w.can_predict(10, false));
        let r = w.run.as_mut().unwrap();
        assert!(r.replace(7, &sample(7)).is_err());
        r.replace(8, &sample(8)).unwrap();
        assert_eq!(r.correction(false), None);
        r.replace(9, &Keys::new()).unwrap();
        assert_eq!(r.correction(false), Some(Gate::Restore));
        assert_eq!(w.replay(8), Some(&sample(8)));
        assert_eq!(w.replay(9), Some(&Keys::new()));
        assert_eq!(w.replay(10), None);
        w.keep(8, &sample(8), result(1)).unwrap();
        w.keep(9, &Keys::new(), result(3)).unwrap();
        assert_eq!(w.repeated, 2);
        assert_eq!(w.predictions, 2);
        assert_eq!(
            w.run.unwrap().rows[1].result.hash.immediate().unwrap(),
            Some([3; 16])
        );
    }
    #[test]
    fn full_window_collects_late_rows_but_never_commits_the_old_result() {
        let mut run = Run {
            first: 53,
            before: Keys::new(),
            origin: Archive::default(),
            rows: (0..3)
                .map(|n| Row {
                    input: Keys::new(),
                    result: result(n),
                })
                .collect(),
            dirty: false,
        };
        assert_eq!(run.correction(true), None);
        for i in 0..3 {
            let input = sample(i + 1);
            run.replace(53 + i as u64, &input).unwrap();
            assert_eq!(run.correction(true), Some(Gate::Wait));
            // The last poll before a heartbeat or truncation may have no
            // new changes. Previous corrections still require a restore.
            run.replace(53 + i as u64, &input).unwrap();
            assert_eq!(run.correction(true), Some(Gate::Wait));
        }
        assert_eq!(run.correction(false), Some(Gate::Restore));
        for (n, row) in run.rows.iter().enumerate() {
            assert_eq!(row.input, sample(n as i32 + 1));
            assert_eq!(row.result.hash.immediate().unwrap(), Some([n as u8; 16]));
        }
    }

    #[test]
    fn takeover_uses_the_same_rows_as_the_wire_for_heartbeats() {
        let w = Window::new(Some(12));
        for start in [0, 1, 16, 119, 120, 506, 4095] {
            for row in 0..350 {
                let frame = row + start;
                let checked = link::check_row(frame, start, 350).unwrap();
                assert_eq!(
                    w.can_predict(frame, checked),
                    !matches!(row, 0 | 119 | 239 | 349)
                );
            }
        }
        assert!(link::check_row(505, 506, u64::MAX).is_err());
    }

    #[test]
    fn unavailable_anchor_defers_speculation_without_forgetting_the_budget() {
        let mut w = Window::new(Some(12));
        let mut tick = 30;
        for seconds in [1, 2, 4, 8, 8] {
            w.defer(tick);
            tick += link::PERIOD * seconds;
            assert!(!w.can_predict(tick - 1, false));
            assert!(!w.can_predict(tick, true));
            assert!(w.can_predict(tick, false));
        }
        let next = w.restart();
        assert!(next.can_predict(2, false));
        assert_eq!(next.max, 12);
        w.recovered();
        w.defer(tick);
        assert!(w.can_predict(tick + link::PERIOD, false));
        assert_eq!(w.max, 12);
        let mut disabled = Window::new(Some(0));
        disabled.defer(120);
        disabled.recovered();
        assert!(!disabled.restart().can_predict(250, false));
    }

    #[test]
    fn confirmation_is_required_at_both_ends_and_at_heartbeats() {
        let w = Window::new(None);
        for t in 0..350 {
            assert_eq!(
                w.can_predict(t, link::check_row(t, 0, 350).unwrap()),
                !matches!(t, 0 | 119 | 239 | 349)
            );
        }
        assert!(!Window::new(Some(0)).can_predict(1, false));
    }
}
