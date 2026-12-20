//! Replay controls share hit rectangles with their painted button faces.
//! Positions are in the same logical display units as mouse and controller focus.
use super::*;

const GOLD: u32 = 0xff83cefa;
const TEXT: u32 = 0xfff5f5fc;
const SUB: u32 = 0xffc4c9cf;
const INK: u32 = 0xff1d1915;
const EDGE: u32 = 0xff70645b;

impl Viewer {
    // Camera input and pointer input are mutually exclusive. Reserve
    // clickable faces and a scrub handle for an unlocked pointer.
    fn shortcuts(&self, p: &Panel, shown: u64, end: u64, state: &str, remote: bool) {
        let w = p.width;
        let wide = w > 720.;
        let x = 16. + (w - 32.) * (shown as f32 / end.max(1) as f32).clamp(0., 1.);
        let status = format!(
            "{state}   {} / {}   {}",
            time(shown),
            time(end),
            LEGEND[self.rate]
        );
        let label = lichenthrope_game::spectator::label();
        p.fill(0., 38., w, 136., 0xe81c1915, 7.);
        p.fill(0., 47., 3., 67., GOLD, 1.);
        p.text(&status, 16., 47., 17., GOLD);
        let start = w - 16. - p.measure(&label, 16.)[0];
        if start > 32. + p.measure(&status, 17.)[0] {
            p.text(&label, start, 47., 16., TEXT);
        }
        p.fill(16., 74., w - 16., 77., EDGE, 1.);
        p.fill(16., 74., x, 77., GOLD, 1.);
        let player = if !remote {
            if self.pad {
                "View only     Y  Hide     B  Leave"
            } else {
                "View only     H  Hide     Esc  Leave"
            }
        } else if self.pad {
            if wide {
                "A  Play / Pause     D-pad  Seek / Speed     X  Restart     Y  Hide     B  Leave"
            } else {
                "A  Pause    D-pad  Seek / Speed    Y  Hide    B  Leave"
            }
        } else if wide {
            "Tab  Mouse controls     K  Pause     Left / Right  Skip 5s     Up / Down  Speed     H  Hide"
        } else {
            "Tab  Mouse controls    K  Pause    Arrows  Seek / Speed"
        };
        let camera = if self.pad {
            if wide {
                "Left stick  Fly     Right stick  Orbit     LB / RB  Height     L3  Sprint     LT / RT  Targets"
            } else {
                "Sticks  Fly / Orbit    LB / RB  Height    LT / RT  Targets"
            }
        } else if wide {
            "Mouse  Orbit     WASD  Fly     Space / Ctrl  Height     Shift  Sprint     LMB / RMB  Targets"
        } else {
            "WASD  Fly    Space / Ctrl  Height    LMB / RMB  Targets"
        };
        for (text, y, color) in [
            (self.feedback.unwrap_or(player), 84., TEXT),
            (camera, 108., SUB),
        ] {
            p.text(text, 16., y, p.fit(text, 16., w - 32.), color);
        }
    }

    fn button(&mut self, p: &Panel, x: f32, w: f32, title: &str, key: Control, primary: bool) {
        let top = 39.;
        let h = 37.;
        let enabled = if matches!(key, Control::Leave | Control::Back) {
            self.can_leave()
        } else {
            self.can_control()
        };
        let hot = enabled && self.free_cursor() && self.hot == Some(key);
        let held = hot && self.held == Some(key);
        let y = top + if held { 2. } else { 0. };
        let trim = if !enabled {
            0xff383431
        } else if primary || hot {
            GOLD
        } else {
            EDGE
        };
        let face = if !enabled {
            0xff282421
        } else {
            match (held, primary, hot) {
                (true, _, _) => 0xff6896ba,
                (_, true, true) => 0xffb6e2ff,
                (_, true, _) => GOLD,
                (_, _, true) => 0xff564e45,
                _ => 0xff36312c,
            }
        };
        p.fill(x, top + 3., x + w, top + h + 3., 0xb0050505, 5.);
        p.fill(x, y, x + w, y + h, trim, 5.);
        p.fill(x + 1., y + 1., x + w - 1., y + h - 1., face, 4.);
        let font = p.fit(title, 17., w - 12.);
        let [width, height] = p.measure(title, font);
        p.text(
            title,
            x + (w - width) * 0.5,
            y + (h - height) * 0.5,
            font,
            if !enabled {
                0xff949190
            } else if primary || held {
                INK
            } else {
                TEXT
            },
        );
        self.buttons.push(Button {
            lo: p.point(x, top),
            hi: p.point(x + w, top + h + 3.),
            key,
        });
    }

    pub(super) fn paint(&mut self, p: &Panel, shown: u64, end: u64, seeking: bool) {
        use Control::*;
        let w = p.width;
        let wide = w > 710.;
        let pos = 16. + (w - 32.) * (shown as f32 / end.max(1) as f32).clamp(0., 1.);
        let shared = self.party.as_ref().is_some_and(|p| p.shared());
        let waiting = self.party.as_ref().is_some_and(|p| p.blocked());
        let remote = self.can_control();
        let branch = wide && self.paused && !shared;
        let state = if self.exit_prompt {
            "LEAVE REPLAY?"
        } else if waiting {
            "WAITING"
        } else if self.preview.is_some() {
            "PREVIEW"
        } else if seeking {
            "SEEKING"
        } else if self.paused {
            "PAUSED"
        } else {
            "REPLAY"
        };
        if !self.free_cursor() && !self.exit_prompt {
            self.track = None;
            self.hot = None;
            self.hover = false;
            self.held = None;
            self.shortcuts(p, shown, end, state, remote);
            return;
        }
        p.fill(0., 0., w, 136., 0xf01c1915, 8.);
        p.fill(0., 10., 3., 31., GOLD, 1.);
        p.text(state, 16., 10., 19., GOLD);
        if self.exit_prompt {
            self.track = None;
            self.button(p, 16., (w - 42.) * 0.5, "Keep watching", Back, true);
            self.button(
                p,
                26. + (w - 42.) * 0.5,
                (w - 42.) * 0.5,
                "Leave replay",
                Leave,
                false,
            );
            p.text(
                if self.pad {
                    "B  Stay      A  Leave"
                } else {
                    "Esc  Stay      Enter  Leave"
                },
                16.,
                94.,
                17.,
                TEXT,
            );
            return;
        }
        p.text(
            &format!("{} / {}    {}", time(shown), time(end), LEGEND[self.rate]),
            110.,
            11.,
            17.,
            TEXT,
        );
        let mut info_end = 314.;
        if wide {
            let tick = format!("TICK  {shown}");
            p.text(&tick, 340., 12., 15., SUB);
            info_end = 356. + p.measure(&tick, 15.)[0];
            if !remote {
                let end = info_end + p.measure("VIEW ONLY", 15.)[0] + 16.;
                p.fill(info_end, 7., end, 29., 0xff413832, 4.);
                p.text("VIEW ONLY", info_end + 8., 10., 15., SUB);
                info_end = end + 14.;
            }
        }
        let label = lichenthrope_game::spectator::label();
        let x = w - 15. - p.measure(&label, 16.)[0];
        if x > info_end {
            p.text(&label, x, 11., 16., SUB);
        }
        let mut row = vec![
            ("Start", Restart),
            ("-5s", Shift(-600)),
            ("< 1", Shift(-1)),
            (if self.paused { "Play" } else { "Pause" }, Pause),
            ("1 >", Shift(1)),
            ("+5s", Shift(600)),
            ("Slower", Change(-1)),
            ("Faster", Change(1)),
        ];
        if branch {
            row.push(("Take over", Takeover));
        }
        if wide {
            row.push(("End", End));
        }
        row.push(("Exit", Back));
        let gap = if wide { 7. } else { 4. };
        let slots = row.len() as f32;
        let width = (w - 32. - gap * (slots - 1.)) / (slots + 0.45 + if branch { 0.4 } else { 0. });
        let mut x = 16.;
        for (title, key) in row {
            let size = width
                * match key {
                    Pause => 1.45,
                    Takeover => 1.4,
                    _ => 1.,
                };
            self.button(p, x, size, title, key, key == Pause);
            x += size + gap;
        }
        self.track = Some(Track {
            left: p.point(16., 97.).0,
            right: p.point(w - 16., 97.).0,
            middle: p.point(16., 97.).1,
            radius: 12. * p.scale,
        });
        let hot = self.hover || self.preview.is_some();
        let bar = if hot { 4. } else { 2.5 };
        p.fill(16., 97. - bar, w - 16., 97. + bar, EDGE, 2.);
        p.fill(16., 97. - bar, pos, 97. + bar, GOLD, 2.);
        p.fill(pos - 4., 89., pos + 4., 105., TEXT, 3.);
        let help = if waiting {
            "Waiting for everyone to finish loading"
        } else if shared && !remote {
            if !self.can_leave() {
                "View only    Move to fly    Bumpers or Space / Ctrl for height    Triggers or mouse for targets"
            } else if self.pad {
                "View only    Left stick  Fly    Triggers  Targets    Bumpers  Height    Y  Hide    B  Leave"
            } else {
                "View only    WASD  Fly    Space / Ctrl  Height    LMB / RMB  Targets    H  Hide    Esc  Leave"
            }
        } else if self.preview.is_some() {
            "Release to seek and pause"
        } else if self.hover {
            "Drag to choose a frame"
        } else if self.hot.is_some() && self.free_cursor() {
            match self.hot.unwrap() {
                Pause => "K or P  Play and pause",
                Restart => "Home  Go to the beginning",
                End => "End  Go to the final frame",
                Takeover => "T  Play from here in a new recording",
                Shift(-1 | 1) => "Comma and period  Step one frame",
                Shift(_) => "Left and right arrows  Skip five seconds",
                Change(_) => "Up and down arrows  Change playback speed",
                _ => "Esc  Leave replay",
            }
        } else {
            self.feedback.unwrap_or(match (self.pad,wide) {
                (true,true) => "A  Play / Pause    D-pad  Seek / Speed    Triggers  Target    Bumpers  Height    L3  Sprint",
                (true,_) => "A  Play / Pause    D-pad  Seek / Speed    B  Exit",
                (false,true) => "Tab  Camera controls    Drag timeline  Seek    Middle drag  Orbit    WASD  Fly    H  Hide",
                _ => "Tab  Camera controls    Drag timeline  Seek    K  Play / Pause",
            })
        };
        p.text(help, 16., 110., p.fit(help, 15., w - 32.), SUB);
    }
}
