//! Replay transport and the playback strip. Clock speed, key presses and
//! visibility are display state. None is an input to the simulated match.
use super::SESSION;
mod strip;
use lichenthrope_game::Overlay;
const TICKS: u64 = 120;
pub(super) const RATES: [i32; 6] = [1, 2, 4, 8, 16, 32];
const LEGEND: [&str; 6] = ["1/4x", "1/2x", "1x", "2x", "4x", "8x"];
/// Logical SDL coordinates from the most recently presented frame. No
/// renderer pointers or transport actions are part of a game checkpoint.
#[derive(Clone, Copy)]
struct Track {
    left: f32,
    right: f32,
    middle: f32,
    radius: f32,
}
impl Track {
    fn contains(self, x: f32, y: f32) -> bool {
        (y - self.middle).abs() <= self.radius
            && (self.left - self.radius..=self.right + self.radius).contains(&x)
    }
    fn tick(self, x: f32, end: u64) -> u64 {
        let fraction = ((x - self.left) / (self.right - self.left)).clamp(0., 1.);
        ((fraction as f64 * end as f64).round() as u64).clamp(1, end.saturating_sub(1).max(1))
    }
}
#[derive(Clone, Copy)]
struct Button {
    lo: Point,
    hi: Point,
    key: Control,
}
impl Button {
    fn contains(&self, x: f32, y: f32) -> bool {
        (self.lo.0..=self.hi.0).contains(&x) && (self.lo.1..=self.hi.1).contains(&y)
    }
}
pub(super) struct Viewer {
    pub(super) party: Option<super::watch::Playback>,
    buttons: Vec<Button>,
    hot: Option<Control>,
    held: Option<Control>,
    exit_prompt: bool,
    pub leaving: bool,
    cursor: bool,
    mouse_override: Option<bool>,
    tick: u64,
    pub destination: Option<u64>,
    pub(super) paused: bool,
    track: Option<Track>,
    preview: Option<u64>,
    hover: bool,
    hidden: bool,
    pub(super) rate: usize,
    pub(super) phase: f64,
    last_phase: f32,
    pad: bool,
    takeover: bool,
    limit: Option<u64>,
    feedback: Option<&'static str>,
}
impl Default for Viewer {
    fn default() -> Self {
        Self {
            party: None,
            buttons: Vec::new(),
            hot: None,
            held: None,
            exit_prompt: false,
            leaving: false,
            cursor: false,
            mouse_override: None,
            tick: 0,
            destination: None,
            paused: false,
            track: None,
            preview: None,
            hover: false,
            hidden: false,
            rate: 2,
            phase: 0.,
            last_phase: 0.,
            pad: false,
            takeover: false,
            limit: None,
            feedback: None,
        }
    }
}
#[derive(Debug, Clone, Copy, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub(super) enum Control {
    Seek(u64),
    Back,
    Leave,
    Pause,
    Takeover,
    Shift(i64),
    Change(i32),
    Restart,
    End,
    Hide,
}
fn command(key: i32, pad: bool) -> Option<Control> {
    // SDL_Scancode or SDL_GameControllerButton. Use the physical keys so
    // layout changes during a replay do not move transport controls.
    use Control::*;
    Some(match (pad, key) {
        (false, 41) | (true, 1) => Back,
        (false, 14 | 19) | (true, 0) => Pause,
        (false, 23) | (true, 4) => Takeover,
        (false, 11) | (true, 3) => Hide,
        (false, 13 | 80) | (true, 13) => Shift(-600),
        (false, 15 | 79) | (true, 14) => Shift(600),
        (false, 54) => Shift(-1),
        (false, 55) => Shift(1),
        (false, 45 | 81 | 86) | (true, 12) => Change(-1),
        (false, 46 | 82 | 87) | (true, 11) => Change(1),
        (false, 74) | (true, 2) => Restart,
        (false, 77) => End,
        _ => return None,
    })
}
impl Viewer {
    pub(super) fn new(limit: Option<u64>) -> Self {
        Self {
            limit,
            ..Self::default()
        }
    }

    fn free_cursor(&self) -> bool {
        self.exit_prompt
            || (!self.hidden && (self.cursor || self.mouse_override.unwrap_or(self.paused)))
    }

    fn toggle_pointer(&mut self) {
        if !self.exit_prompt {
            self.mouse_override = Some(self.hidden || !self.free_cursor());
            self.hidden = false;
            self.pad = false;
            self.held = None;
            self.hot = None;
            self.preview = None;
            self.hover = false;
        }
    }

    fn can_control(&self) -> bool {
        self.party
            .as_ref()
            .is_none_or(|p| !p.shared() || p.has_remote())
    }
    fn can_leave(&self) -> bool {
        self.party
            .as_ref()
            .is_none_or(|p| !p.shared() || p.can_leave())
    }
    fn pointer(&mut self, phase: u8, x: f32, y: f32, end: u64) -> bool {
        if phase == 3 || !self.free_cursor() || end < 2 {
            self.held = None;
            self.hot = None;
            self.preview = None;
            self.hover = false;
            if phase == 3 {
                self.cursor = false;
                self.mouse_override = None;
            }
            return false;
        }
        self.hot = self
            .buttons
            .iter()
            .find(|b| b.contains(x, y))
            .map(|b| b.key);
        // Consume disabled buttons too. Clicking the timeline without a
        // remote must not seek, show a false preview or cycle the camera.
        let allowed = if self.exit_prompt || self.hot == Some(Control::Back) {
            self.can_leave()
        } else {
            self.can_control()
        };
        if !allowed {
            let inside = self.hot.take().is_some() || self.track.is_some_and(|t| t.contains(x, y));
            self.preview = None;
            self.held = None;
            self.hover = false;
            return inside;
        }
        if phase == 1 && self.hot.is_some() {
            self.held = self.hot;
            self.pad = false;
            return true;
        }
        if phase == 2
            && let Some(hit) = self.held.take()
        {
            if self.hot == Some(hit) {
                self.press(hit, self.tick, end);
            }
            return true;
        }
        if self.exit_prompt {
            return true;
        }
        let Some(track) = self.track else {
            return false;
        };
        self.hover = track.contains(x, y);
        match phase {
            0 => {
                if self.preview.is_some() {
                    self.preview = Some(track.tick(x, end));
                }
                self.preview.is_some() || self.hover || self.hot.is_some()
            }
            1 if self.hover => {
                self.preview = Some(track.tick(x, end));
                self.feedback = None;
                self.takeover = false;
                self.pad = false;
                true
            }
            2 if self.preview.take().is_some() => {
                self.press(Control::Seek(track.tick(x, end)), self.tick, end);
                true
            }
            _ => false,
        }
    }

    fn press(&mut self, key: Control, tick: u64, end: u64) {
        if matches!(key, Control::Back | Control::Leave) && !self.can_leave() {
            self.feedback = Some("Only the local leader can leave the replay.");
            return;
        }
        if self.exit_prompt && !matches!(key, Control::Back | Control::Leave) {
            return;
        }
        if let Some(ref mut party) = self.party
            && party.shared()
            && !matches!(key, Control::Back | Control::Leave | Control::Hide)
        {
            if key == Control::Takeover {
                self.feedback = Some("Open a replay alone to take over.");
            } else if !party.request(key) {
                self.feedback = Some("Playback controls belong to the host.");
            }
            return;
        }
        self.use_control(key, tick, end);
    }

    pub(super) fn use_control(&mut self, key: Control, tick: u64, end: u64) {
        use Control::*;
        self.preview = None;
        self.hover = false;
        self.feedback = None;
        self.takeover = false;
        self.held = None;
        match key {
            Back => {
                self.exit_prompt = !self.exit_prompt;
                self.hidden = false;
            }
            Leave => {
                self.leaving = true;
                self.exit_prompt = false;
            }
            Seek(at) => {
                self.destination = Some(at.clamp(1, end.saturating_sub(1).max(1)));
                self.paused = true;
            }
            Pause => {
                self.paused = !self.paused;
                self.mouse_override = None;
            }
            Takeover => {
                if self.paused {
                    self.takeover = true;
                } else {
                    self.feedback = Some("Pause to play from this point");
                }
            }
            Hide => self.hidden = !self.hidden,
            Restart => self.destination = Some(1),
            End => self.destination = Some(end.saturating_sub(1).max(1)),
            Shift(n) => {
                if n.unsigned_abs() == 1 {
                    self.paused = true;
                }
                let from = self.destination.unwrap_or(tick);
                self.destination = Some(
                    from.saturating_add_signed(n)
                        .clamp(1, end.saturating_sub(1).max(1)),
                );
            }
            Change(i) => {
                self.rate = self
                    .rate
                    .saturating_add_signed(i as isize)
                    .min(RATES.len() - 1)
            }
        }
        if self.destination.is_some() {
            self.phase = 0.;
        }
    }
    pub fn steps(&mut self, live: i32) -> i32 {
        lichenthrope_game::spectator::clock(|fraction| {
            let ticks = self.advance(live, fraction);
            (ticks, self.phase as f32)
        })
    }
    fn advance(&mut self, live: i32, fraction: f32) -> i32 {
        // Scale elapsed time, including sub-tick motion. Keep reading the
        // live clock on pause without moving either skeletons or cameras.
        let elapsed = f64::from(live.max(0)) + f64::from(fraction)
            - f64::from(std::mem::replace(&mut self.last_phase, fraction));
        if self.paused
            || self.party.as_ref().is_some_and(|p| p.blocked())
            || (self.exit_prompt && !self.party.as_ref().is_some_and(|p| p.shared()))
        {
            return 0;
        }
        let value = self.phase + elapsed.max(0.) * f64::from(RATES[self.rate]) / 4.;
        self.phase = value.fract();
        value as i32
    }
}
#[unsafe(no_mangle)]
extern "C" fn lich_viewer_free_cursor() -> bool {
    SESSION.with_borrow(|s| {
        s.as_ref()
            .and_then(|s| s.viewer.as_ref())
            .is_some_and(Viewer::free_cursor)
    })
}

#[unsafe(no_mangle)]
extern "C" fn lich_viewer_pointer(phase: u8, x: i32, y: i32) -> bool {
    SESSION.with_borrow_mut(|session| {
        let Some(s) = session else { return false };
        let Some(v) = &mut s.viewer else { return false };
        v.tick = s.checkpoints.cursor(s.frame);
        v.pointer(phase, x as f32, y as f32, s.until)
    })
}

#[unsafe(no_mangle)]
extern "C" fn lich_viewer_command(code: i32, pad: bool, pressed: bool) -> bool {
    if !lichenthrope_game::spectator::active() {
        return false;
    }
    SESSION.with_borrow_mut(|session| {
        let Some(s) = session else { return false };
        let Some(v) = &mut s.viewer else { return false };
        if !pad && code == 43 {
            // Tab
            if pressed {
                v.toggle_pointer();
            }
            return true;
        }
        if !pad && matches!(code, 226 | 230) {
            v.cursor = pressed;
            if pressed {
                v.hidden = false;
                v.pad = false;
            } else if !v.free_cursor() {
                v.held = None;
                v.hot = None;
                v.preview = None;
            }
            return true;
        }
        let key = if v.exit_prompt && matches!((pad, code), (false, 40 | 88) | (true, 0 | 6)) {
            Control::Leave
        } else if let Some(key) = command(code, pad) {
            key
        } else {
            return v.exit_prompt;
        };
        if pressed {
            v.pad = pad;
            v.press(key, s.checkpoints.cursor(s.frame), s.until);
            eprintln!(
                "Replay control {code} at {} rate {} paused {}",
                s.frame, LEGEND[v.rate], v.paused
            );
        }
        true
    })
}
/// Called between completed simulation ticks, after a seek has settled.
/// Until the complete, verified prefix is written the viewer is read-only.
/// Failures leave its original file, input state and cursor untouched.
pub(super) fn takeover(s: &mut super::Session) -> bool {
    let Some(viewer) = &mut s.viewer else {
        return false;
    };
    if !std::mem::take(&mut viewer.takeover) || !viewer.paused {
        return false;
    }
    if s.frame == 0
        || s.frame >= s.until
        || s.first_mismatch.is_some()
        || s.link.is_some()
        || s.writer.is_some()
        || s.rollback.active()
    {
        viewer.feedback = Some("Cannot play from this tick");
        return false;
    }
    let Some(reader) = &s.reader else {
        return false;
    };
    let branch = super::library::branch_path(&super::library::root()).and_then(|path| {
        reader
            .branch(path, &s.header, s.frame)
            .map_err(|e| e.to_string())
    });
    let writer = match branch {
        Ok(writer) => writer,
        Err(e) => {
            eprintln!("Could not take over the replay: {e}");
            viewer.feedback = Some("Could not create a branch. Replay unchanged.");
            return false;
        }
    };
    s.until = viewer.limit.unwrap_or(u64::MAX);
    // Retain already verified anchors under the original film's ID.
    // The branch will receive its own index and command offsets.
    s.checkpoints.commit(&reader.id);
    s.checkpoints.begin_branch(s.frame);
    s.viewer = None;
    s.reader = None;
    s.expected = None;
    s.writer = Some(writer.into());
    s.branch = Some(s.frame);
    s.strict = true;
    s.publish_access();
    eprintln!("Control returned at tick {} from paused replay", s.frame);
    true
}

pub(super) fn time(t: u64) -> String {
    let seconds = t / TICKS;
    format!("{:02}:{:02}", seconds / 60, seconds % 60)
}
#[derive(Clone, Copy)]
struct Point(f32, f32);
struct Panel {
    origin: Point,
    scale: f32,
    width: f32,
}
impl Panel {
    fn new(w: f32, h: f32, warning: bool) -> Option<Self> {
        let scale = (h / 790.).clamp(0.84, 1.9).min(w / 490.).min(h / 208.);
        let width = (w / scale - 40.).min(if warning { 420. } else { 910. });
        let y = if warning {
            // Reserve the top strip for team scores and countdowns.
            (0.12 * h).min(100. * scale)
        } else {
            h - 155. * scale
        };
        Overlay::active().then_some(Self {
            origin: Point((w - width * scale) * 0.5, y),
            scale,
            width,
        })
    }
    fn point(&self, dx: f32, dy: f32) -> Point {
        Point(
            self.origin.0 + dx * self.scale,
            self.origin.1 + dy * self.scale,
        )
    }
    fn fill(&self, l: f32, t: f32, r: f32, b: f32, color: u32, corner: f32) {
        let Point(x0, y0) = self.point(l, t);
        let Point(x1, y1) = self.point(r, b);
        Overlay::fill([x0, y0], [x1, y1], color, corner * self.scale);
    }
    fn measure(&self, word: &str, font: f32) -> [f32; 2] {
        Overlay::measure(font * self.scale, word).map(|n| n / self.scale)
    }
    fn fit(&self, word: &str, font: f32, width: f32) -> f32 {
        let [w, _] = self.measure(word, font);
        if w <= width || w == 0. {
            font
        } else {
            (font * (width - 1.) / w).max(1.)
        }
    }
    fn text(&self, word: &str, dx: f32, dy: f32, size: f32, col: u32) {
        let Point(x, y) = self.point(dx, dy);
        Overlay::text([x, y], size * self.scale, col, word)
    }
}
#[unsafe(no_mangle)]
extern "C" fn lich_viewer_draw(w: f32, h: f32) {
    if w < 160.0 || h < 100.0 {
        return;
    }
    SESSION.with_borrow_mut(|session| {
        let Some(s) = session else { return };
        // Draw once per display frame, even when simulation is paused.
        // This is independent of editor diagnostics and of replay controls.
        if let Some(tick) = s.first_mismatch
            && (s.link.is_some() || !s.strict)
            && super::policy() == super::Policy::Warn
            && let Some(banner) = Panel::new(w, h, true)
        {
            banner.fill(0., 0., banner.width, 59., 0xf522182e, 6.);
            banner.fill(0., 0., 5., 59., 0xff5369ff, 2.);
            let (title, detail) = if s.link.is_some() {
                ("MATCH OUT OF SYNC", "Replay saving stopped")
            } else {
                ("REPLAY OUT OF SYNC", "Playback may differ")
            };
            banner.text(title, 18., 7., 20., 0xffa4b0ff);
            banner.text(
                &format!("Tick {tick}  /  {detail}"),
                18.,
                33.,
                16.,
                0xfffbfaf7,
            );
        }
        if s.first_mismatch.is_none()
            && s.link.as_ref().is_some_and(|l| l.catching_up())
            && let Some(panel) = Panel::new(w, h, true)
        {
            let detail = if s.frame < s.checkpoints.target {
                format!(
                    "Catching up   {} / {}",
                    time(s.frame),
                    time(s.checkpoints.target)
                )
            } else {
                "Verifying live match…".into()
            };
            panel.fill(0., 0., panel.width, 59., 0xec231f1b, 6.);
            panel.fill(0., 0., 5., 59., 0xff68c9e8, 2.);
            panel.text("JOINING MATCH", 18., 7., 20., 0xff94dcf7);
            panel.text(&detail, 18., 33., 16., 0xfffbfaf7);
        }
        let Some(v) = &mut s.viewer else { return };
        v.buttons.clear();
        if v.hidden {
            v.track = None;
            return;
        }
        let Some(strip) = Panel::new(w, h, false) else {
            return;
        };
        let shown = v.preview.unwrap_or(s.frame);
        let seeking = s.frame < s.checkpoints.target;
        v.paint(&strip, shown, s.until, seeking);
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dragging_seeks_once_on_release_and_cancels_on_focus_or_transport_changes() {
        let mut v = Viewer {
            track: Some(Track {
                left: 30.,
                right: 990.,
                middle: 700.,
                radius: 12.,
            }),
            ..Default::default()
        };
        assert!(!v.pointer(1, 510., 700., 1200));
        v.use_control(Control::Pause, 6, 1200);
        assert!(v.pointer(1, 510., 700., 1200));
        assert_eq!(v.preview, Some(600));
        assert!(v.pointer(0, 1030., 730., 1200));
        assert_eq!(v.preview, Some(1199));
        assert_eq!(v.destination, None);
        v.pointer(2, 5., 600., 1200);
        assert_eq!(v.destination.take(), Some(1));
        v.pointer(1, 30., 700., 1200);
        v.pointer(3, 0., 0., 1200);
        v.pointer(2, 690., 700., 1200);
        assert!(v.destination.is_none());
        v.pointer(1, 300., 700., 1200);
        v.use_control(Control::Hide, 6, 1200);
        assert!(!v.free_cursor());
        assert!(v.preview.is_none());
        assert!(!v.pointer(2, 800., 700., 1200));
    }

    #[test]
    fn pointer_can_be_unlocked_during_play_and_recaptured_during_pause() {
        let mut v = Viewer::default();
        assert!(!v.free_cursor());
        v.toggle_pointer();
        assert!(v.free_cursor());
        v.use_control(Control::Pause, 1, 20);
        assert!(v.free_cursor());
        v.toggle_pointer();
        assert!(!v.free_cursor());
        v.use_control(Control::Hide, 1, 20);
        v.toggle_pointer();
        assert!(v.free_cursor());
        assert!(!v.hidden);
    }

    #[test]
    fn slow_display_phase_is_continuous_and_pause_holds_a_single_pose() {
        let mut v = Viewer {
            rate: 0,
            ..Viewer::default()
        };
        for i in 1..=32 {
            let frame = v.advance(i32::from(i % 4 == 0), (i % 4) as f32 * 0.25);
            assert_eq!(frame, i32::from(i % 16 == 0));
            assert_eq!(v.phase, (i % 16) as f64 / 16.);
        }
        v.advance(0, 0.5);
        v.paused = true;
        for i in 0..12 {
            assert_eq!(v.advance(1, (i % 4) as f32 * 0.25), 0);
            assert_eq!(v.phase, 0.125);
        }
        v.paused = false;
        assert_eq!(v.advance(1, 0.), 0);
        assert_eq!(v.phase, 0.1875);
    }

    #[test]
    fn transport_stops_steps_and_rate_changes_do_not_lose_fractional_time() {
        let mut v = Viewer::default();
        v.use_control(Control::Change(-5), 1, 200);
        assert_eq!((0..45).map(|_| v.steps(3)).sum::<i32>(), 33);
        assert_eq!(v.steps(1), 1);
        v.use_control(Control::Shift(-1), 21, 200);
        assert_eq!(v.destination, Some(20));
        assert_eq!(v.steps(4), 0);
        v.use_control(Control::Shift(600), 21, 200);
        assert_eq!(v.destination, Some(199));
        v.use_control(Control::Shift(-600), 21, 200);
        assert_eq!(v.destination, Some(1));
        v.use_control(Control::Pause, 1, 200);
        v.use_control(Control::Change(9), 1, 200);
        assert_eq!(v.steps(4), 32);
        assert_eq!(time(120 * 61 + 119), "01:01");
    }
    #[test]
    fn opposite_skips_cancel_even_if_the_first_seek_is_still_running() {
        let mut v = Viewer::default();
        let mut index = super::super::checkpoint::Index::default();
        v.use_control(Control::Shift(600), index.cursor(276), 2220);
        index.target = v.destination.take().unwrap();
        for at in [276, 340, 852, 876] {
            v.use_control(Control::Shift(-600), index.cursor(at), 2220);
            assert_eq!(v.destination.take(), Some(276));
        }
        // Once playing past that position a shift uses the live frame.
        v.use_control(Control::Shift(1), index.cursor(931), 2220);
        assert_eq!(v.destination, Some(932));
    }

    #[test]
    fn takeover_is_a_deliberate_action_on_the_paused_frame() {
        let mut v = Viewer::default();
        v.use_control(Control::Takeover, 18, 200);
        assert!(!v.takeover);
        v.use_control(Control::Pause, 18, 200);
        v.use_control(Control::Takeover, 18, 200);
        assert!(v.takeover && v.paused);
        // A subsequent movement or resume cancels the queued handoff.
        v.use_control(Control::Shift(-1), 18, 200);
        assert!(!v.takeover && v.paused);
        v.use_control(Control::Takeover, 18, 200);
        v.use_control(Control::Pause, 18, 200);
        assert!(!v.takeover && !v.paused);
    }

    #[test]
    fn pad_and_keys_drive_identical_transport_actions() {
        for (key, pad) in [
            (14, 0),
            (23, 4),
            (11, 3),
            (80, 13),
            (79, 14),
            (74, 2),
            (45, 12),
            (46, 11),
        ] {
            assert_eq!(command(key, false), command(pad, true))
        }
        assert_eq!(command(6, true), None);
    }
}
