//! A pause request rides a normal command row. Agree to stop beyond the
//! largest prediction window so no peer can have committed past the stop.
//! While stopped, use a separate packet kind on the same authenticated
//! stream. These exchanges advance the MAC sequence, never a game tick.
use super::{
    Action, Change, Duration, Header, Instant, Link, MAX_PREDICTION, Packet, State, TIMEOUT,
    TryRecvError,
};
use lichenthrope_game::timeline::views;

pub(super) const REQUEST: &[u8] = b"\0L-pause";
const STAY: &[u8] = b"\0L-hold";
const OPEN: &[u8] = b"\0L-hold-all";
const RESUME: &[u8] = b"\0L-resume";
const CADENCE: Duration = Duration::from_millis(125);

#[derive(PartialEq, Eq, Clone, Copy, Debug)]
pub(super) enum Pulse {
    Stay,
    Open,
    Resume,
}
impl Pulse {
    pub(super) fn name(self) -> &'static [u8] {
        match self {
            Self::Stay => STAY,
            Self::Open => OPEN,
            Self::Resume => RESUME,
        }
    }
    pub(super) fn parse(name: &[u8]) -> Option<Self> {
        match name {
            STAY => Some(Self::Stay),
            OPEN => Some(Self::Open),
            RESUME => Some(Self::Resume),
            _ => None,
        }
    }
    pub(super) fn packet(self, checked: bool) -> Packet {
        Packet {
            delta: vec![Change(Action(0, self.name().to_vec()), State::default())],
            checksum: checked.then_some([0; 16]),
        }
    }
    pub(super) fn read(packet: &Packet) -> Result<Option<Self>, String> {
        let Some(Change(action, state)) =
            packet.delta.iter().find(|c| Self::parse(&c.0.1).is_some())
        else {
            return Ok(None);
        };
        if action.0 != 0
            || packet.delta.len() != 1
            || *state != State::default()
            || packet.checksum.is_some_and(|x| x != [0; 16])
        {
            return Err("Invalid paused session control".into());
        }
        Ok(Self::parse(&action.1))
    }
}

#[derive(Clone, Default)]
pub(super) struct Pause {
    pub(super) allow_all: bool,
    at: Option<u64>,
    ignore_before: u64,
    resume: bool,
    sent: Option<Instant>,
    outstanding: bool,
}
impl Pause {
    pub(super) fn new(header: &Header) -> Self {
        let allow_all = header
            .entry
            .as_ref()
            .and_then(|e| e.public_start().0.get("allow_pause"))
            .and_then(serde_json::Value::as_bool)
            .unwrap_or(false);
        Self {
            allow_all,
            ..Self::default()
        }
    }
    pub(super) fn clear(&mut self) {
        *self = Self {
            allow_all: self.allow_all,
            ..Self::default()
        };
        views::reset_pause();
    }
    pub(super) fn request(&mut self, tick: u64, seat: u32, delay: usize, end: u64) {
        if tick < self.ignore_before || (seat != 0 && !self.allow_all) {
            return;
        }
        let at = tick.saturating_add(delay as u64 + u64::from(MAX_PREDICTION));
        if at < end {
            self.at = Some(self.at.map_or(at, |known| known.min(at)));
        }
    }
    fn release(&mut self, tick: u64) {
        self.clear();
        // Inputs sampled before this barrier may still be in the delay queue.
        self.ignore_before = tick;
    }
    pub(super) fn capture(
        &mut self,
        seat: u32,
        tick: u64,
        delay: usize,
        end: u64,
    ) -> Option<Change> {
        if !views::take_pause() || self.at.is_some() || !self.allow_all && seat != 0 {
            return None;
        }
        self.request(tick, seat, delay, end);
        self.at
            .map(|_| Change(Action(0, REQUEST.to_owned()), State::default()))
    }
    pub(super) fn consume(&mut self, delta: &mut Vec<Change>, tick: u64, delay: usize, end: u64) {
        delta.retain(|Change(action, _)| {
            if action.1 != REQUEST {
                return true;
            }
            self.request(tick, action.0, delay, end);
            false
        });
    }
}

impl Link {
    pub(in super::super) fn all_pause(&self) -> bool {
        self.pause.allow_all
    }
    pub(in super::super) fn stop_due(&self, frame: u64) -> bool {
        self.pause.at.is_some_and(|at| frame >= at)
    }
    /// Wait only on the IO worker. The editor, menus and event pump stay live.
    pub(in super::super) fn hold(&mut self, frame: u64) -> Result<bool, String> {
        if self.pause.at != Some(frame) || self.sent != frame {
            return Err("Invalid command pause boundary".into());
        }
        let channel = self.channel.as_mut().ok_or("Missing paused connection")?;
        let state = &mut self.pause;
        state.resume |= views::take_resume() || views::ending();
        if state.outstanding {
            match channel.control.try_recv() {
                Ok(Pulse::Resume) => {
                    state.release(frame);
                    eprintln!("Command session resumed at tick {frame}");
                    return Ok(false);
                }
                Ok(Pulse::Stay) => state.outstanding = false,
                Ok(Pulse::Open) => return Err("Unexpected pause permission".into()),
                Err(TryRecvError::Disconnected) => {
                    return Err("Connection closed during pause".into());
                }
                Err(TryRecvError::Empty) => {
                    if state.sent.is_some_and(|start| start.elapsed() >= TIMEOUT) {
                        return Err("Timed out during pause".into());
                    }
                    return Ok(true);
                }
            }
        }
        if state.resume || state.sent.is_none_or(|start| start.elapsed() >= CADENCE) {
            let signal = if state.resume {
                Pulse::Resume
            } else if self.local_base == 0 && state.allow_all {
                Pulse::Open
            } else {
                Pulse::Stay
            };
            let p = signal.packet(super::check_row(frame, self.origin, self.end)?);
            channel.publish(&p.delta, p.checksum)?;
            state.sent = Some(Instant::now());
            state.outstanding = true;
        }
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simultaneous_pauses_use_the_first_allowed_boundary() {
        let mut p = Pause::default();
        let end = 500;
        p.request(51, 1, 3, end);
        assert_eq!(p.at, None);
        p.allow_all = true;
        p.request(55, 0, 3, end);
        p.request(52, 2, 3, end);
        p.request(60, 1, 3, end);
        let at = 52 + 3 + u64::from(MAX_PREDICTION);
        assert_eq!(p.at, Some(at));
        p.release(at);
        assert!(p.allow_all);
        p.request(at - 1, 1, 3, end);
        p.request(end - 3, 0, 3, end);
        assert_eq!(p.at, None);
        p.request(at, 1, 3, end);
        assert_eq!(p.at, Some(at + 3 + u64::from(MAX_PREDICTION)));
    }
    #[test]
    fn control_pulses_are_disjoint_from_input_and_heartbeat_packets() {
        for pulse in [Pulse::Stay, Pulse::Open, Pulse::Resume] {
            for checked in [false, true] {
                let mut packet = pulse.packet(checked);
                assert_eq!(Pulse::read(&packet), Ok(Some(pulse)));
                packet.checksum = Some([1; 16]);
                assert!(Pulse::read(&packet).is_err());
                packet.checksum = None;
                packet
                    .delta
                    .push(Change(Action(0, b"forward".to_vec()), State::default()));
                assert!(Pulse::read(&packet).is_err());
            }
        }
    }
    #[test]
    fn preserve_buttons_in_a_pause_row_without_injecting_a_menu_press() {
        let mut state = Pause::default();
        let mut row = vec![
            Change(Action(0, b"left".to_vec()), State::default()),
            Change(Action(0, REQUEST.to_vec()), State::default()),
        ];
        state.consume(&mut row, 6, 2, 120);
        assert!(state.at.is_some());
        assert_eq!(row.len(), 1);
        assert_eq!(row[0].0.1, b"left");
    }
}
