//! Network menu. DNS, TCP connect and status probes never run on the render thread.
use super::*;
use bevy::input::keyboard::KeyboardInput;
use lichenthrope::lobby::room::{self, Edit, Guest, Host, Launch, Room};
use overlay::{BACK, DARK, FOG, INK, Ink, RED, SKY, WARM, WHITE, rect};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::ErrorKind,
    path::Path,
    thread::{self, JoinHandle},
};

const PAGE: usize = 7;

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
struct Favorite {
    name: String,
    address: String,
}

fn catalog(path: &Path) -> Result<Vec<Favorite>, String> {
    let bytes = match fs::read(path) {
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e.to_string()),
        Ok(bytes) => bytes,
    };
    let list: Vec<Favorite> = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    for item in &list {
        room::endpoint(&item.address)?;
        if item.name.len() > 255 || item.name.chars().any(char::is_control) {
            return Err("Invalid host name".into());
        }
    }
    Ok(list)
}
fn update(path: &Path, new: Favorite, remove: bool) -> Result<Vec<Favorite>, String> {
    let mut list = catalog(path)?;
    list.retain(|v| v.address != new.address);
    if !remove {
        list.insert(0, new);
    }
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let bytes = serde_json::to_vec_pretty(&list).map_err(|e| e.to_string())?;
    let temp = path.with_extension(format!("{}.tmp", std::process::id()));
    fs::write(&temp, bytes)
        .and_then(|_| fs::rename(&temp, path))
        .map_err(|e| e.to_string())?;
    Ok(list)
}

enum Connection {
    Connecting(JoinHandle<Result<Guest, String>>),
    Host(Box<Host>, Option<Box<Timeline>>),
    Guest(Box<Guest>),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Field {
    Label,
    Address,
    Port,
}
#[derive(Default)]
pub struct Online {
    pub active: bool,
    pub from_menu: bool,
    connection: Option<Connection>,
    field: Option<Field>,
    address: String,
    label: String,
    port: String,
    v6: bool,
    favorites: Vec<Favorite>,
    page: usize,
    status: Vec<(usize, Option<JoinHandle<String>>, String)>,
    error: String,
    swap: Option<usize>,
    add_open: bool,
}
#[derive(Clone, Copy)]
enum Op {
    Change(Field),
    ToggleSplit,
    IPv6,
    Join,
    HostNew,
    HostSave,
    Back,
    Save,
    Refresh,
    Select(usize),
    Forget(usize),
    Next,
    Previous,
    Edit(Edit),
    Kick(u32),
    Swap(usize),
    ToggleOpen,
    Start,
}
type Button = (Rect, Op, String, bool);

pub(super) fn toggle() -> Rect {
    rect(917., 25., 329., 53.)
}
pub fn toggle_button(c: &Client, ink: &mut Ink) {
    let hover = toggle().contains(c.cursor.unwrap_or(Vec2::NEG_ONE));
    ink.panel(toggle(), if hover { WHITE } else { SKY });
    ink.text(938., 42., 16., INK, "F3     Host or join a game");
}
fn short(s: &str, limit: usize) -> String {
    s.chars().take(limit).collect()
}
fn catalog_path() -> PathBuf {
    profiles::catalog_file().with_file_name("hosts.json")
}

impl Online {
    fn home(&mut self) {
        self.active = true;
        self.page = 0;
        self.connection = None;
        self.swap = None;
        self.field = None;
        if self.port.is_empty() {
            self.port = room::DEFAULT_PORT.to_string();
        }
        match catalog(&catalog_path()) {
            Ok(list) => self.favorites = list,
            Err(e) => self.error = format!("Could not load hosts. {e}"),
        }
        self.refresh();
    }
    fn refresh(&mut self) {
        self.status.clear();
        for (i, f) in self
            .favorites
            .iter()
            .enumerate()
            .skip(self.page * PAGE)
            .take(PAGE)
        {
            let address = f.address.clone();
            let job = thread::spawn(move || match room::probe(&address) {
                Ok((s, d)) => format!(
                    "{}   /   {} playing   /   {}   /   {} ms",
                    s.mode.label(),
                    s.players,
                    if s.auto {
                        "Auto slots".into()
                    } else {
                        format!("{} open", s.open)
                    },
                    d.as_millis()
                ),
                Err(_) => "Unavailable".to_owned(),
            });
            self.status.push((i, Some(job), "Checking…".into()));
        }
    }
    fn host(&mut self, room: Room, timeline: Option<Box<Timeline>>) -> Result<(), String> {
        let port = if self.port.is_empty() {
            room::DEFAULT_PORT
        } else {
            self.port
                .parse::<u16>()
                .ok()
                .filter(|&v| v > 0)
                .ok_or("Use a port between 1 and 65535")?
        };
        let address = if self.v6 {
            format!("[::]:{port}")
        } else {
            format!("0.0.0.0:{port}")
        };
        let host = Host::bind(&address, room)?;
        self.connection = Some(Connection::Host(Box::new(host), timeline));
        self.active = true;
        self.page = 0;
        self.swap = None;
        self.field = None;
        self.error.clear();
        Ok(())
    }
    pub(super) fn typing(&self) -> Option<&str> {
        self.field.map(|f| match f {
            Field::Address => self.address.as_str(),
            Field::Label => self.label.as_str(),
            Field::Port => self.port.as_str(),
        })
    }
    pub(super) fn targets(&self, c: &Client) -> Vec<Rect> {
        let guest = matches!(self.connection, Some(Connection::Guest(_)));
        self.buttons(c, false)
            .into_iter()
            .filter_map(|(r, op, ..)| {
                if guest && matches!(op, Op::Edit(_) | Op::Swap(_)) {
                    None
                } else {
                    Some(r)
                }
            })
            .collect()
    }
    fn waiting(&self) -> Option<(&Room, u32, bool)> {
        match &self.connection {
            Some(Connection::Host(h, _)) => Some((h.room(), 0, h.starting())),
            Some(Connection::Guest(g)) => g.room().map(|r| (r, g.node(), g.starting())),
            _ => None,
        }
    }
    fn page_count(&self) -> usize {
        self.waiting()
            .map_or(self.favorites.len(), |(r, ..)| r.slots.len())
            .div_ceil(PAGE)
            .max(1)
    }
    fn tick(&mut self) -> Result<Option<Launch>, String> {
        for (_, worker, text) in &mut self.status {
            if worker.as_ref().is_some_and(|job| job.is_finished()) {
                *text = worker
                    .take()
                    .unwrap()
                    .join()
                    .unwrap_or_else(|_| "Unavailable".into());
            }
        }
        if matches!(&self.connection,Some(Connection::Connecting(job)) if job.is_finished()) {
            let Some(Connection::Connecting(job)) = self.connection.take() else {
                unreachable!()
            };
            self.connection = Some(Connection::Guest(Box::new(
                job.join().map_err(|_| "Connection failed")??,
            )));
        }
        match self.connection.as_mut() {
            Some(Connection::Host(h, _)) => h.poll(),
            Some(Connection::Guest(g)) => g.poll(),
            _ => Ok(None),
        }
    }
    fn buttons(&self, c: &Client, reverse: bool) -> Vec<Button> {
        use Op::*;
        let mut rows = Vec::new();
        let mut button = |x: f32, y: f32, w: f32, op: Op, text: &str, picked: bool| {
            rows.push((rect(x, y, w, 41.), op, text.to_owned(), picked));
        };
        button(
            1065.,
            56.,
            156.,
            Back,
            if self.connection.is_none() {
                "Esc    Back"
            } else {
                "Esc    Leave"
            },
            false,
        );
        if let Some((r, node, starting)) = self.waiting() {
            if starting {
                return rows;
            }
            let host = node == 0;
            let step = if reverse { -1 } else { 1 };
            if host {
                if !r.fixed() {
                    button(
                        58.,
                        294.,
                        351.,
                        Edit(room::Edit::Auto(!r.auto)),
                        if r.auto {
                            "Joins    /    Auto slots"
                        } else {
                            "Joins    /    Open slots only"
                        },
                        false,
                    );
                    button(
                        58.,
                        349.,
                        170.,
                        Edit(room::Edit::Add {
                            bot: !self.add_open,
                        }),
                        "+   Add slot",
                        false,
                    );
                    button(
                        234.,
                        349.,
                        175.,
                        ToggleOpen,
                        if self.add_open {
                            "[  ]   As bot"
                        } else {
                            "[x]   As bot"
                        },
                        !self.add_open,
                    );
                }
                button(
                    58.,
                    404.,
                    351.,
                    Edit(room::Edit::Delay(
                        (r.delay as i32 + step).rem_euclid(13) as u16
                    )),
                    &format!("Input delay    /    {} ticks", r.delay),
                    false,
                );
                if let Some(index) = self.swap {
                    button(58., 460., 351., Swap(index), "Cancel seat swap", true);
                }
            }
            for (i, s) in r.slots.iter().enumerate().skip(self.page * PAGE).take(PAGE) {
                let y = 196. + (i % PAGE) as f32 * 53.;
                let label = match s.owner {
                    Some(0) => "Host".to_owned(),
                    Some(n) => format!("Guest {n}"),
                    None if s.seat.human => "Open".to_owned(),
                    None => "Bot".to_owned(),
                };
                let unoccupied = i > 0 && s.owner.is_none();
                let op = if host && unoccupied && !s.seat.human {
                    Edit(room::Edit::ToggleBot(i))
                } else {
                    Swap(i)
                };
                button(
                    462.,
                    y,
                    211.,
                    op,
                    &format!("{}   /   {label}   {}", s.id, short(&s.seat.profile, 9)),
                    self.swap == Some(i),
                );
                if r.resume.is_none()
                    && matches!(r.mode, Mode::Survival | Mode::Campaign | Mode::Arena)
                {
                    button(
                        678.,
                        y,
                        59.,
                        Edit(room::Edit::Handicap(i)),
                        "XP+",
                        s.seat.handicap == Some(true),
                    );
                }
                if !r.fixed() {
                    button(
                        742.,
                        y,
                        103.,
                        Edit(room::Edit::Team(
                            i,
                            (s.seat.team as i32 - 1 + step).rem_euclid(32) as u16 + 1,
                        )),
                        &format!("Team {}", s.seat.team),
                        false,
                    );
                    button(
                        850.,
                        y,
                        118.,
                        Edit(room::Edit::Race(i, setup::next_race(s.seat.race, reverse))),
                        &format!("{:?}", s.seat.race),
                        false,
                    );
                }
                if host {
                    if let Some(id) = s.owner {
                        if id != 0 {
                            button(1132., y, 89., Kick(id), "Kick", false);
                        }
                    } else if unoccupied && r.fixed() {
                        button(
                            975.,
                            y,
                            149.,
                            Edit(room::Edit::ToggleBot(i)),
                            if s.seat.human { "Set bot" } else { "Open slot" },
                            false,
                        );
                    } else if unoccupied {
                        if s.seat.human {
                            button(
                                975.,
                                y,
                                149.,
                                Edit(room::Edit::ToggleBot(i)),
                                "Set bot",
                                false,
                            );
                        }
                        if !s.seat.human {
                            button(
                                974.,
                                y,
                                87.,
                                Edit(room::Edit::Difficulty(
                                    i,
                                    s.seat.difficulty.cycle(reverse, true),
                                )),
                                &format!("{:?}", s.seat.difficulty),
                                false,
                            );
                            button(
                                1066.,
                                y,
                                62.,
                                Edit(room::Edit::Tactics(i, s.seat.tactics.cycle(reverse, true))),
                                &format!("{:?}", s.seat.tactics),
                                false,
                            );
                        }
                        button(1132., y, 89., Edit(room::Edit::Remove(i)), "Remove", false);
                    }
                }
            }
            let (label, active) = if host {
                (
                    if r.resume.is_some() {
                        "Continue game"
                    } else {
                        "Start game"
                    },
                    r.can_start(),
                )
            } else if r.ready.contains(&node) {
                ("Ready    /    Cancel", true)
            } else {
                ("Ready", false)
            };
            button(58., 559., 351., Start, label, active);
        } else if self.connection.is_none() {
            let field = |f: Field, text: &str, hint: &str| {
                if self.field == Some(f) {
                    let end: String = text
                        .chars()
                        .rev()
                        .take(32)
                        .collect::<String>()
                        .chars()
                        .rev()
                        .collect();
                    format!("{end}_")
                } else if text.is_empty() {
                    hint.to_owned()
                } else {
                    short(text, 32)
                }
            };
            button(
                58.,
                185.,
                351.,
                Change(Field::Address),
                &field(
                    Field::Address,
                    &self.address,
                    "Hostname or IP  (optional port)",
                ),
                self.field == Some(Field::Address),
            );
            button(
                58.,
                233.,
                351.,
                Change(Field::Label),
                &field(Field::Label, &self.label, "Saved name  (optional)"),
                self.field == Some(Field::Label),
            );
            button(58., 284., 170., Join, "Connect", true);
            button(234., 284., 175., Save, "Save host", false);
            button(
                58.,
                352.,
                351.,
                ToggleSplit,
                if c.setup.split() {
                    "Local players    /    2 • split screen"
                } else {
                    "Local players    /    1"
                },
                false,
            );
            button(
                58.,
                490.,
                170.,
                Change(Field::Port),
                &format!("Port   {}", field(Field::Port, &self.port, "")),
                self.field == Some(Field::Port),
            );
            button(
                234.,
                490.,
                175.,
                IPv6,
                if self.v6 { "IPv6" } else { "IPv4" },
                false,
            );
            button(58., 541., 170., HostNew, "Host new", true);
            button(234., 541., 175., HostSave, "Host save", false);
            button(1065., 131., 156., Refresh, "Refresh", false);
            for (i, f) in self
                .favorites
                .iter()
                .enumerate()
                .skip(self.page * PAGE)
                .take(PAGE)
            {
                let y = 188. + (i % PAGE) as f32 * 53.;
                button(
                    462.,
                    y,
                    298.,
                    Select(i),
                    &short(&f.name, 26),
                    self.address == f.address,
                );
                button(1132., y, 89., Forget(i), "Forget", false);
            }
        }
        if self.page_count() > 1 {
            button(462., 559., 137., Previous, "<   Previous", false);
            button(1084., 559., 137., Next, "Next   >", false);
        }
        rows
    }
    fn action(&mut self, c: &mut Client, op: Op) -> Result<(), String> {
        use Op::*;
        self.error.clear();
        self.field = None;
        match op {
            Change(f) => self.field = Some(f),
            ToggleSplit => c.setup.set_split(!c.setup.split()),
            IPv6 => self.v6 = !self.v6,
            HostNew => {
                let p = &c.setup.preset;
                let map = p
                    .map
                    .as_deref()
                    .map(|p| setup::map_name(Path::new(p)))
                    .unwrap_or_else(|| setup::default_title(p).to_owned());
                self.host(Room::fresh(p, map)?, None)?;
            }
            HostSave => {
                c.setup.browser = Some(browser::Browser::open(&c.save));
            }
            Save | Forget(_) => {
                let remove = matches!(op, Forget(_));
                let f = if let Forget(i) = op {
                    self.favorites[i].clone()
                } else {
                    let address = room::endpoint(&self.address)?;
                    let name = if self.label.trim().is_empty() {
                        address.clone()
                    } else {
                        self.label.trim().into()
                    };
                    Favorite { name, address }
                };
                self.favorites = update(&catalog_path(), f, remove)?;
                self.page = 0;
                self.refresh();
            }
            Select(i) => {
                let f = &self.favorites[i];
                self.label = f.name.clone();
                self.address = f.address.clone();
                self.action(c, Join)?;
            }
            Join => {
                let endpoint = room::endpoint(&self.address)?;
                let names = c
                    .setup
                    .preset
                    .seats
                    .iter()
                    .filter(|s| s.human)
                    .take(2)
                    .map(|s| c.setup.profiles.identity(s))
                    .collect();
                self.connection = Some(Connection::Connecting(thread::spawn(move || {
                    Guest::connect_profiles(&endpoint, names)
                })));
                self.page = 0;
            }
            Back => {
                if self.connection.is_some() {
                    self.home();
                } else {
                    self.active = false;
                }
            }
            Refresh => self.refresh(),
            Previous | Next => {
                let page = if matches!(op, Previous) {
                    self.page.saturating_sub(1)
                } else {
                    (self.page + 1).min(self.page_count() - 1)
                };
                if page != self.page {
                    self.page = page;
                    if self.connection.is_none() {
                        self.refresh();
                    }
                }
            }
            Start => match &mut self.connection {
                Some(Connection::Guest(g)) if !g.starting() => {
                    g.ready(!g.room().is_some_and(|r| r.ready.contains(&g.node())))?;
                }
                Some(Connection::Host(h, t)) if !h.starting() => {
                    if !h.room().can_start() {
                        let r = h.room();
                        if r.fixed()
                            && r.open() == 0
                            && r.slots.iter().all(|s| s.owner.unwrap_or(0) == 0)
                        {
                            return Err("Open a bot slot for a guest before continuing.".into());
                        }
                        return Err("Fill every open seat and wait for guests to ready up".into());
                    }
                    let timeline = if let Some(saved) = t.take() {
                        *saved
                    } else {
                        if h.room().fixed() {
                            return Err(
                                "The checkpoint is unavailable. Reopen the saved game.".into()
                            );
                        }
                        let mut p = c.setup.preset.clone();
                        p.seats = h.room().seats();
                        if let Some(import) = loading::begin(c, &p, Some(h.room().revision()))? {
                            c.loading = Some(import);
                            return Ok(());
                        }
                        c.setup.profiles.begin(
                            c.build_roster(p.mode, &p)?,
                            &p.seats,
                            Some(h.room()),
                        )
                    };
                    h.start(timeline)?;
                }
                _ => {}
            },
            Edit(_) | Swap(_) | Kick(_) => {
                let Some(Connection::Host(h, _)) = &mut self.connection else {
                    return Ok(());
                };
                match op {
                    Edit(edit) => {
                        h.edit(edit)?;
                        self.swap = None;
                    }
                    Swap(index) => {
                        if let Some(prev) = self.swap.take() {
                            if prev != index {
                                h.edit(room::Edit::Swap(prev, index))?;
                            }
                        } else {
                            self.swap = Some(index);
                        }
                    }
                    Kick(node) => {
                        h.kick(node)?;
                        self.swap = None;
                    }
                    _ => {}
                }
            }
            ToggleOpen => self.add_open = !self.add_open,
        }
        Ok(())
    }
    pub fn draw(&self, c: &Client, ink: &mut Ink) {
        let pointer = c.cursor.unwrap_or(Vec2::NEG_ONE);
        ink.panel(rect(28., 25., 1218., 670.), BACK);
        ink.text(133., 45., 49., WHITE, "Network play");
        ink.panel(rect(435., 130., 1., 467.), DARK);
        if let Some((r, node, starting)) = self.waiting() {
            let host = node == 0;
            let title = if host {
                format!("Hosting   /   TCP {}", self.port)
            } else {
                format!("Guest {node}   /   {}", short(&self.address, 25))
            };
            ink.text(58., 144., 19., WARM, title);
            ink.text(58., 186., 28., WHITE, r.mode.label());
            ink.text(58., 225., 18., SKY, short(&r.map, 31));
            ink.text(
                58.,
                259.,
                15.,
                FOG,
                match r.resume {
                    Some(t) => format!("Resuming at tick {t}"),
                    None => format!("Seed {}", r.seed),
                },
            );
            ink.text(
                462.,
                141.,
                23.,
                WHITE,
                format!(
                    "Players   /   {} connected    •    {} open slots",
                    r.players(),
                    r.open()
                ),
            );
            if starting {
                ink.text(462., 235., 24., SKY, "Synchronizing the starting timeline…");
                ink.text(
                    462.,
                    283.,
                    16.,
                    FOG,
                    "Waiting for all peers to verify the same checkpoint.",
                );
            } else {
                if host && r.fixed() {
                    ink.text(58., 307., 17., SKY, "Checkpoint roster");
                    ink.text(58., 338., 16., FOG, "Open a bot slot for a guest or set");
                    ink.text(58., 362., 16., FOG, "a vacant seat to bot. Gear stays put.");
                }
                if !host {
                    ink.text(
                        58.,
                        321.,
                        17.,
                        FOG,
                        format!("Input delay   /   {} ticks", r.delay),
                    );
                    ink.text(
                        58.,
                        358.,
                        17.,
                        FOG,
                        format!(
                            "{}   /   {}",
                            if r.rounds == 0 {
                                "Default rounds".into()
                            } else {
                                format!("{} rounds", r.rounds)
                            },
                            if r.limit == 0 {
                                "Default score".into()
                            } else {
                                format!("Score to {}", r.limit)
                            }
                        ),
                    );
                    ink.text(
                        58.,
                        425.,
                        16.,
                        SKY,
                        "The host controls seats and game rules.",
                    );
                }
                for (i, s) in r.slots.iter().enumerate().skip(self.page * PAGE).take(PAGE) {
                    if r.fixed() {
                        let y = 206. + (i % PAGE) as f32 * 53.;
                        ink.text(753., y, 16., FOG, format!("Team {}", s.seat.team));
                        ink.text(861., y, 16., FOG, format!("{:?}", s.seat.race));
                    }
                    if let Some(owner) = s.owner {
                        let yes = owner == 0 || r.ready.contains(&owner);
                        let mut text = if yes {
                            "Ready".to_owned()
                        } else {
                            "Waiting".to_owned()
                        };
                        if owner == node {
                            text.push_str("   •   You");
                        }
                        ink.text(
                            990.,
                            206. + (i % PAGE) as f32 * 53.,
                            15.,
                            if yes { SKY } else { WARM },
                            text,
                        );
                    }
                }
                if host && let Some(slot) = self.swap.and_then(|i| r.slots.get(i)) {
                    ink.text(
                        58.,
                        514.,
                        15.,
                        WARM,
                        format!("Swap seat {} with another human slot", slot.id),
                    );
                }
            }
        } else if self.connection.is_some() {
            ink.text(462., 214., 26., SKY, "Connecting…");
            ink.text(462., 259., 18., FOG, &self.address);
        } else {
            ink.text(58., 136., 22., WHITE, "Join a game");
            ink.text(58., 416., 22., WHITE, "Host a game");
            ink.text(
                58.,
                452.,
                16.,
                SKY,
                format!(
                    "{}   /   Seed {}",
                    c.setup.preset.mode.label(),
                    c.setup.preset.seed
                ),
            );
            ink.text(462., 136., 22., WHITE, "Saved hosts");
            if self.favorites.is_empty() {
                ink.text(462., 212., 20., SKY, "No saved hosts yet");
                ink.text(
                    462.,
                    254.,
                    17.,
                    FOG,
                    "Enter a hostname and use Save host to add it here.",
                );
            }
            for (i, _, status) in &self.status {
                ink.text(771., 201. + (i % PAGE) as f32 * 53., 14., FOG, status);
            }
        }
        if self.page_count() > 1 && !self.waiting().is_some_and(|(_, _, starting)| starting) {
            ink.text(
                773.,
                569.,
                16.,
                FOG,
                format!("Page {} of {}", self.page + 1, self.page_count()),
            );
        }
        for (r, op, text, selected) in self.buttons(c, false) {
            let hover = r.contains(pointer);
            let danger = matches!(op, Op::Kick(_) | Op::Forget(_));
            ink.panel(
                r,
                if hover {
                    WARM
                } else if selected {
                    SKY
                } else {
                    DARK
                },
            );
            ink.text(
                r.min.x + if r.width() < 90. { 5. } else { 11. },
                r.min.y + 10.,
                if r.width() < 90. { 13. } else { 16. },
                if hover || selected {
                    INK
                } else if danger {
                    RED
                } else {
                    WHITE
                },
                text,
            );
        }
        ink.panel(rect(58., 621., 1163., 1.), DARK);
        let tip = match &self.connection {
            Some(Connection::Host(h, _)) if h.room().fixed() => {
                "Pick two human slots to swap. Teams, races and upgrades stay with each character. Changes clear readiness."
            }
            Some(Connection::Host(..)) => {
                "Click a bot to open its slot. Pick two humans to swap. XP+ grants XP on death. Changes clear readiness."
            }
            Some(Connection::Guest(_)) => {
                "Enter to toggle readiness. Launch waits until all machines match the host’s recording."
            }
            Some(Connection::Connecting(_)) => "Esc to cancel the connection.",
            None => {
                "Use a trusted LAN or private network. Configure the map and rules in Setup. Click a saved name to join."
            }
        };
        if self.error.is_empty() {
            ink.text(58., 644., 16., FOG, tip);
        } else {
            ink.text(58., 644., 16., RED, short(&self.error, 112));
        }
    }
}

/// Service joins, probes and disconnects while the host imports a campaign.
/// Never release a snapshot against a different seat assignment.
pub(super) fn loading_tick(
    c: &mut Client,
    revision: u64,
    state: Option<Snapshot>,
) -> Result<(), String> {
    let Some(Connection::Host(h, _)) = &mut c.setup.network.connection else {
        return Err("Lobby closed while loading".into());
    };
    if h.poll()?.is_some() || h.room().revision() != revision || !h.room().can_start() {
        return Err("Roster changed while loading. Check the seats and start again.".into());
    }
    if let Some(state) = state {
        let t = c
            .setup
            .profiles
            .begin(state, &h.room().seats(), Some(h.room()));
        h.start(t)?;
    }
    Ok(())
}
pub fn host_save(c: &mut Client, file: &str) -> Result<(), String> {
    let t = Timeline::load(file)?;
    let r = Room::saved(&t, if c.setup.split() { 2 } else { 1 })?;
    if c.setup.network.port.is_empty() {
        c.setup.network.port = room::DEFAULT_PORT.to_string();
    }
    c.setup.network.host(r, Some(Box::new(t)))?;
    c.save = file.to_owned();
    Ok(())
}

pub fn recover(c: &mut Client) -> Result<(), String> {
    let Match::Peer(link) = &c.session else {
        return Err("No active connection".into());
    };
    if link.is_host() {
        let (room, t) = Room::recover(link)?;
        c.setup.network.host(room, Some(Box::new(t)))?;
    } else {
        if !link.interrupted() {
            return Err("Wait until the host has reopened the lobby".into());
        }
        let mut online = std::mem::take(&mut c.setup.network);
        let result = online.action(c, Op::Join);
        c.setup.network = online;
        result?;
    }
    to_menu(c);
    c.setup.network.active = true;
    Ok(())
}
pub fn leave(c: &mut Client) {
    to_menu(c);
    c.setup.network.home();
}
fn to_menu(c: &mut Client) {
    c.setup.network.from_menu = false;
    c.session = Match::Local(Box::new(Timeline::new(Snapshot::new(
        Mode::Deathmatch,
        c.setup.preset.seed,
        c.home.clone(),
    ))));
    c.screen = Screen::Menu;
    c.actor = 1;
    c.partner = None;
    c.reset_view();
}

pub fn input(
    c: &mut Client,
    keys: &ButtonInput<KeyCode>,
    mouse: &ButtonInput<MouseButton>,
    wheel: f32,
    names: &mut Vec<KeyboardInput>,
) -> bool {
    use KeyCode::*;
    if c.setup.browser.is_some()
        || c.setup.editing.is_some()
        || c.setup.rules.typing.is_some()
        || c.setup.profiles.editing.is_some()
    {
        return false;
    }
    let pointer = c.cursor.unwrap_or(Vec2::NEG_ONE);
    let click = mouse.just_pressed(MouseButton::Left);
    let reverse = mouse.just_pressed(MouseButton::Right);
    if !c.setup.network.active {
        if keys.just_pressed(F3) || click && toggle().contains(pointer) {
            names.clear();
            c.setup.network.home();
            return true;
        }
        return false;
    }
    let mut d = std::mem::take(&mut c.setup.network);
    match d.tick() {
        Ok(Some(launch)) => {
            c.actor = launch.seats[0];
            c.partner = launch.seats.get(1).copied();
            c.session = Match::Peer(launch.link);
            c.screen = Screen::Play;
            c.paused = false;
            c.reset_view();
            d.active = false;
            d.from_menu = true;
            d.connection = None;
            c.setup.network = d;
            return true;
        }
        Ok(None) => {}
        Err(e) => {
            d.home();
            d.error = e;
        }
    }
    d.page = d.page.min(d.page_count() - 1);
    let mut op = None;
    if click || reverse {
        op = d
            .buttons(c, reverse)
            .into_iter()
            .find(|(r, ..)| r.contains(pointer))
            .map(|(_, op, ..)| op);
        if op.is_none() {
            d.field = None;
        }
    } else if keys.just_pressed(Escape) || keys.just_pressed(F3) {
        if d.field.take().is_none() {
            op = Some(Op::Back);
        }
    } else if let Some(field) = d.field {
        let (value, limit) = match field {
            Field::Address => (&mut d.address, 255),
            Field::Label => (&mut d.label, 24),
            Field::Port => (&mut d.port, 5),
        };
        for event in names.iter().filter(|e| e.state.is_pressed()) {
            match event.key_code {
                Enter | NumpadEnter => {
                    d.field = None;
                    op = match field {
                        Field::Address => Some(Op::Join),
                        Field::Label => Some(Op::Save),
                        Field::Port => None,
                    };
                    break;
                }
                Backspace => {
                    value.pop();
                }
                Delete => value.clear(),
                _ => {
                    if let Some(text) = &event.text {
                        for ch in text.chars().filter(|k| !k.is_control()) {
                            if value.len() + ch.len_utf8() <= limit
                                && (field != Field::Port || ch.is_ascii_digit())
                            {
                                value.push(ch);
                            }
                        }
                    }
                }
            }
        }
    } else if keys.just_pressed(Enter) || keys.just_pressed(NumpadEnter) {
        op = Some(if d.connection.is_some() {
            Op::Start
        } else {
            Op::Join
        });
    } else if wheel < 0. || keys.just_pressed(PageDown) {
        op = Some(Op::Next);
    } else if wheel > 0. || keys.just_pressed(PageUp) {
        op = Some(Op::Previous);
    }
    names.clear();
    if let Some(op) = op
        && let Err(e) = d.action(c, op)
    {
        d.error = e;
    }
    c.setup.network = d;
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn host_bookmarks_update_in_place_and_keep_bad_files_intact() {
        let file = std::env::temp_dir().join(format!("lt-hosts-{}.json", std::process::id()));
        let entry = Favorite {
            name: "Room".into(),
            address: "localhost:32570".into(),
        };
        update(&file, entry.clone(), false).unwrap();
        let renamed = Favorite {
            name: "Changed".into(),
            ..entry.clone()
        };
        update(&file, renamed.clone(), false).unwrap();
        assert_eq!(catalog(&file).unwrap(), [renamed]);
        assert!(update(&file, entry.clone(), true).unwrap().is_empty());
        fs::write(&file, b"broken").unwrap();
        assert!(update(&file, entry, false).is_err());
        assert_eq!(fs::read(&file).unwrap(), b"broken");
        fs::remove_file(file).unwrap();
    }

    #[test]
    fn saved_lobby_offers_only_vacant_seats_and_keeps_character_settings_locked() {
        let mut c = Client::launch(std::iter::empty()).unwrap();
        let t = Timeline::new(Snapshot::new(Mode::Survival, 7, c.home.clone()));
        let room = Room::saved(&t, 1).unwrap();
        let host = Host::bind("127.0.0.1:0", room).unwrap();
        let mut h = Online {
            connection: Some(Connection::Host(Box::new(host), Some(Box::new(t)))),
            active: true,
            ..default()
        };
        let toggle = |h: &Online, c: &Client, label: &str| {
            let buttons = h.buttons(c, false);
            for (_, op, _, _) in &buttons {
                if let Op::Edit(edit) = op {
                    assert!(matches!(edit, Edit::Delay(_) | Edit::ToggleBot(1)));
                }
            }
            buttons
                .iter()
                .find(|(_, _, text, _)| text == label)
                .unwrap()
                .1
        };
        let open = toggle(&h, &c, "Open slot");
        h.action(&mut c, open).unwrap();
        assert_eq!(h.waiting().unwrap().0.open(), 1);
        let close = toggle(&h, &c, "Set bot");
        h.action(&mut c, close).unwrap();
        assert_eq!(h.waiting().unwrap().0.open(), 0);
        assert!(h.action(&mut c, Op::Start).unwrap_err().contains("guest"));
    }

    #[test]
    fn menu_launch_negotiates_host_settings_and_visiting_profiles() {
        let mut c = Client::launch(std::iter::empty()).unwrap();
        c.setup.select_mode(Mode::Survival);
        c.setup.preset.progression = Some(true);
        c.setup.preset.economy.healing = Some(true);
        c.setup.preset.economy.timer_seconds = Some(-1);
        c.setup.preset.rates = [Some(3); 7];
        c.setup.mods.scan(&c.setup.preset);
        let activate = c.setup.mods.example("boosts.json");
        c.setup.mods.apply(&mut c.setup.preset, activate);
        let room = Room::fresh(&c.setup.preset, "Training".into()).unwrap();
        let host = Host::bind("127.0.0.1:0", room).unwrap();
        let address = host.address().unwrap().to_string();
        let mut h = Online {
            connection: Some(Connection::Host(Box::new(host), None)),
            active: true,
            ..default()
        };
        let mut peer = Client::launch(std::iter::empty()).unwrap();
        let wardrobe = std::env::temp_dir().join(format!("lt-guest-{}.json", std::process::id()));
        fs::write(&wardrobe,r#"{"primary":"Dew","players":{"Dew":"Rabbit"},"progress":{"Dew":{"unrestricted":{"rabbit":"pale_turner","wolf":"wolf"}}}}"#).unwrap();
        peer.setup.profiles = profiles::Profiles::open(wardrobe.clone());
        fs::remove_file(wardrobe).unwrap();
        peer.setup.preset.seats[0].profile = "Dew".into();
        let mut g = Online {
            address,
            active: true,
            ..default()
        };
        g.action(&mut peer, Op::Join).unwrap();
        let start = std::time::Instant::now();
        let mut host_game = None;
        let mut guest_game = None;
        let mut ready = false;
        let mut launched = false;
        while host_game.is_none() || guest_game.is_none() {
            assert!(start.elapsed() < std::time::Duration::from_secs(6));
            if host_game.is_none() {
                host_game = h.tick().unwrap();
            }
            if guest_game.is_none() {
                guest_game = g.tick().unwrap();
            }
            if !ready && g.waiting().is_some() {
                g.action(&mut peer, Op::Start).unwrap();
                ready = true;
            }
            if !launched && h.waiting().is_some_and(|(r, ..)| r.can_start()) {
                h.action(&mut c, Op::Start).unwrap();
                launched = true;
            }
            thread::sleep(std::time::Duration::from_millis(1));
        }
        let left = host_game.unwrap();
        let right = guest_game.unwrap();
        let game = right.link.timeline();
        assert_eq!(game.state().hash(), left.link.timeline().state().hash());
        assert_eq!(game.state().mode, Mode::Survival);
        assert_eq!(game.profile(right.seats[0]), "Dew");
        for t in [game, left.link.timeline()] {
            assert_eq!(t.costume(right.seats[0], Race::Rabbit), Some("pale_turner"));
            assert_eq!(t.costume(right.seats[0], Race::Wolf), Some("wolf"));
        }
        assert_eq!(game.state().rules.host, Some(left.seats[0]));
        assert!(game.state().rules.economy.healing);
        assert_eq!(game.state().rules.economy.timer_seconds, None);
        assert_eq!(game.state().rules.difficulty.ai, 3);
        assert!(game.state().rules.programs.contains_key("rally"));
        assert!(game.state().rules.programs.contains_key("supply"));
    }
}
