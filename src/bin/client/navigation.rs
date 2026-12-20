//! Controller menus share real button bounds with the pointer. A synthesized
//! edge lives for one frame here and never enters Bevy's global input state.
use super::*;
use bevy::input::{
    ButtonState,
    keyboard::{Key, KeyboardInput},
};
use overlay::{BACK, DARK, INK, Ink, WARM, WHITE, rect};

#[derive(Default)]
pub struct Nav {
    pub primary: Option<Entity>,
    focus: Option<Rect>,
    pub active: bool,
    stick: bool,
    glyph: usize,
    shift: bool,
    consumed: Option<GamepadButton>,
}

fn targets(c: &Client) -> Vec<Rect> {
    if let Some(b) = &c.setup.browser {
        return b
            .buttons(matches!(c.screen, Screen::Paused | Screen::Finished))
            .into_iter()
            .map(|(_, r, _)| r)
            .collect();
    }
    if c.screen == Screen::Menu && c.setup.network.active {
        return c.setup.network.targets(c);
    }
    if c.screen == Screen::Menu {
        let mut all: Vec<_> = (0..modes::ALL.len()).map(overlay::card).collect();
        all.extend([
            overlay::couch(),
            overlay::start(),
            setup::toggle(),
            network::toggle(),
            browser::toggle(c),
        ]);
        if c.setup.open {
            all.extend(setup::ui_buttons(&c.setup).into_iter().map(|v| v.0));
        }
        return all;
    }
    if matches!(c.screen, Screen::Paused | Screen::Finished) {
        return vec![browser::toggle(c)];
    }
    vec![]
}

fn neighbor(all: &[Rect], from: Rect, dir: Vec2) -> Rect {
    let along = |r: Rect| if dir.x == 0. { r.height() } else { r.width() };
    let across = |r: Rect| if dir.x != 0. { r.height() } else { r.width() };
    all.iter()
        .copied()
        .filter_map(|r| {
            let delta = r.center() - from.center();
            let gap = delta.dot(dir) - (along(r) + along(from)) * 0.5;
            if gap < -2. {
                return None;
            }
            let cross = delta.dot(dir.perp()).abs();
            let outside = (cross - (across(r) + across(from)) * 0.5).max(0.);
            let cost = gap + cross * 0.22 + outside * 2.;
            Some((r, cost))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map_or(from, |v| v.0)
}

fn choose(stick: &mut bool, g: &Gamepad) -> Option<Vec2> {
    use GamepadButton::*;
    let v = g.left_stick();
    let mut step = None;
    if v.length_squared() < 0.10 {
        *stick = false;
    }
    if !*stick && v.length_squared() > 0.49 {
        *stick = true;
        step = Some(if v.x.abs() > v.y.abs() {
            Vec2::X * v.x.signum()
        } else {
            -Vec2::Y * v.y.signum()
        });
    }
    [
        (DPadUp, Vec2::NEG_Y),
        (DPadDown, Vec2::Y),
        (DPadLeft, Vec2::NEG_X),
        (DPadRight, Vec2::X),
    ]
    .into_iter()
    .find_map(|(button, dir)| g.just_pressed(button).then_some(dir))
    .or(step)
}

fn typing(c: &Client) -> Option<&str> {
    if let Some(browser) = &c.setup.browser {
        return browser.editing.as_deref();
    }
    if c.setup.network.active {
        return c.setup.network.typing();
    }
    if let Some((name, desc)) = &c.setup.rules.typing {
        return Some(desc.as_ref().unwrap_or(name));
    }
    if let Some((_, name)) = &c.setup.profiles.editing {
        return Some(name);
    }
    c.setup
        .search_text()
        .or_else(|| c.setup.editing.as_ref().map(|(_, s)| s.as_str()))
}
const LETTERS: &[u8; 44] = b"1234567890.abcdefghijklmnopqrstuvwxyz -_:[]/";
fn shape(index: usize, shift: bool) -> char {
    let ch = LETTERS[index] as char;
    if shift { ch.to_ascii_uppercase() } else { ch }
}

impl Nav {
    fn keyboard(
        &mut self,
        g: &Gamepad,
        dir: Option<Vec2>,
        keys: &mut ButtonInput<KeyCode>,
        events: &mut Vec<KeyboardInput>,
    ) {
        use GamepadButton::*;
        if let Some(dir) = dir {
            self.glyph =
                (self.glyph as i32 + dir.x as i32 + dir.y as i32 * 11).rem_euclid(44) as usize;
        }
        if g.just_pressed(North) {
            self.shift = !self.shift;
        }
        let (key_code, ch) = if g.just_pressed(South) {
            (KeyCode::KeyA, Some(shape(self.glyph, self.shift)))
        } else if g.just_pressed(West) {
            (KeyCode::Backspace, None)
        } else if g.just_pressed(East) {
            (KeyCode::Escape, None)
        } else if g.just_pressed(Start) {
            (KeyCode::Enter, None)
        } else {
            return;
        };
        if ch.is_none() {
            keys.press(key_code);
        }
        events.push(KeyboardInput {
            key_code,
            logical_key: Key::Character(ch.map_or_else(String::new, |v| v.to_string()).into()),
            state: ButtonState::Pressed,
            text: ch.map(|k| k.to_string().into()),
            repeat: false,
            window: Entity::PLACEHOLDER,
        });
    }
    fn menu(
        &mut self,
        c: &mut Client,
        g: &Gamepad,
        dir: Option<Vec2>,
        keys: &mut ButtonInput<KeyCode>,
        mouse: &mut ButtonInput<MouseButton>,
    ) {
        use GamepadButton::*;
        use KeyCode::*;
        let press = |b| g.just_pressed(b);
        if c.setup.browser.is_none() && matches!(c.screen, Screen::Paused | Screen::Finished) {
            if press(South) {
                self.consumed = Some(South);
            }
            if press(South) || press(Start) || press(East) {
                keys.press(if c.screen == Screen::Paused {
                    Enter
                } else {
                    KeyM
                });
            }
            if press(West) {
                keys.press(KeyM);
            }
            if press(North) {
                keys.press(KeyR);
            }
            if press(GamepadButton::Select) {
                keys.press(F2);
            }
            if press(RightTrigger) {
                keys.press(F5);
            }
            if g.pressed(LeftTrigger) {
                keys.press(Tab);
            }
            self.focus = None;
            return;
        }
        let all = targets(c);
        if all.is_empty() {
            return;
        }
        let anchor = self.focus.filter(|r| all.contains(r)).unwrap_or_else(|| {
            if c.setup.browser.is_some() || c.setup.network.active {
                all.get(1).copied().unwrap_or(all[0])
            } else {
                overlay::card(c.selected)
            }
        });
        let chosen = dir.map_or(anchor, |dir| neighbor(&all, anchor, dir));
        self.focus = Some(chosen);
        c.cursor = Some(chosen.center());
        if press(South) {
            mouse.press(MouseButton::Left);
            self.consumed = Some(South);
        }
        if press(West) {
            mouse.press(MouseButton::Right);
        }
        if press(East) && (c.setup.browser.is_some() || c.setup.network.active || c.setup.open) {
            keys.press(Escape);
        }
        if press(North) && c.setup.browser.is_none() && !c.setup.network.active {
            keys.press(Tab);
        }
        if press(GamepadButton::Select) && !c.setup.network.active && c.setup.browser.is_none() {
            keys.press(F2);
        }
        if press(RightThumb)
            && c.setup.open
            && c.setup.tab == 0
            && c.setup.browser.is_none()
            && !c.setup.network.active
        {
            self.focus = setup::ui_buttons(&c.setup)
                .into_iter()
                .find_map(|(r, control, ..)| {
                    matches!(control, setup::Control::Search).then_some(r)
                });
            keys.press(Slash);
        }
        if press(Start) {
            keys.press(Enter);
        }
        if press(LeftTrigger) {
            keys.press(PageUp);
        }
        if press(RightTrigger) {
            keys.press(PageDown);
        }
    }
    fn play(
        &mut self,
        c: &Client,
        g: &Gamepad,
        keys: &mut ButtonInput<KeyCode>,
        dir: Option<Vec2>,
    ) {
        use GamepadButton::*;
        use KeyCode::*;
        let press = |b| g.just_pressed(b);
        let online = matches!(c.session, Match::Peer(_));
        if press(Start) && (!online || g.pressed(GamepadButton::Select)) {
            keys.press(Escape);
        }
        if g.pressed(GamepadButton::Select) {
            keys.press(Tab);
        }
        if g.pressed(LeftThumb) && c.shop_enabled() {
            keys.press(KeyB);
        }
        let shop =
            c.shop_enabled() && (c.state().progression.until.is_some() || keys.pressed(KeyB));
        if shop {
            for (btn, key) in [
                (South, Enter),
                (West, KeyF),
                (North, KeyC),
                (LeftTrigger2, KeyH),
                (RightTrigger2, Space),
            ] {
                if press(btn) {
                    keys.press(key);
                    self.consumed = Some(btn);
                }
            }
            if let Some(step) = dir {
                keys.press(if step == Vec2::X {
                    ArrowRight
                } else if step == Vec2::NEG_X {
                    ArrowLeft
                } else if step == Vec2::Y {
                    ArrowDown
                } else {
                    ArrowUp
                });
            }
        } else {
            if press(DPadRight) {
                keys.press(KeyX);
            }
            if press(DPadDown) {
                keys.press(KeyG);
            }
        }
    }
    pub fn filter(&self, v: &mut Input) {
        if self.consumed.is_some() {
            v.action = Action::Idle;
        }
    }
    pub fn paint(&self, c: &Client, ink: &mut Ink) {
        if !self.active {
            return;
        }
        if let Some(edit) = typing(c) {
            ink.panel(rect(286., 161., 708., 365.), BACK);
            let preview = edit
                .chars()
                .rev()
                .take(47)
                .collect::<String>()
                .chars()
                .rev()
                .collect::<String>();
            ink.text(318., 188., 20., WHITE, format!("{preview}_"));
            for i in 0..LETTERS.len() {
                let x = 319. + 59. * (i % 11) as f32;
                let y = 235. + 53. * (i / 11) as f32;
                let chosen = i == self.glyph;
                ink.panel(rect(x, y, 53., 47.), if chosen { WARM } else { DARK });
                let ch = shape(i, self.shift);
                ink.text(
                    x + 18.,
                    y + 10.,
                    20.,
                    if chosen { INK } else { WHITE },
                    if ch == ' ' {
                        "␣".into()
                    } else {
                        ch.to_string()
                    },
                );
            }
            ink.text(
                318.,
                464.,
                16.,
                WARM,
                "A   Type     X   Erase     Y   Shift     Start   Confirm     B   Cancel",
            );
            return;
        }
        if c.screen == Screen::Menu || c.setup.browser.is_some() {
            if let Some(r) = self.focus {
                let x = r.min.x - 2.;
                let y = r.min.y - 2.;
                for line in [
                    rect(x, y, r.width() + 4., 2.),
                    rect(x, r.max.y, r.width() + 4., 2.),
                    rect(x, y, 2., r.height() + 4.),
                    rect(r.max.x, y, 2., r.height() + 4.),
                ] {
                    ink.panel(line, WHITE);
                }
            }
            ink.panel(rect(33., 695., 1211., 24.), BACK);
            ink.text(53.,697.,14.,WARM,"D-pad / stick   Move     A   Select     X   Reverse     B   Back     Y   Setup     View   Saves     Start   Play or ready");
        }
    }
}
#[allow(clippy::too_many_arguments)]
pub fn route(
    c: &mut Client,
    pads: &Query<(Entity, &Gamepad)>,
    keys: &mut ButtonInput<KeyCode>,
    mouse: &mut ButtonInput<MouseButton>,
    names: &mut Vec<KeyboardInput>,
    moved: bool,
    focused: bool,
) {
    use GamepadButton::*;
    use KeyCode::*;
    let mut nav = std::mem::take(&mut c.setup.nav);
    let manual =
        keys.get_just_pressed().next().is_some() || mouse.get_just_pressed().next().is_some();
    if !focused || manual || moved {
        nav.active = false;
        nav.focus = None;
        if manual && c.screen == Screen::Menu {
            nav.primary = None;
        }
    }
    if nav.primary.is_some_and(|id| !pads.contains(id)) {
        nav.primary = None;
    }
    let locked = c.screen != Screen::Menu && c.partner.is_some();
    let candidate = nav.primary.and_then(|id| pads.get(id).ok()).or_else(|| {
        if locked {
            return None;
        }
        pads.iter().find(|(_, g)| {
            g.get_just_pressed().next().is_some() || g.left_stick().length_squared() > 0.49
        })
    });
    if let Some((id, g)) = candidate {
        if nav.consumed.is_some_and(|b| !g.pressed(b)) {
            nav.consumed = None;
        }
        let direction = choose(&mut nav.stick, g);
        let command = g.get_just_pressed().next().is_some()
            || direction.is_some()
            || c.screen == Screen::Play
                && !moved
                && (g.right_stick().length_squared() > 0.3
                    || g.left_stick().length_squared() > 0.49);
        if focused
            && !manual
            && (command || nav.active || c.screen == Screen::Play && nav.primary.is_some())
        {
            if command {
                nav.primary = Some(id);
                nav.active = true;
            }
            if c.pad == Some(id) {
                c.pad = None;
            }
            if typing(c).is_some() {
                nav.keyboard(g, direction, keys, names);
            } else if c.setup.browser.is_some()
                || matches!(c.screen, Screen::Menu | Screen::Paused | Screen::Finished)
            {
                nav.menu(c, g, direction, keys, mouse);
            } else if c.screen == Screen::Replay {
                for (btn, key) in [
                    (South, Space),
                    (East, Escape),
                    (North, Enter),
                    (West, Tab),
                    (LeftTrigger, BracketLeft),
                    (RightTrigger, BracketRight),
                    (DPadUp, ArrowUp),
                    (DPadDown, ArrowDown),
                    (DPadLeft, ArrowLeft),
                    (DPadRight, ArrowRight),
                ] {
                    if g.just_pressed(btn) {
                        keys.press(key);
                    }
                }
            } else {
                nav.play(c, g, keys, direction);
            }
        }
    }
    c.setup.nav = nav;
}

#[cfg(test)]
mod tests {
    use super::*;
    fn assert_accessible(c: &Client, label: &str) {
        let choices = targets(c);
        let mut open = vec![choices[0]];
        let mut processed = 0;
        while processed < open.len() {
            for dir in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
                let v = neighbor(&choices, open[processed], dir);
                if !open.contains(&v) {
                    open.push(v);
                }
            }
            processed += 1;
        }
        let blocked = choices
            .iter()
            .filter(|r| !open.contains(r))
            .map(|r| r.center())
            .collect::<Vec<_>>();
        assert!(blocked.is_empty(), "{label} unreachable {blocked:?}");
    }
    #[test]
    fn directional_paths_reach_each_setup_page_and_connection_screen() {
        let mut c = Client::launch(std::iter::empty()).unwrap();
        assert_accessible(&c, "closed");
        c.setup.open = true;
        for i in 0..6 {
            c.setup.tab = i;
            assert_accessible(&c, &format!("page {i}"));
        }
        c.setup.tab = 6;
        c.setup.mods.scan(&c.setup.preset);
        for i in 0..5 {
            c.setup
                .mods
                .apply(&mut c.setup.preset, setup::packages::Op::Filter(i));
            assert_accessible(&c, &format!("mods filter {i}"));
        }
        c.setup.tab = 2;
        for i in 0..6 {
            c.setup.rules.page = i;
            assert_accessible(&c, &format!("options {i}"));
        }
        c.setup.network.active = true;
        assert_accessible(&c, "connect");
    }
    #[test]
    fn profile_style_cards_are_reachable_from_each_category() {
        let file = std::env::temp_dir().join(format!("lt-focus-{}.json", std::process::id()));
        std::fs::write(&file, r#"{"primary":"Dew","players":{"Dew":"Rabbit"}}"#).unwrap();
        let mut c = Client::launch(std::iter::empty()).unwrap();
        c.setup.profiles = profiles::Profiles::open(file.clone());
        std::fs::remove_file(file).unwrap();
        c.setup.open = true;
        c.setup.tab = 3;
        assert_accessible(&c, "profile");
        c.setup
            .profiles
            .apply(&mut c.setup.preset.seats, profiles::Op::Style(0), false)
            .unwrap();
        for (j, group) in lichenthrope::cosmetics::COLLECTIONS.iter().enumerate() {
            c.setup
                .profiles
                .apply(&mut c.setup.preset.seats, profiles::Op::Category(j), false)
                .unwrap();
            assert_accessible(&c, group.name);
        }
    }
    #[test]
    fn held_stick_cannot_scroll_twice_before_release() {
        use bevy::input::gamepad::GamepadInput;
        let mut pad = Gamepad::default();
        let axis = GamepadInput::Axis(GamepadAxis::LeftStickY);
        let mut latch = false;
        pad.analog_mut().set(axis, -0.9);
        assert_eq!(choose(&mut latch, &pad), Some(Vec2::Y));
        for _ in 0..20 {
            assert_eq!(choose(&mut latch, &pad), None);
        }
        pad.analog_mut().set(axis, -0.1);
        assert_eq!(choose(&mut latch, &pad), None);
        pad.analog_mut().set(axis, -0.9);
        assert_eq!(choose(&mut latch, &pad), Some(Vec2::Y));
    }
    #[test]
    fn typing_is_an_explicit_edge_and_back_cancels() {
        let mut nav = Nav::default();
        let mut pad = Gamepad::default();
        let mut keys = ButtonInput::default();
        let mut events = Vec::new();
        pad.digital_mut().press(GamepadButton::South);
        nav.keyboard(&pad, Some(Vec2::Y), &mut keys, &mut events);
        assert_eq!(events[0].text.as_deref(), Some("a"));
        pad.digital_mut().clear();
        pad.digital_mut().press(GamepadButton::East);
        nav.keyboard(&pad, None, &mut keys, &mut events);
        assert!(keys.just_pressed(KeyCode::Escape));
    }

    #[test]
    fn inactive_controllers_never_claim_a_seat_and_a_real_click_beats_focus() {
        let mut world = World::new();
        let id = world.spawn(Gamepad::default()).id();
        let mut state = bevy_ecs::system::SystemState::<Query<(Entity, &Gamepad)>>::new(&mut world);
        let mut c = Client::launch(std::iter::empty()).unwrap();
        let mut keys = ButtonInput::default();
        let mut mouse = ButtonInput::default();
        let mut names = Vec::new();
        let mut step = |c: &mut Client, w: &mut World, mouse: &mut ButtonInput<MouseButton>| {
            route(
                c,
                &state.get(w).unwrap(),
                &mut keys,
                mouse,
                &mut names,
                false,
                true,
            );
        };
        step(&mut c, &mut world, &mut mouse);
        assert!(c.setup.nav.primary.is_none());
        assert!(!c.setup.split());
        world
            .get_mut::<Gamepad>(id)
            .unwrap()
            .digital_mut()
            .press(GamepadButton::DPadDown);
        step(&mut c, &mut world, &mut mouse);
        assert_eq!(c.setup.nav.primary, Some(id));
        assert!(c.setup.nav.active);
        c.cursor = Some(overlay::start().center());
        mouse.press(MouseButton::Left);
        step(&mut c, &mut world, &mut mouse);
        assert_eq!(c.cursor, Some(overlay::start().center()));
        assert!(mouse.just_pressed(MouseButton::Left));
        assert!(!c.setup.nav.active);
        assert!(c.setup.nav.primary.is_none());
    }

    #[test]
    fn gamepad_opens_types_and_confirms_a_map_filter() {
        let mut c = Client::launch(std::iter::empty()).unwrap();
        c.setup.open = true;
        c.setup.tab = 0;
        c.setup.select_mode(Mode::Campaign);
        c.setup.maps = (0..15)
            .map(|i| std::path::PathBuf::from(format!("Levels/Trial{i}.xml")))
            .collect();
        c.setup.maps.push("Levels/Ice.xml".into());
        assert_accessible(&c, "campaign maps");
        let mut nav = Nav::default();
        let mut pad = Gamepad::default();
        let mut keys = ButtonInput::default();
        let mut events = vec![];
        let mouse = ButtonInput::default();
        pad.digital_mut().press(GamepadButton::RightThumb);
        nav.menu(&mut c, &pad, None, &mut keys, &mut ButtonInput::default());
        assert!(setup::input(&mut c, &keys, &mouse, 0., &Time::default()));
        assert_eq!(typing(&c), Some(""));
        for b in [GamepadButton::South, GamepadButton::Start] {
            pad.digital_mut().clear();
            pad.digital_mut().press(b);
            nav.keyboard(&pad, Some(Vec2::Y), &mut keys, &mut events);
            assert!(c.setup.edit(&mut events));
            events.clear();
        }
        assert_eq!(typing(&c), None);
        assert_eq!(c.setup.results(), 15);
        assert_accessible(&c, "filtered maps");
        c.setup.page = 1;
        assert_accessible(&c, "filtered last page");
    }
}
