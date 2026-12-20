//! Presentation only. Pointer sampling and camera motion stop at an integer Input.
use bevy::{
    input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll},
    prelude::*,
    window::{CursorGrabMode, CursorOptions},
};
use lichenthrope::{
    Timeline,
    model::{
        Action, Actor, Arena, Commands as Frame, Gear, HZ, Id, Input, M, Race, State as Snapshot,
        Team, V,
    },
    modes::{self, Mode},
    net::{Link, Party},
};
use std::path::PathBuf;
#[path = "client/art.rs"]
mod art;
#[path = "client/browser.rs"]
mod browser;
#[path = "client/characters.rs"]
mod characters;
#[path = "client/editor.rs"]
mod editor;
#[path = "client/graphics.rs"]
mod graphics;
#[path = "client/items.rs"]
mod items;
#[path = "client/loading.rs"]
mod loading;
#[path = "client/navigation.rs"]
mod navigation;
#[path = "client/network.rs"]
mod network;
#[path = "client/objectives.rs"]
mod objectives;
#[path = "client/overlay.rs"]
mod overlay;
#[path = "client/profiles.rs"]
mod profiles;
#[path = "client/rules.rs"]
mod rules;
#[path = "client/scene.rs"]
mod scene;
#[path = "client/scoreboard.rs"]
mod scoreboard;
#[path = "client/setup.rs"]
mod setup;
#[path = "client/sound.rs"]
mod sound;
#[path = "client/story.rs"]
mod story;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Screen {
    Menu,
    Play,
    Paused,
    Replay,
    Finished,
}

enum Match {
    Local(Box<Timeline>),
    Peer(Box<Link>),
}
#[derive(Resource)]
struct Client {
    session: Match,
    loading: Option<loading::Import>,
    screen: Screen,
    board: scoreboard::Board,
    setup: setup::Setup,
    home: Arena,
    campaign: Option<(PathBuf, usize, usize)>,
    save: String,

    selected: usize,
    actor: Id,
    orbit: f32,
    pitch: f32,
    range: f32,
    cursor: Option<Vec2>,
    paused: bool,
    catchup: u128,
    notice: String,
    message_until: f64,
    screenshot: Option<String>,
    thumbnail: Option<browser::Capture>,
    buffered: [Option<Action>; 2],
    replay_speed: usize,
    draft: Option<editor::Draft>,
    shop: ShopInput,
    revision: u32,

    partner: Option<Id>,
    pad: Option<Entity>,
    partner_yaw: f32,
    partner_pitch: f32,
}

fn world(v: V) -> Vec3 {
    Vec3::new(v.x as f32, v.y as f32, v.z as f32) / (M as f32)
}

impl Client {
    fn timeline(&self) -> &Timeline {
        match &self.session {
            Match::Local(t) => t,
            Match::Peer(p) => p.timeline(),
        }
    }
    fn shop_enabled(&self) -> bool {
        self.screen == Screen::Play
            && self.state().rules.progression
            && matches!(
                self.state().mode,
                Mode::Campaign | Mode::Arena | Mode::Survival
            )
    }
    fn state(&self) -> &Snapshot {
        self.timeline().state()
    }
    fn toggle_local_seat(&mut self) -> Result<String, String> {
        let Match::Local(t) = &mut self.session else {
            return Err("Reopen the lobby to change online seats".into());
        };
        let message = if self.partner.is_some() {
            t.assign_humans(&[self.actor])?;
            self.pad = None;
            "Player two handed control to the bot".to_owned()
        } else {
            let team = t.state().actors[&self.actor].team;
            let next = t
                .state()
                .actors
                .iter()
                .filter(|(id, a)| a.bot && t.playable(**id))
                .min_by_key(|(id, a)| (a.team != team, **id))
                .map(|(&id, _)| id)
                .or_else(|| t.free_story_seat())
                .ok_or("No open player or bot slot")?;
            t.assign_humans(&[self.actor, next])?;
            format!("Player two joined in slot {next}")
        };
        self.reset_view();
        Ok(message)
    }
    fn reset_view(&mut self) {
        if matches!(self.session, Match::Local(_)) {
            self.partner = self
                .state()
                .actors
                .iter()
                .find_map(|(&id, a)| (!a.bot && id != 1).then_some(id));
            if self.screen == Screen::Replay {
                self.partner = None;
            }
        }
        if let Some(a) = self.partner.and_then(|id| self.state().actors.get(&id)) {
            let facing = world(a.facing);
            self.partner_yaw = facing.x.atan2(-facing.z);
            self.partner_pitch = 0.29;
        }
        let Some(a) = self.state().actors.get(&self.actor) else {
            return;
        };
        let dir = world(a.facing);
        self.orbit = dir.x.atan2(-dir.z);
        self.pitch = 0.29;
        self.catchup = 0;
        self.buffered = [None; 2];
        self.replay_speed = 2;
        self.shop = ShopInput::default();
        self.revision += 1;
        profiles::bind(self);
    }
    fn build_match(&self, mode: Mode) -> Result<Snapshot, String> {
        let p = &self.setup.preset;
        if p.seats.iter().filter(|s| s.human).count() > 2 {
            return Err("Local play supports two human slots".into());
        }
        self.build_roster(mode, p)
    }
    fn build_roster(
        &self,
        mode: Mode,
        p: &lichenthrope::lobby::Preset,
    ) -> Result<Snapshot, String> {
        let split = p.seats.iter().skip(1).any(|s| s.human);
        let s = if mode == Mode::Campaign
            && p.map.is_none()
            && p.story.is_none()
            && let Some((path, start, count)) = self
                .campaign
                .as_ref()
                .map(|(path, start, count)| (path, *start, *count))
                .or_else(|| setup::stock_campaign().map(|path| (path, 0, 0)))
        {
            p.campaign(path, start, count)?
        } else {
            if split && mode == Mode::Sandbox {
                return Err("Choose another mode or disable split".into());
            }
            p.build(self.home.clone())?
        };
        Ok(s)
    }
    fn start(&mut self, mode: Mode) -> Result<(), String> {
        let s = self.build_match(mode)?;
        self.play(s);
        Ok(())
    }
    fn play(&mut self, s: Snapshot) {
        self.actor = 1;
        self.session = Match::Local(Box::new(self.setup.profiles.begin(
            s,
            &self.setup.preset.seats,
            None,
        )));
        self.screen = Screen::Play;
        self.reset_view();
    }
    fn launch(mut args: impl Iterator<Item = String>) -> Result<Self, String> {
        let mut setup = setup::Setup::default();
        let mut preset_file = None;
        let mut map = None;
        let (mut seed, mut delay) = (None, 2);
        let (mut party_file, mut node, mut resume) = (None, None, false);
        let (mut host, mut peer, mut bind) = (false, None, None);
        let (mut save, mut rules, mut replay, mut screenshot) =
            ("lichenthrope.ltln".to_string(), None, false, None);
        let mut mode = None;
        let (mut split_host, mut split_guest) = (false, false);
        let mut couch = false;
        let mut browse = false;
        let mut at = None;
        let (mut manifest, mut start, mut count) = (None, 0usize, 0usize);
        while let Some(arg) = args.next() {
            let mut val = || {
                args.next()
                    .ok_or_else(|| format!("Missing value for {arg}"))
            };
            match arg.as_str() {
                "--manifest"|"--campaign"=>manifest=Some(PathBuf::from(val()?)),
                "--chapter"=>start=val()?.parse().map_err(|_|"Invalid first chapter")?,
                "--chapters"=>count=val()?.parse().map_err(|_|"Invalid chapter count")?,
                "--map"=>map=Some(val()?),
                "--preset"=>preset_file=Some(val()?),
                "--setup"=>setup.open=true,
                "--saves"=>browse=true,
                "--rules"=>rules=Some(val()?),
                "--seed"=>seed=Some(val()?.parse().map_err(|_|"Invalid seed")?),
                "--delay"=>delay=val()?.parse().map_err(|_|"Invalid delay")?,
                "--split"=>couch=true,
                "--split-host"=>split_host=true,
                "--split-guest"=>split_guest=true,
                "--party"=>party_file=Some(val()?),
                "--node"=>node=Some(val()?.parse::<usize>().map_err(|_|"Invalid machine index")?),
                "--resume"=>{resume=true;save=val()?;},
                "--host"=>host=true,
                "--bind"=>bind=Some(val()?),
                "--peer"=>peer=Some(val()?),
                "--save"=>save=val()?,
                "--screenshot"=>screenshot=Some(val()?),
                "--at"=>at=Some(val()?.parse::<u64>().map_err(|_|"Invalid replay tick")?),
                "--replay"=>{replay=true;save=val()?;},
                "--mode"=>{
                    let name=val()?;
                    mode=Some(modes::ALL.into_iter().find(|m| format!("{m:?}").eq_ignore_ascii_case(&name) || m.label().eq_ignore_ascii_case(&name))
                        .ok_or_else(||format!("Unknown mode {name}. Options: {:?}",modes::ALL))?);
                }
                _=>return Err("Usage: lichenthrope-prototype [--mode Survival] [--split] [--setup] [--saves] [--preset path.json] [--map level.xml] [--manifest mod.xml --chapter 0 --chapters 2] [--seed 7] [--rules mod.json] [--save game.ltln | --replay game.ltln [--at TICK] | --resume game.ltln] [--party file.json --node N] [--bind IP:PORT --peer IP:PORT [--host] [--delay 2] [--split-host] [--split-guest]]".into()),
            }
        }
        if at.is_some() && !replay {
            return Err("--at requires --replay".into());
        }
        if manifest.is_some() {
            if mode.is_some_and(|m| m != Mode::Campaign) {
                return Err("Manifest requires Campaign".into());
            }
            mode = Some(Mode::Campaign);
        }
        if let Some(path) = &preset_file {
            setup.preset = lichenthrope::lobby::Preset::load(path)?;
        }
        if let Some(m) = mode {
            setup.select_mode(m);
        }
        if manifest.is_some() {
            setup.preset.story = None;
            setup.preset.map = None;
        }
        if let Some(file) = map {
            setup.preset.map = Some(file);
        }
        if let Some(file) = rules {
            setup.preset.rules = Some(file);
        }
        if let Some(seed) = seed {
            setup.preset.seed = seed;
        }
        let net = bind.is_some() || peer.is_some() || host || party_file.is_some();
        if party_file.is_some() != node.is_some() {
            return Err("Use --party and --node together".into());
        }
        if replay && (net || resume) {
            return Err("Watch replays offline".into());
        }
        if browse && (net || replay || resume) {
            return Err("Use --saves from a local menu with --save to choose the folder".into());
        }
        if !cfg!(test) {
            setup.load_profiles(!net && preset_file.is_none() && !replay && !resume);
        }
        if !net && (split_host || split_guest) {
            return Err("--split-host/--split-guest require network play".into());
        }
        if couch && !net {
            setup.set_split(true);
        }
        if setup.open {
            setup.maps();
        }
        let selected = modes::ALL
            .iter()
            .position(|&m| m == setup.preset.mode)
            .unwrap_or_default();
        #[cfg(not(test))]
        let home = lichenthrope::scenery::default_arena()?;
        // Tests exercise the input and replay paths without retail asset dependencies.
        #[cfg(test)]
        let home = Arena::training();
        let s = Snapshot::new(Mode::Deathmatch, setup.preset.seed, home.clone());
        let mut c = Self {
            session: Match::Local(Box::new(Timeline::new(s))),
            loading: None,
            screen: Screen::Menu,
            board: scoreboard::Board::default(),
            setup,
            home,
            campaign: manifest.map(|path| (path, start, count)),
            save,
            selected,
            actor: 1,
            orbit: 0.,
            pitch: 0.3,
            range: 5.2,
            cursor: None,
            paused: false,
            catchup: 0,
            notice: String::new(),
            message_until: 0.,
            screenshot,
            thumbnail: None,
            buffered: [None; 2],
            replay_speed: 2,
            draft: None,
            shop: ShopInput::default(),
            revision: 1,
            partner: None,
            pad: None,
            partner_yaw: 0.,
            partner_pitch: 0.29,
        };
        if net {
            let resumed = if resume {
                Some(Timeline::load(&c.save)?)
            } else {
                None
            };
            let mode = resumed
                .as_ref()
                .map_or(c.setup.preset.mode, |t| t.state().mode);
            let (party, index) = if let Some(file) = party_file {
                if host || bind.is_some() || peer.is_some() || split_host || split_guest || couch {
                    return Err("Party files specify addresses and seats".into());
                }
                (Party::read(&file)?, node.unwrap())
            } else {
                let campaign = mode == Mode::Campaign;
                Party::pair(
                    bind.ok_or("--bind required")?,
                    peer.ok_or("--peer required")?,
                    host,
                    if couch || split_host {
                        vec![1, 2]
                    } else {
                        vec![1]
                    },
                    if campaign {
                        let first = if couch || split_host { 3 } else { 2 };
                        if couch || split_guest {
                            vec![first, first + 1]
                        } else {
                            vec![first]
                        }
                    } else if couch || split_guest {
                        vec![3, 4]
                    } else {
                        vec![3]
                    },
                )
            };
            let seats = &party.0.get(index).ok_or("Unknown machine index")?.seats;
            if party.0.iter().any(|m| m.seats.len() > 2) {
                return Err("Client supports two local players per machine".into());
            }
            c.actor = seats[0];
            c.partner = seats.get(1).copied();
            let link = if let Some(t) = resumed {
                Link::resume(party, index, t, delay)?
            } else {
                let s = if mode == Mode::Campaign {
                    let last = party
                        .0
                        .iter()
                        .flat_map(|m| m.seats.iter())
                        .max()
                        .copied()
                        .ok_or("No campaign seats")?;
                    if last > 32 {
                        return Err("Campaign supports up to 32 seats".into());
                    }
                    if preset_file.is_none() {
                        c.setup
                            .preset
                            .seats
                            .resize(last as usize, Default::default());
                    }
                    for id in party.0.iter().flat_map(|m| m.seats.iter()) {
                        let index = id.checked_sub(1).ok_or("Bad seat")? as usize;
                        c.setup
                            .preset
                            .seats
                            .get_mut(index)
                            .ok_or("Missing campaign seat")?
                            .human = true;
                    }
                    c.build_roster(mode, &c.setup.preset)?
                } else {
                    if mode == Mode::Sandbox {
                        return Err("Sandbox is solo".into());
                    }
                    let p = &mut c.setup.preset;
                    let last = *party.0.iter().flat_map(|m| &m.seats).max().unwrap() as usize;
                    if preset_file.is_none() {
                        if mode == Mode::Survival {
                            p.seats = lichenthrope::lobby::Preset::default().seats
                        }
                        while p.seats.len() < last {
                            let team = 1 + (p.seats.len() % 2) as u16;
                            p.seats.push(lichenthrope::lobby::Seat {
                                team,
                                ..Default::default()
                            });
                        }
                        if mode == Mode::Survival {
                            for seat in &mut p.seats {
                                seat.team = 1;
                            }
                        }
                    }
                    for id in party.0.iter().flat_map(|m| &m.seats) {
                        p.seats
                            .get_mut(*id as usize - 1)
                            .ok_or_else(|| format!("Missing preset seat {id}"))?
                            .human = true;
                    }
                    p.build(c.home.clone())?
                };
                let mut s = s;
                s.rules.host = party.0.first().and_then(|m| m.seats.first()).copied();
                let t = Timeline::with_seats(s, &c.setup.preset.seats);
                Link::resume(party, index, t, delay)?
            };
            c.session = Match::Peer(Box::new(link));
            c.screen = Screen::Play;
            c.reset_view();
        } else if replay || resume {
            c.load(replay)?;
            if let Some(tick) = at
                && let Match::Local(t) = &mut c.session
            {
                t.seek(tick)?;
                c.paused = true;
                c.reset_view();
            }
        } else if browse {
            c.setup.browser = Some(browser::Browser::open(&c.save));
        } else if !c.setup.open && (mode.is_some() || preset_file.is_some()) {
            c.start(c.setup.preset.mode)?;
        }
        Ok(c)
    }
    fn load(&mut self, replay: bool) -> Result<(), String> {
        let mut t = Timeline::load(&self.save)?;
        if replay {
            t.seek(0)?;
        } else if !can_control(t.state()) {
            return Err("Watch this recording in Replay".into());
        }
        self.actor = if t.state().actors.contains_key(&1) {
            1
        } else {
            t.state().actors.keys().next().copied().unwrap_or(1)
        };
        self.session = Match::Local(Box::new(t));
        self.screen = if replay { Screen::Replay } else { Screen::Play };
        self.paused = false;
        self.reset_view();
        Ok(())
    }
    fn notify(&mut self, text: impl Into<String>, time: &Time) {
        self.notice = text.into();
        self.message_until = time.elapsed_secs_f64() + 4.;
    }
    fn seek(&mut self, tick: u64, time: &Time) {
        if let Match::Local(t) = &mut self.session
            && let Err(e) = t.seek(tick.min(t.end()))
        {
            self.paused = true;
            self.notify(e, time);
        }
    }
}

const RATES: [&str; 5] = ["0.25×", "0.5×", "1×", "2×", "4×"];

fn branch_path(path: &str, tick: u64) -> String {
    let name = format!(
        "{}.branch-{tick}",
        path.strip_suffix(".ltln").unwrap_or(path)
    );
    for i in 1u64.. {
        let p = if i == 1 {
            format!("{name}.ltln")
        } else {
            format!("{name}-{i}.ltln")
        };
        if !std::path::Path::new(&p).exists() {
            return p;
        }
    }
    unreachable!()
}

fn can_control(s: &Snapshot) -> bool {
    s.actors.get(&1).is_some_and(|a| !a.bot) && s.actors.values().filter(|a| !a.bot).count() <= 2
}

fn main() -> Result<(), String> {
    let client = Client::launch(std::env::args().skip(1))?;
    let visible = client.screenshot.is_none();
    let mut app = App::new();
    graphics::prepare(&mut app);
    app.insert_resource(client)
        .add_plugins(
            DefaultPlugins
                .set(bevy::render::RenderPlugin {
                    // A hidden, fixed-frame capture may outrun compilation of the
                    // Solari pipelines and return only the UI and clear color.
                    synchronous_pipeline_compilation: !visible,
                    ..default()
                })
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Lichenthrope".into(),
                        resolution: (1280, 720).into(),
                        visible,
                        focused: visible,
                        ..default()
                    }),
                    ..default()
                }),
        )
        .add_plugins(sound::Sounds)
        .add_systems(Startup, (art::setup, overlay::style))
        .add_systems(
            Update,
            (
                drive,
                (
                    (art::paint, scene::lighting, art::clip, objectives::paint).chain(),
                    overlay::draw,
                    editor::preview,
                    scene::tide,
                ),
                browser::previews,
                browser::capture,
                capture,
            )
                .chain(),
        );
    graphics::install(&mut app);
    if app.run().is_error() {
        return Err("Client exited with an error".into());
    }
    Ok(())
}

fn capture(
    client: Res<Client>,
    mut commands: Commands,
    mut frame: Local<u16>,
    mut exit: MessageWriter<AppExit>,
) {
    if let Some(path) = &client.screenshot {
        *frame += 1;
        if *frame == 230 {
            use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured, save_to_disk};
            let path = PathBuf::from(path);
            let mut save = save_to_disk(path.clone());
            // GPU readback can take many update frames, particularly during
            // shader compilation. Exit only after the observer has run.
            commands.spawn(Screenshot::primary_window()).observe(
                move |shot: On<ScreenshotCaptured>, mut done: MessageWriter<AppExit>| {
                    save(shot);
                    if path.metadata().is_ok_and(|m| m.is_file() && m.len() > 0) {
                        done.write(AppExit::Success);
                    } else {
                        error!("Unable to write {}", path.display());
                        done.write(AppExit::error());
                    }
                },
            );
        }
        if *frame > 1200 {
            error!("Timed out waiting for screenshot readback");
            exit.write(AppExit::error());
        }
    }
}

fn controls(keys: &ButtonInput<KeyCode>, mouse: &ButtonInput<MouseButton>, orbit: f32) -> Input {
    use KeyCode::*;
    let axis = |a, b| (keys.pressed(a) as i8 - keys.pressed(b) as i8) as f32;
    let forward = Vec2::new(orbit.sin(), -orbit.cos());
    let stride =
        (forward * axis(KeyW, KeyS) + forward.perp() * axis(KeyD, KeyA)).normalize_or_zero();
    let action = if keys.pressed(Space) {
        Action::Jump
    } else if keys.pressed(KeyE) {
        Action::Interact
    } else if keys.pressed(KeyF) {
        Action::Throw
    } else if keys.pressed(KeyQ) {
        Action::Grab
    } else if keys.pressed(ShiftLeft) {
        Action::Dodge
    } else if mouse.pressed(MouseButton::Right) {
        Action::Guard
    } else if mouse.pressed(MouseButton::Left) {
        Action::Strike
    } else if keys.pressed(ControlLeft) {
        Action::Crouch
    } else {
        Action::Idle
    };
    let axis = |v: f32| (v * 127.).round() as i8;
    Input {
        x: axis(stride.x),
        z: axis(stride.y),
        aim_x: axis(forward.x),
        aim_z: axis(forward.y),
        action,
    }
}

fn gamepad_input(g: &Gamepad, yaw: &mut f32, pitch: &mut f32, dt: f32) -> Input {
    use GamepadButton::*;
    let adjust = |v: Vec2| {
        if v.length() < 0.19 {
            Vec2::ZERO
        } else {
            v.clamp_length_max(1.)
        }
    };
    let look = adjust(g.right_stick());
    *yaw += look.x * dt * 3.5;
    *pitch = (*pitch - look.y * dt * 2.4).clamp(-0.12, 1.2);
    let forward = Vec2::new(yaw.sin(), -yaw.cos());
    let axis = |v: f32| (127. * v).round() as i8;
    let stick = adjust(g.left_stick());
    let stride = forward * stick.y + forward.perp() * stick.x;
    let action = if g.pressed(South) {
        Action::Jump
    } else if g.pressed(East) {
        Action::Dodge
    } else if g.pressed(West) {
        Action::Interact
    } else if g.pressed(North) {
        Action::Grab
    } else if g.pressed(RightTrigger) {
        Action::Throw
    } else if g.pressed(LeftTrigger) {
        Action::Crouch
    } else if g.pressed(LeftTrigger2) {
        Action::Guard
    } else if g.pressed(RightTrigger2) {
        Action::Strike
    } else {
        Action::Idle
    };
    Input {
        x: axis(stride.x),
        z: axis(stride.y),
        aim_x: axis(forward.x),
        aim_z: axis(forward.y),
        action,
    }
}

#[path = "client/store.rs"]
mod store;
use store::ShopInput;

#[allow(clippy::too_many_arguments)]
fn drive(
    mut client: ResMut<Client>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut names: MessageReader<bevy::input::keyboard::KeyboardInput>,
    motion: Res<AccumulatedMouseMotion>,
    scroll: Res<AccumulatedMouseScroll>,
    time: Res<Time>,
    mut window: Single<(&Window, &mut CursorOptions)>,
    pads: Query<(Entity, &Gamepad)>,
    mut ui: ResMut<UiScale>,
    mut exit: MessageWriter<AppExit>,
) {
    use KeyCode::*;
    let c = &mut *client;
    let (w, opts) = &mut *window;
    ui.0 = (w.width() / 1280.).min(w.height() / 720.).max(0.1);
    c.cursor = w.cursor_position().map(|p| p / ui.0);
    let mut keys = (*keys).clone();
    let mut mouse = (*mouse).clone();
    let mut names: Vec<_> = names.read().cloned().collect();
    navigation::route(
        c,
        &pads,
        &mut keys,
        &mut mouse,
        &mut names,
        motion.delta != Vec2::ZERO || scroll.delta.y != 0.,
        w.focused,
    );
    if c.loading.is_some() {
        if keys.just_pressed(Escape) {
            c.loading = None;
        } else if let Err(e) = loading::poll(c) {
            c.notify(e, &time);
        }
        return;
    }
    let online = matches!(c.session, Match::Peer(_));
    let last_page = if keys.pressed(Tab) {
        scoreboard::last_page(c.state(), c.partner.is_some())
    } else {
        0
    };
    c.board.input(
        c.screen,
        w.focused && c.draft.is_none() && c.setup.browser.is_none(),
        &keys,
        scroll.delta.y,
        last_page,
    );
    let browsing =
        c.shop_enabled() && (c.state().progression.until.is_some() || keys.pressed(KeyB));
    let capture = !browsing && c.screen == Screen::Play && w.focused && c.screenshot.is_none();
    let grab = if capture {
        CursorGrabMode::Locked
    } else {
        CursorGrabMode::None
    };
    if opts.grab_mode != grab {
        opts.grab_mode = grab;
        opts.visible = !capture;
    }
    let press = |key| keys.just_pressed(key);
    let click = mouse.just_pressed(MouseButton::Left);
    if press(F5)
        && let Match::Peer(link) = &c.session
    {
        let msg = link
            .save_confirmed(&c.save)
            .map(|_| format!("Saved confirmed replay   /   {}", c.save))
            .unwrap_or_else(|e| e);
        c.notify(msg, &time);
    }
    if online && press(F10) && c.setup.network.from_menu {
        if let Err(message) = network::recover(c) {
            c.notify(message, &time);
        }
        return;
    }
    if online && press(Escape) {
        if c.setup.network.from_menu {
            network::leave(c);
        } else {
            exit.write(AppExit::Success);
        }
        return;
    }
    if online
        && c.partner.is_some()
        && let Some((entity, _)) = pads.iter().find(|(id, pad)| {
            Some(*id) != c.setup.nav.primary && pad.just_pressed(GamepadButton::Start)
        })
    {
        c.pad = Some(entity);
    }
    if !online {
        let menu_scroll = if press(PageDown) {
            -1.
        } else if press(PageUp) {
            1.
        } else {
            scroll.delta.y
        };
        if c.screen == Screen::Menu && c.setup.searching() {
            if click || mouse.just_pressed(MouseButton::Right) {
                c.setup.finish_search();
            } else {
                c.setup.edit(&mut names);
                return;
            }
        }
        if c.screen == Screen::Menu && network::input(c, &keys, &mouse, menu_scroll, &mut names) {
            return;
        }
        if editor::input(c, &keys, &mouse, motion.delta, scroll.delta.y, &time) {
            return;
        }
        if !c.board.visible(c.screen) && browser::input(c, &keys, click, scroll.delta.y, &mut names)
        {
            return;
        }
        if c.screen == Screen::Menu {
            if c.setup.rules.typing.is_some() {
                match c.setup.rules.type_name(&c.setup.preset, &names) {
                    Err(e) | Ok(Some(e)) => c.notify(e, &time),
                    _ => {}
                }
                return;
            }
            if c.setup.profiles.editing.is_some() {
                if let Err(e) = c
                    .setup
                    .profiles
                    .type_name(&names, &mut c.setup.preset.seats)
                {
                    c.notify(e, &time)
                }
                return;
            }
            if c.setup.edit(&mut names) || setup::input(c, &keys, &mouse, menu_scroll, &time) {
                return;
            }
        } else {
            names.clear();
        }
        if press(KeyP)
            && w.focused
            && matches!(c.screen, Screen::Play | Screen::Paused)
            && c.draft.is_none()
            && c.setup.browser.is_none()
            && !browsing
        {
            let message = c.toggle_local_seat().unwrap_or_else(|e| e);
            c.notify(message, &time);
            return;
        }
        if press(F5) && c.screen != Screen::Menu {
            let path = if c.screen == Screen::Replay {
                branch_path(&c.save, c.state().tick)
            } else {
                c.save.clone()
            };
            let msg = browser::save(c, &path)
                .map(|_| format!("Saved   /   {path}"))
                .unwrap_or_else(|e| e);
            c.notify(msg, &time);
            return;
        }
        if press(F9) {
            if let Err(err) = c.load(false) {
                c.notify(err, &time);
            }
            return;
        }
        if press(KeyR) && c.screen != Screen::Replay {
            if c.screen == Screen::Menu {
                if let Err(err) = c.load(true) {
                    c.notify(err, &time);
                }
            } else {
                c.screen = Screen::Replay;
                c.paused = false;
                c.seek(0, &time);
                c.reset_view();
            }
            return;
        }
        if press(Escape) {
            match c.screen {
                Screen::Menu => {
                    exit.write(AppExit::Success);
                }
                Screen::Play => c.screen = Screen::Paused,
                Screen::Paused => c.screen = Screen::Play,
                Screen::Replay | Screen::Finished => {
                    c.screen = Screen::Menu;
                    c.revision += 1;
                }
            }
            return;
        }
        if c.screen == Screen::Menu {
            if press(KeyP)
                || (click && overlay::couch().contains(c.cursor.unwrap_or(Vec2::NEG_ONE)))
            {
                c.setup.set_split(!c.setup.split());
            }
            let n = modes::ALL.len();
            if press(ArrowDown) || press(KeyS) {
                c.selected = (c.selected + 2) % n;
            }
            if press(ArrowUp) || press(KeyW) {
                c.selected = (c.selected + n - 2) % n;
            }
            if press(ArrowRight) || press(KeyD) {
                c.selected = (c.selected + 1) % n;
            }
            if press(ArrowLeft) || press(KeyA) {
                c.selected = (c.selected + n - 1) % n;
            }
            if click {
                for i in 0..n {
                    if overlay::card(i).contains(c.cursor.unwrap_or(Vec2::NEG_ONE)) {
                        c.selected = i;
                    }
                }
            }
            c.setup.select_mode(modes::ALL[c.selected]);
            let begin = press(Enter)
                || press(Space)
                || (click && overlay::start().contains(c.cursor.unwrap_or(Vec2::NEG_ONE)));
            if begin {
                match loading::begin(c, &c.setup.preset, None) {
                    Ok(Some(import)) => c.loading = Some(import),
                    Ok(None) => {
                        if let Err(err) = c.start(modes::ALL[c.selected]) {
                            c.notify(err, &time);
                        }
                    }
                    Err(e) => c.notify(e, &time),
                }
            }
            return;
        }
        if c.screen == Screen::Paused || c.screen == Screen::Finished {
            if press(KeyM) {
                c.screen = Screen::Menu;
                c.revision += 1;
            }
            if press(Enter) && c.screen == Screen::Paused {
                c.screen = Screen::Play;
            }
            return;
        }
        if c.screen == Screen::Play && !w.focused && c.screenshot.is_none() {
            c.screen = Screen::Paused;
            return;
        }
    }
    if capture || (c.screen == Screen::Replay && mouse.pressed(MouseButton::Right)) {
        c.orbit += motion.delta.x * 0.003;
        c.pitch = (c.pitch + motion.delta.y * 0.002).clamp(-0.12, 1.2);
    }
    if !browsing && !c.board.visible(c.screen) {
        c.range = (c.range - scroll.delta.y * 0.3).clamp(2.2, 12.);
    }
    let tick = c.state().tick;
    if c.screen == Screen::Replay {
        if press(Enter) {
            if !can_control(c.state()) {
                c.notify(
                    "Take over needs one or two human players in this recording",
                    &time,
                );
                return;
            }
            c.save = branch_path(&c.save, tick);
            c.notify(format!("New branch   /   F5 to save {}", c.save), &time);
            c.actor = 1;
            c.screen = Screen::Play;
            c.reset_view();
            return;
        }
        if press(Space) {
            c.paused = !c.paused;
        }
        if press(ArrowUp) {
            c.replay_speed = (c.replay_speed + 1).min(RATES.len() - 1);
        } else if press(ArrowDown) {
            c.replay_speed = c.replay_speed.saturating_sub(1);
        }
        if press(Tab)
            && c.partner.is_none()
            && let Some((&id, _)) = c
                .state()
                .actors
                .iter()
                .find(|(id, _)| **id > c.actor)
                .or_else(|| c.state().actors.first_key_value())
        {
            c.actor = id;
        }
        let end = c.timeline().end();
        let span = if keys.pressed(ShiftLeft) {
            1
        } else {
            5 * HZ as u64
        };
        let cues = c.timeline().record().cues();
        let next = if press(BracketLeft) {
            Some(cues.range(..tick).next_back().map_or(0, |(&at, _)| at))
        } else if press(BracketRight) {
            Some(cues.range((tick + 1)..).next().map_or(end, |(&at, _)| at))
        } else if press(ArrowLeft) {
            Some(tick.saturating_sub(span))
        } else if press(ArrowRight) {
            Some(tick.saturating_add(span).min(end))
        } else if press(Home) {
            Some(0)
        } else if press(End) {
            Some(end)
        } else if mouse.pressed(MouseButton::Left) {
            c.cursor.filter(|&p| overlay::scrub().contains(p)).map(|p| {
                (((p.x - overlay::scrub().min.x) / overlay::scrub().width()) * end as f32) as u64
            })
        } else {
            None
        };
        if let Some(t) = next {
            c.seek(t, &time);
            c.paused = true;
        }
        if c.paused {
            return;
        }
    }
    if c.partner.is_some() && c.pad.is_none_or(|id| !pads.contains(id)) {
        // A connected device alone never counts as a join.
        c.pad = pads
            .iter()
            .find(|(id, g)| {
                Some(*id) != c.setup.nav.primary
                    && (g.left_stick().length() > 0.55 || g.get_just_pressed().next().is_some())
            })
            .map(|(id, _)| id);
    }
    let pad = c
        .pad
        .and_then(|id| pads.get(id).ok())
        .filter(|(id, _)| w.focused && c.partner.is_some() && c.setup.nav.primary != Some(*id))
        .map(|(_, pad)| pad);
    if c.screen == Screen::Play && w.focused {
        let mut shop = std::mem::take(&mut c.shop);
        shop.sample(c.state(), [Some(c.actor), c.partner], &keys, pad);
        shop.pointer(
            c,
            w.height() / ui.0,
            scroll.delta.y,
            click,
            motion.delta != Vec2::ZERO,
        );
        c.shop = shop;
    } else {
        c.shop = ShopInput::default();
    }
    let mut second = pad
        .map(|pad| {
            gamepad_input(
                pad,
                &mut c.partner_yaw,
                &mut c.partner_pitch,
                time.delta_secs(),
            )
        })
        .unwrap_or_default();
    let mut input = if w.focused
        && c.setup.nav.active
        && let Some((_, g)) = c.setup.nav.primary.and_then(|id| pads.get(id).ok())
    {
        let mut cmd = gamepad_input(g, &mut c.orbit, &mut c.pitch, time.delta_secs());
        c.setup.nav.filter(&mut cmd);
        cmd
    } else if w.focused {
        controls(&keys, &mouse, c.orbit)
    } else {
        Input::default()
    };
    // A held jump must not mask an airborne strike or catch.
    if input.action == Action::Jump
        && c.state().actors.get(&c.actor).is_some_and(|a| !a.grounded)
        && (mouse.pressed(MouseButton::Left)
            || c.setup.nav.active
                && c.setup
                    .nav
                    .primary
                    .and_then(|id| pads.get(id).ok())
                    .is_some_and(|(_, g)| g.pressed(GamepadButton::RightTrigger2)))
    {
        input.action = Action::Strike;
    }
    if second.action == Action::Jump
        && c.partner
            .and_then(|id| c.state().actors.get(&id))
            .is_some_and(|a| !a.grounded)
        && pad.is_some_and(|p| p.pressed(GamepadButton::RightTrigger2))
    {
        second.action = Action::Strike;
    }
    // Convert elapsed nanoseconds into a whole number of simulation ticks.
    let rate = if c.screen == Screen::Replay {
        c.replay_speed
    } else {
        2
    };
    c.catchup += time.delta().as_nanos() * (HZ as u128 / 4) * (1_u128 << rate);
    let count = (c.catchup / 1_000_000_000) as u64;
    c.catchup %= 1_000_000_000;
    if c.screen == Screen::Replay {
        c.seek(tick + count, &time);
        if c.state().tick == c.timeline().end() {
            c.paused = true;
        }
        return;
    }
    if count == 0 {
        for (slot, cmd) in [input, second].iter().enumerate() {
            if cmd.action != Action::Idle {
                c.buffered[slot] = Some(cmd.action);
            }
        }
    }
    for _ in 0..count {
        let mut input = input;
        if let Some(a) = c.buffered[0] {
            input.action = a;
        }
        c.shop.apply(0, &mut input);
        let mut commands = Frame::from([(c.actor, input)]);
        if let Some(id) = c.partner {
            let mut second = second;
            if let Some(a) = c.buffered[1] {
                second.action = a;
            }
            c.shop.apply(1, &mut second);
            commands.insert(id, second);
        }
        let before = c.state().tick;
        match &mut c.session {
            Match::Peer(link) => {
                if let Err(e) = link.update_frame(commands) {
                    c.notify(e, &time);
                    break;
                }
            }
            Match::Local(t) => {
                t.step(commands);
                if t.state().game.winner.is_some() {
                    c.screen = Screen::Finished;
                    break;
                }
            }
        }
        if c.state().tick > before {
            c.buffered = [None; 2];
            c.shop.committed();
        }
    }
    profiles::settle(c, &time);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn client(args: &[&str]) -> Client {
        Client::launch(args.iter().map(|s| s.to_string())).unwrap()
    }

    #[test]
    fn simulate_each_mode_through_picker() {
        for mode in modes::ALL {
            let mut c = client(&[]);
            assert!(c.screen == Screen::Menu);
            c.setup.select_mode(mode);
            c.start(mode).unwrap();
            assert_eq!(c.state().mode, mode);
            let Match::Local(t) = &mut c.session else {
                unreachable!()
            };
            for _ in 0..24 {
                t.step(Frame::new());
            }
            let expected = t.state().hash();
            t.seek(0).unwrap();
            t.seek(24).unwrap();
            assert_eq!(expected, t.state().hash(), "{mode:?}");
        }
    }
    #[test]
    fn local_handoff_replays_both_inputs_and_the_return_to_ai() {
        let mut c = client(&["--mode", "Survival"]);
        assert_eq!(c.partner, None);
        for turn in 0..3 {
            let Match::Local(t) = &mut c.session else {
                unreachable!()
            };
            for _ in 0..10 {
                t.step(Frame::default());
            }
            if turn < 2 {
                c.toggle_local_seat().unwrap();
            }
            assert_eq!(c.partner, if turn == 0 { Some(2) } else { None });
        }
        assert_eq!(
            c.timeline().record().verify(false).unwrap(),
            c.state().hash()
        );
    }
    #[test]
    fn selecting_survival_restores_local_rosters() {
        let mut c = client(&[]);
        c.setup.preset.seats[3].profile = "Sparrow".into();
        c.setup.select_mode(Mode::Survival);
        assert_eq!(c.setup.preset.seats.len(), 2);
        assert!(c.setup.preset.seats.iter().all(|s| s.team == 1));
        c.setup.set_split(true);
        c.setup.select_mode(Mode::Ctf);
        assert!(!c.setup.split());
        assert_eq!(c.setup.preset.seats[3].profile, "Sparrow");
        c.setup.select_mode(Mode::Survival);
        c.start(Mode::Survival).unwrap();
        assert_eq!(c.partner, Some(2));
        assert!(!c.state().actors[&2].bot);
    }
    #[test]
    fn replay_uses_recorded_controls_and_preserves_source() {
        let mut file = std::env::temp_dir();
        file.push(format!("lt-replay-test-{}.ltln", std::process::id()));
        let path = file.to_str().unwrap();
        let mut c = client(&["--mode", "Arena", "--split"]);
        let hash = c.state().hash();
        c.setup.preset.seats[1].profile = "Sparrow".into();
        c.start(Mode::Arena).unwrap();
        assert_eq!(hash, c.state().hash());
        let Match::Local(t) = &mut c.session else {
            unreachable!()
        };
        for _ in 0..300 {
            t.step(Frame::from([(
                2,
                Input {
                    z: -127,
                    ..default()
                },
            )]));
        }
        t.save(path).unwrap();
        let still = client(&["--replay", path, "--at", "248"]);
        assert!(still.paused);
        assert_eq!(still.state().tick, 248);
        assert_eq!(still.timeline().end(), 300);
        let mut replay = client(&["--replay", path]);
        let Match::Local(r) = &mut replay.session else {
            unreachable!()
        };
        assert_eq!(r.state().tick, 0);
        assert_eq!(r.profile(2), "Sparrow");
        r.seek(300).unwrap();
        assert_eq!(r.state().hash(), t.state().hash());
        r.seek(77).unwrap();
        let branch = branch_path(path, 77);
        assert_ne!(path, branch);
        r.save(&branch).unwrap();
        assert_ne!(branch_path(path, 77), branch);
        assert_eq!(Timeline::load(path).unwrap().end(), 300);
        let fork = Timeline::load(&branch).unwrap();
        assert_eq!(fork.end(), 77);
        assert_eq!(fork.profile(2), "Sparrow");
        std::fs::remove_file(file).unwrap();
        std::fs::remove_file(branch).unwrap();
    }
    #[test]
    fn buying_is_one_tick_even_when_video_frames_and_ticks_are_out_of_sync() {
        let mut s = Snapshot::new(Mode::Survival, 1, Arena::training());
        s.rules.progression = true;
        s.actors.get_mut(&1).unwrap().xp = 600;
        let mut shop = ShopInput::default();
        let mut keys = ButtonInput::default();
        keys.press(KeyCode::KeyB);
        keys.press(KeyCode::Digit5);
        shop.sample(&s, [Some(1), None], &keys, None);
        keys.clear();
        shop.sample(&s, [Some(1), None], &keys, None);
        let mut t = Timeline::new(s);
        for i in 0..6 {
            let mut input = Input::default();
            shop.apply(0, &mut input);
            assert_eq!(
                input.action,
                if i == 0 {
                    Action::BuyGear
                } else {
                    Action::Idle
                }
            );
            t.step(Frame::from([(1, input)]));
            shop.committed();
        }
        let hash = t.state().hash();
        assert_eq!(t.state().actors[&1].gear, Gear::Dagger);
        t.seek(0).unwrap();
        t.seek(6).unwrap();
        assert_eq!(t.state().hash(), hash);
    }
    #[test]
    fn camera_relative_forward() {
        let mut keys = ButtonInput::default();
        keys.press(KeyCode::KeyW);
        let mouse = default();
        let south = controls(&keys, &mouse, 0.);
        assert_eq!((south.x, south.z), (0, -127));
        let east = controls(&keys, &mouse, std::f32::consts::FRAC_PI_2);
        assert_eq!((east.x, east.z), (127, 0));
    }
}
