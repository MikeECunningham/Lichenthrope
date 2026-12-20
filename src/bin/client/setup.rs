//! Offline session draft. Only resolved setup data crosses the tick-zero boundary.
use super::*;
#[path = "packages.rs"]
pub mod packages;
use bevy::input::keyboard::KeyboardInput;
use lichenthrope::lobby::{Preset, Seat};
use std::{fs, path::Path, sync::OnceLock};

pub fn stock_campaign() -> Option<&'static PathBuf> {
    static STORY: OnceLock<Option<PathBuf>> = OnceLock::new();
    if cfg!(test) {
        return None;
    }
    STORY
        .get_or_init(|| lichenthrope::scenery::asset("Mods/wolfire_overgrowth_campaign/mod.xml"))
        .as_ref()
}
pub fn default_title(p: &Preset) -> &'static str {
    if p.mode == Mode::Campaign
        && let Some(story) = p.story
    {
        story.label()
    } else if p.mode == Mode::Campaign && stock_campaign().is_some() {
        "Overgrowth Story"
    } else {
        "Stucco Courtyard"
    }
}

#[derive(Default)]
pub struct Setup {
    pub nav: navigation::Nav,
    pub network: network::Online,
    pub rules: rules::Editor,
    pub mods: packages::Browser,
    pub preset: Preset,
    pub profiles: profiles::Profiles,
    pub browser: Option<browser::Browser>,
    pub open: bool,
    pub tab: usize,
    pub page: usize,
    pub seat_page: usize,
    pub editing: Option<(usize, String)>,
    pub maps: Vec<PathBuf>,
    search: MapSearch,
    other_roster: Option<Vec<Seat>>,
    story_roster: Option<Vec<Seat>>,
}
#[derive(Clone, Copy)]
pub enum Control {
    Page(usize),
    Package(packages::Op),
    Profile(profiles::Op),
    Prev,
    Next,
    Level(usize),
    Story,
    Search,
    ClearSearch,
    Rename(usize),
    Race(usize),
    Team(usize),
    Remove(usize),
    Add,
    Rule(usize),
    Options(rules::Op),
    Economy(usize),
    Handicap(usize),
    Tactics(Option<usize>),
    Difficulty(Option<usize>),
    Save,
    Restore,
    Reset,
}
pub const PER_PAGE: usize = 10;
// Keep the default or current story available even on the last results page.
const MAP_ROWS: usize = 9;
#[derive(Default)]
struct MapSearch {
    query: String,
    previous: Option<(String, usize)>,
    // Index directly into the complete catalogue. Filtered rows cannot
    // alias other templates or a variant with an identical display name.
    matches: Vec<usize>,
}

fn normalize(s: &str) -> String {
    s.chars()
        .flat_map(char::to_lowercase)
        .map(|ch| if ch.is_alphanumeric() { ch } else { ' ' })
        .collect()
}

// Include a Workshop package or mod name without exposing the installation
// path. Search terms can distinguish e.g. two copies of Temple.xml.
fn package_name(path: &Path) -> Option<&str> {
    let data = path.ancestors().find(|p| {
        p.file_name()
            .is_some_and(|name| name.eq_ignore_ascii_case("Data"))
    })?;
    let package = data.parent()?;
    let name = package.file_name()?.to_str()?;
    if name.eq_ignore_ascii_case("Overgrowth") || name.eq_ignore_ascii_case("overgrowth-online") {
        return None;
    }
    Some(name)
}

fn directory(path: &Path) -> String {
    let mut dirs: Vec<_> = path
        .parent()
        .into_iter()
        .flat_map(Path::ancestors)
        .map_while(Path::file_name)
        .map(|name| name.to_string_lossy())
        .take_while(|name| !name.eq_ignore_ascii_case("data"))
        .take(5)
        .collect();
    if let Some(name) = package_name(path) {
        dirs.push(name.into());
    }
    dirs.reverse();
    dirs.join("/")
}

impl MapSearch {
    fn update(&mut self, maps: &[PathBuf]) {
        self.matches.clear();
        if self.query.is_empty() {
            return;
        }
        let needle = normalize(&self.query);
        for (i, path) in maps.iter().enumerate() {
            let dir = directory(path);
            let file = path.file_name().unwrap_or_default().to_string_lossy();
            let key = normalize(&format!("{dir} {file}"));
            if needle.split_whitespace().all(|word| key.contains(word)) {
                self.matches.push(i);
            }
        }
    }
    fn at(&self, i: usize) -> Option<usize> {
        if self.query.is_empty() {
            Some(i)
        } else {
            self.matches.get(i).copied()
        }
    }
}

pub fn toggle() -> Rect {
    Rect::new(568., 25., 909., 78.)
}
pub fn ui_buttons(d: &Setup) -> Vec<(Rect, Control, String, bool)> {
    use Control::*;
    let mut a = vec![];
    let mut button = |x: f32, y: f32, w: f32, id: Control, text: String, sel: bool| {
        let height = if matches!(id, Control::Profile(profiles::Op::Look(_))) {
            177.
        } else if matches!(id, Level(_) | Story) {
            33.
        } else {
            36.
        };
        a.push((Rect::new(x, y, x + w, y + height), id, text, sel))
    };
    let mut left = 590.;
    for (i, (label, width)) in [
        ("Maps", 78.),
        ("Players", 85.),
        ("Options", 87.),
        ("Profiles", 85.),
        ("Progression", 100.),
        ("Unlocks", 88.),
        ("Mods", 74.),
    ]
    .into_iter()
    .enumerate()
    {
        button(left, 101., width, Page(i), label.to_string(), d.tab == i);
        left += width + 6.;
    }
    let p = &d.preset;
    match d.tab {
        0 => {
            let search_label = if d.searching() {
                format!("Find    /    {}_", d.search.query)
            } else if d.search.query.is_empty() {
                "Search maps, folders and variants".into()
            } else {
                format!("Find    /    {}", d.search.query)
            };
            button(590., 151., 522., Search, search_label, d.searching());
            button(1120., 151., 103., ClearSearch, "Clear".into(), false);
            let story = p.mode == Mode::Campaign;
            button(
                590.,
                192.,
                if story { 452. } else { 633. },
                Level(0),
                default_title(p).into(),
                p.map.is_none(),
            );
            if story {
                button(1050., 192., 173., Story, "Next story    >".into(), false);
            }
            for row in 0..MAP_ROWS {
                let Some(index) = d.search.at(d.page * MAP_ROWS + row) else {
                    break;
                };
                let Some(path) = d.maps.get(index) else { break };
                let label = map_name(path);
                button(
                    590.,
                    229. + row as f32 * 37.,
                    633.,
                    Level(index + 1),
                    label.chars().take(43).collect(),
                    p.map.as_deref().map(Path::new) == Some(path.as_path()),
                );
            }
            button(590., 565., 150., Prev, "<   Previous".into(), false);
            button(1073., 565., 150., Next, "Next   >".into(), false);
        }
        1 => {
            for (i, seat) in p
                .seats
                .iter()
                .enumerate()
                .skip(d.seat_page * PER_PAGE)
                .take(PER_PAGE)
            {
                let y = 151. + (i % PER_PAGE) as f32 * 41.;
                let editing = d.editing.as_ref().filter(|(index, _)| *index == i);
                let name = if let Some((_, name)) = editing {
                    format!("{name}_")
                } else if seat.profile.is_empty() {
                    "Guest".into()
                } else {
                    seat.profile.clone()
                };
                let role = if i == 0 {
                    "P1"
                } else if seat.human {
                    "P2"
                } else {
                    "AI"
                };
                let n = if seat.human { 16 } else { 9 };
                button(
                    590.,
                    y,
                    if seat.human { 220. } else { 150. },
                    Rename(i),
                    format!("{role}   /   {}", name.chars().take(n).collect::<String>()),
                    editing.is_some(),
                );
                if seat.human {
                    button(816., y, 96., Team(i), format!("Team {}", seat.team), false);
                    button(918., y, 112., Race(i), format!("{:?}", seat.race), false);
                    button(
                        1036.,
                        y,
                        126.,
                        Handicap(i),
                        "Handicap".into(),
                        seat.handicap == Some(true),
                    );
                } else {
                    button(746., y, 80., Team(i), format!("Team {}", seat.team), false);
                    button(832., y, 95., Race(i), format!("{:?}", seat.race), false);
                    button(
                        933.,
                        y,
                        125.,
                        Difficulty(Some(i)),
                        format!("{:?}", seat.difficulty),
                        false,
                    );
                    button(
                        1064.,
                        y,
                        98.,
                        Tactics(Some(i)),
                        format!("{:?}", seat.tactics),
                        false,
                    );
                }
                if i > 0 {
                    button(1168., y, 55., Remove(i), "-".into(), false);
                }
            }
            if p.seats.len() < 32 {
                button(590., 565., 155., Add, "+   Add bot".into(), false);
            }
            button(
                749.,
                565.,
                94.,
                Difficulty(None),
                format!("{:?}", p.difficulty),
                false,
            );
            button(
                848.,
                565.,
                78.,
                Tactics(None),
                format!("{:?}", p.tactics),
                false,
            );
            if p.seats.len() > PER_PAGE {
                button(931., 565., 141., Prev, "<   Previous".into(), false);
                button(1078., 565., 145., Next, "Next   >".into(), false);
            }
        }
        4 => {
            let cfg = &p.economy;
            let base = lichenthrope::shop::Config::default();
            let options = [
                ("Share upgrades", cfg.shared, base.shared),
                ("Shop", cfg.shop, base.shop),
                ("Paid healing", cfg.healing, base.healing),
                ("Free upgrades", cfg.free_choices, base.free_choices),
                ("XP for damage", cfg.gain_damage, base.gain_damage),
                ("XP for kills", cfg.gain_kill, base.gain_kill),
                (
                    "XP at checkpoints",
                    cfg.gain_checkpoint,
                    base.gain_checkpoint,
                ),
                ("XP for rounds", cfg.gain_round, base.gain_round),
                ("XP for matches", cfg.gain_match, base.gain_match),
                ("Lose XP on hits", cfg.lose_damage, base.lose_damage),
                ("Lose XP on death", cfg.lose_death, base.lose_death),
            ];
            button(
                590.,
                151.,
                633.,
                Rule(4),
                format!(
                    "PvE progression    /    {}",
                    match p.progression {
                        Some(true) => "On",
                        Some(false) => "Off",
                        None if p.rules.is_some() => "From rules",
                        None => "Off (default)",
                    }
                ),
                p.progression == Some(true),
            );
            for (i, (label, value, default)) in options.into_iter().enumerate() {
                let on = value.unwrap_or(default);
                let text = if value.is_none() && p.rules.is_some() {
                    "From rules"
                } else if on {
                    "On"
                } else {
                    "Off"
                };
                button(
                    590. + 319. * (i % 2) as f32,
                    204. + 48. * (i / 2) as f32,
                    314.,
                    Economy(i),
                    format!("{label}    /    {text}"),
                    on && (value.is_some() || p.rules.is_none()),
                );
            }
            let timer = match cfg.timer_seconds {
                Some(-1) => "Unlimited".to_owned(),
                Some(n) => format!("{n} s"),
                None if p.rules.is_some() => "From rules".to_owned(),
                None => "20 s (default)".to_owned(),
            };
            button(
                909.,
                444.,
                314.,
                Economy(11),
                format!("Shop time    /    {timer}"),
                false,
            );
            button(
                590.,
                507.,
                633.,
                Economy(12),
                "Restore progression defaults from game or rules".to_owned(),
                false,
            );
            let (stats, scaling) = d.profiles.hud();
            for (i, (op, label, active)) in [
                (profiles::Op::StatsHud, "Stats HUD", stats),
                (profiles::Op::DifficultyHud, "Scaling HUD", scaling),
            ]
            .into_iter()
            .enumerate()
            {
                button(
                    590. + 319. * i as f32,
                    558.,
                    314.,
                    Profile(op),
                    format!("{}    /    {}", label, if active { "On" } else { "Off" }),
                    active,
                );
            }
        }
        5 => d.profiles.unlock_rows(|x, y, w, op, name, selected| {
            button(x, y, w, Profile(op), name, selected)
        }),
        3 => d.profiles.rows(&p.seats, |x, y, w, op, name, selected| {
            button(x, y, w, Profile(op), name, selected)
        }),
        6 => d.mods.rows(p, &mut button),
        _ => d.rules.buttons(p, &mut button),
    }
    button(590., 632., 207., Save, "F6   Save setup".into(), false);
    button(803., 632., 207., Restore, "F8   Load setup".into(), false);
    button(1016., 632., 207., Reset, "Reset".into(), false);
    a
}

fn levels(dir: &Path, depth: u8, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for file in entries.flatten() {
        let Ok(ty) = file.file_type() else { continue };
        let path = file.path();
        if ty.is_dir() && depth > 0 {
            levels(&path, depth - 1, out);
        }
        if ty.is_file() && path.extension().is_some_and(|x| x == "xml") {
            out.push(path);
        }
    }
}

fn variant(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.ends_with(".variant.json"))
}
pub fn map_name(path: &Path) -> String {
    if variant(path) {
        let name = path.file_name().unwrap().to_string_lossy();
        format!(
            "Variant    /    {}",
            name.trim_end_matches(".variant.json").replace('_', " ")
        )
    } else {
        path.file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .replace('_', " ")
    }
}
fn variants(dir: &Path, maps: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for item in entries.flatten() {
        let path = item.path();
        if item.file_type().is_ok_and(|t| t.is_file()) && variant(&path) {
            maps.push(path)
        }
    }
}
pub fn next_race(current: Race, reverse: bool) -> Race {
    let kinds = [Race::Rabbit, Race::Cat, Race::Dog, Race::Wolf, Race::Mouse];
    let start = kinds.iter().position(|r| *r == current).unwrap_or_default();
    kinds[(start + if reverse { 4 } else { 1 }) % 5]
}
impl Setup {
    pub fn select_mode(&mut self, mode: Mode) {
        let p = &mut self.preset;
        self.rules.mode(p, mode);
        if mode != p.mode && p.mode == Mode::Campaign {
            let mut old = self
                .story_roster
                .take()
                .unwrap_or_else(|| Preset::default().seats);
            std::mem::swap(&mut old, &mut p.seats);
            self.story_roster = Some(old);
            self.seat_page = 0;
        }
        if (mode == Mode::Survival) != (p.mode == Mode::Survival) {
            let mut slots = self.other_roster.take().unwrap_or_else(|| {
                if mode == Mode::Survival {
                    let mut v: Vec<_> = p.seats.iter().take(2).cloned().collect();
                    for a in &mut v {
                        a.team = 1;
                    }
                    v
                } else {
                    Preset::default().seats
                }
            });
            std::mem::swap(&mut slots, &mut p.seats);
            self.other_roster = Some(slots);
            self.seat_page = 0;
        }
        if mode != p.mode && mode == Mode::Campaign {
            let mut slots = self
                .story_roster
                .take()
                .unwrap_or_else(|| p.seats.iter().filter(|s| s.human).cloned().collect());
            for seat in &mut slots {
                seat.team = 1;
            }
            std::mem::swap(&mut slots, &mut p.seats);
            self.story_roster = Some(slots);
            self.seat_page = 0;
        }
        let scan = mode != p.mode && self.tab == 6 && self.open;
        p.mode = mode;
        if scan {
            self.mods.scan(p);
        }
    }
    pub fn maps(&mut self) {
        self.maps.clear();
        self.maps.extend(lichenthrope::mods::manifest::levels());
        variants(Path::new("variants"), &mut self.maps);
        if let Some(path) = &self.preset.map {
            self.maps.push(path.into());
        }
        if let Some(root) = lichenthrope::scenery::data() {
            levels(&root.join("Levels"), 3, &mut self.maps);
        }
        self.maps
            .sort_by(|a, b| variant(b).cmp(&variant(a)).then(a.cmp(b)));
        self.maps.dedup();
        self.search.update(&self.maps);
        self.page = self.page.min(self.pages() - 1);
    }
    pub fn results(&self) -> usize {
        if self.search.query.is_empty() {
            self.maps.len()
        } else {
            self.search.matches.len().min(self.maps.len())
        }
    }
    pub fn pages(&self) -> usize {
        self.results().div_ceil(MAP_ROWS).max(1)
    }
    pub fn searching(&self) -> bool {
        self.search.previous.is_some()
    }
    pub fn search_text(&self) -> Option<&str> {
        self.searching().then_some(self.search.query.as_str())
    }
    pub fn finish_search(&mut self) {
        self.search.previous = None;
    }
    pub fn map_folder(&self, i: usize) -> Option<String> {
        let path = self.maps.get(i.checked_sub(1)?)?;
        if variant(path) {
            return None;
        }
        let name = path.parent()?.file_name()?.to_string_lossy();
        let folder = if name.eq_ignore_ascii_case("Levels") {
            package_name(path)?
        } else {
            &name
        };
        Some(folder.replace('_', " ").chars().take(17).collect())
    }
    pub fn map_path(&self, i: usize) -> Option<String> {
        let path = self.maps.get(i.checked_sub(1)?)?;
        let file = path.file_name()?.to_string_lossy();
        let dir = directory(path);
        Some(if dir.is_empty() {
            file.into_owned()
        } else {
            format!("{dir}/{file}")
        })
    }
    fn edit_search(&mut self, messages: &[KeyboardInput]) {
        let mut changed = false;
        for key in messages.iter().filter(|k| k.state.is_pressed()) {
            match key.key_code {
                KeyCode::Escape => {
                    if let Some((query, page)) = self.search.previous.take() {
                        self.search.query = query;
                        self.search.update(&self.maps);
                        self.page = page.min(self.pages() - 1);
                    }
                    return;
                }
                KeyCode::Enter | KeyCode::NumpadEnter => {
                    self.finish_search();
                    break;
                }
                KeyCode::Backspace => changed |= self.search.query.pop().is_some(),
                KeyCode::Delete => {
                    self.search.query.clear();
                    changed = true;
                }
                _ => {
                    if let Some(t) = &key.text {
                        let available = 40usize.saturating_sub(self.search.query.chars().count());
                        let old = self.search.query.len();
                        self.search
                            .query
                            .extend(t.chars().filter(|ch| !ch.is_control()).take(available));
                        changed |= old != self.search.query.len();
                    }
                }
            }
        }
        if changed {
            self.search.update(&self.maps);
            self.page = 0;
        }
    }
    pub fn split(&self) -> bool {
        self.preset.seats.iter().skip(1).any(|s| s.human)
    }
    pub fn set_split(&mut self, on: bool) {
        if self.preset.mode == Mode::Campaign && self.preset.map.is_none() {
            if on && !self.split() && self.preset.seats.len() < 32 {
                self.preset.seats.insert(
                    1,
                    Seat {
                        human: true,
                        ..default()
                    },
                );
            } else if !on && self.preset.seats.get(1).is_some_and(|s| s.human) {
                self.preset.seats.remove(1);
            }
            return;
        }
        if self.preset.seats.len() == 1 && on {
            self.preset.seats.push(Seat::default());
        }
        for (i, slot) in self.preset.seats.iter_mut().enumerate().skip(1) {
            slot.human = on && i == 1;
        }
    }
    pub fn edit(&mut self, messages: &mut Vec<KeyboardInput>) -> bool {
        if self.searching() {
            self.edit_search(messages);
            return true;
        }
        let Some((index, name)) = &mut self.editing else {
            messages.clear();
            return false;
        };
        let mut cancel = false;
        for event in messages.iter().filter(|e| e.state.is_pressed()) {
            match event.key_code {
                KeyCode::Escape => {
                    cancel = true;
                    break;
                }
                KeyCode::Enter => {
                    self.preset.seats[*index].profile = name.trim().into();
                    cancel = true;
                    break;
                }
                KeyCode::Backspace => {
                    name.pop();
                }
                _ => {
                    if let Some(text) = &event.text {
                        for key in text.chars().filter(|k| !k.is_control()) {
                            if name.chars().count() < 16 && name.len() + key.len_utf8() <= 48 {
                                name.push(key);
                            }
                        }
                    }
                }
            }
        }
        if cancel {
            self.editing = None;
        }
        true
    }
    fn apply(&mut self, act: Control, reverse: bool, file: &str) -> Result<Option<String>, String> {
        let p = &mut self.preset;
        let sign = if reverse { -1 } else { 1 };
        use Control::*;
        match act {
            Page(i) => {
                self.profiles.back();
                self.tab = i;
                if i == 2 {
                    self.rules.refresh(p)?;
                } else if i == 6 {
                    self.mods.scan(p);
                }
            }
            Package(op) => {
                self.mods.apply(p, op);
                if matches!(op, packages::Op::Rescan) {
                    self.maps();
                }
            }
            Options(op) => return self.rules.apply(p, op, reverse),
            Prev if self.tab == 1 => self.seat_page = self.seat_page.saturating_sub(1),
            Next if self.tab == 1 => {
                self.seat_page = (self.seat_page + 1).min((p.seats.len() - 1) / PER_PAGE)
            }
            Prev => self.page = self.page.saturating_sub(1),
            Next => self.page = (self.page + 1).min(self.pages() - 1),
            Search if !reverse => {
                self.search.previous = Some((self.search.query.clone(), self.page))
            }
            Search | ClearSearch => {
                self.search = MapSearch::default();
                self.page = 0;
            }
            Story => {
                let next = p
                    .story
                    .unwrap_or(lichenthrope::lobby::Story::Overgrowth)
                    .cycle(reverse);
                next.manifest()?;
                p.story = Some(next);
                p.map = None;
            }
            Level(i) => {
                p.map = i
                    .checked_sub(1)
                    .map(|z| self.maps[z].to_string_lossy().into_owned())
            }
            Rename(i) => self.editing = Some((i, p.seats[i].profile.clone())),
            Team(_) if p.mode == Mode::Campaign && p.map.is_none() => {
                return Ok(Some("Story players share one team.".into()));
            }
            Team(i) => {
                p.seats[i].team = (p.seats[i].team as i32 - 1 + sign).rem_euclid(4) as u16 + 1
            }
            Race(i) => p.seats[i].race = next_race(p.seats[i].race, reverse),
            Profile(op) => return self.profiles.apply(&mut p.seats, op, reverse),
            Remove(i) => {
                p.seats.remove(i);
                self.seat_page = self.seat_page.min((p.seats.len() - 1) / PER_PAGE);
            }
            Add => {
                if p.seats.len() < 32 {
                    self.seat_page = p.seats.len() / PER_PAGE;
                    p.seats.push(Seat::default());
                }
            }
            Difficulty(None) => p.difficulty = p.difficulty.cycle(reverse, false),
            Tactics(None) => p.tactics = p.tactics.cycle(reverse, false),
            Difficulty(Some(i)) => {
                p.seats[i].difficulty = p.seats[i].difficulty.cycle(reverse, true)
            }
            Tactics(Some(i)) => p.seats[i].tactics = p.seats[i].tactics.cycle(reverse, true),
            Handicap(i) => p.seats[i].handicap = Some(!p.seats[i].handicap.unwrap_or(false)),
            Economy(i) => {
                let cfg = &mut p.economy;
                let base = lichenthrope::shop::Config::default();
                let toggle = |f: &mut Option<bool>, v: bool| *f = Some(!f.unwrap_or(v));
                match i {
                    0 => toggle(&mut cfg.shared, base.shared),
                    1 => toggle(&mut cfg.shop, base.shop),
                    2 => toggle(&mut cfg.healing, base.healing),
                    3 => toggle(&mut cfg.free_choices, base.free_choices),
                    4 => toggle(&mut cfg.gain_damage, base.gain_damage),
                    5 => toggle(&mut cfg.gain_kill, base.gain_kill),
                    6 => toggle(&mut cfg.gain_checkpoint, base.gain_checkpoint),
                    7 => toggle(&mut cfg.gain_round, base.gain_round),
                    8 => toggle(&mut cfg.gain_match, base.gain_match),
                    9 => toggle(&mut cfg.lose_damage, base.lose_damage),
                    10 => toggle(&mut cfg.lose_death, base.lose_death),
                    11 => {
                        let times = [0, 5, 10, 15, 20, 30, 45, 60, 90, 120, 180, -1];
                        let n = times
                            .iter()
                            .position(|&n| n == cfg.timer_seconds.unwrap_or(20))
                            .unwrap_or(4);
                        cfg.timer_seconds =
                            Some(times[(n as i32 + sign).rem_euclid(times.len() as i32) as usize]);
                    }
                    _ => {
                        *cfg = default();
                        p.progression = None;
                    }
                }
            }
            Rule(i) => {
                let flag = |v: Option<bool>| match v {
                    None => Some(!reverse),
                    Some(a) if a != reverse => Some(!a),
                    Some(_) => None,
                };
                let rate = |v: Option<i32>| {
                    let n = v.unwrap_or(100).saturating_add(sign * 10);
                    (30..=200).contains(&n).then_some(n)
                };
                match i {
                    0 => p.seed = p.seed.wrapping_add_signed(sign as i64),
                    1 => p.rounds = (p.rounds as i32 + sign).rem_euclid(11) as u16,
                    2 => p.limit = (p.limit + sign).rem_euclid(201),
                    3 => p.friendly_fire = flag(p.friendly_fire),
                    4 => p.progression = flag(p.progression),
                    5 => p.scaling = flag(p.scaling),
                    6 => p.gravity = rate(p.gravity),
                    7 => p.speed = rate(p.speed),
                    8 => p.damage = rate(p.damage),
                    9 => p.jump = rate(p.jump),
                    _ => {}
                }
            }
            Reset => {
                self.page = 0;
                self.search = MapSearch::default();
                *p = Preset::default();
                if self.tab == 6 {
                    self.mods.scan(p);
                }
                self.rules = default();
                self.other_roster = None;
                self.story_roster = None;
                self.seat_page = 0;
            }
            Save => {
                p.save(file)?;
                return Ok(Some(format!("Saved setup   /   {file}")));
            }
            Restore => {
                *p = Preset::load(file)?;
                if self.tab == 6 {
                    self.mods.scan(p);
                }
                self.rules = default();
                self.rules.refresh(p)?;
                self.other_roster = None;
                self.story_roster = None;
                self.seat_page = 0;
                return Ok(Some(format!("Restored setup   /   {file}")));
            }
        }
        Ok(None)
    }
}

pub fn input(
    c: &mut Client,
    keys: &ButtonInput<KeyCode>,
    mouse: &ButtonInput<MouseButton>,
    wheel: f32,
    time: &Time,
) -> bool {
    let pos = c.cursor.unwrap_or(Vec2::NEG_ONE);
    let click = mouse.just_pressed(MouseButton::Left);
    let reverse = mouse.just_pressed(MouseButton::Right);
    let d = &mut c.setup;
    if keys.just_pressed(KeyCode::Tab) || (click && toggle().contains(pos)) {
        d.open = !d.open;
        if d.open {
            d.maps();
            if d.tab == 6 {
                d.mods.scan(&d.preset);
            }
        }
        return true;
    }
    if !d.open {
        return false;
    }
    if keys.just_pressed(KeyCode::Escape) {
        if d.tab == 3 && d.profiles.back() {
            return true;
        }
        d.open = false;
        return true;
    }
    let action = if d.tab == 0
        && (keys.just_pressed(KeyCode::Slash)
            || (keys.just_pressed(KeyCode::KeyF)
                && keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight])))
    {
        Some(Control::Search)
    } else if keys.just_pressed(KeyCode::F6) {
        Some(Control::Save)
    } else if keys.just_pressed(KeyCode::F8) {
        Some(Control::Restore)
    } else if wheel != 0. && d.tab == 6 {
        Some(Control::Package(if wheel < 0. {
            packages::Op::Next
        } else {
            packages::Op::Previous
        }))
    } else if wheel != 0. && d.tab == 2 && d.rules.page == 3 {
        Some(Control::Options(if wheel < 0. {
            rules::Op::Next
        } else {
            rules::Op::Prev
        }))
    } else if wheel != 0. && d.tab <= 1 {
        Some(if wheel < 0. {
            Control::Next
        } else {
            Control::Prev
        })
    } else if wheel != 0. && matches!(d.tab, 3 | 5) {
        Some(Control::Profile(if wheel < 0. {
            profiles::Op::Next
        } else {
            profiles::Op::Prev
        }))
    } else if click || reverse {
        ui_buttons(d)
            .into_iter()
            .find(|(r, ..)| r.contains(pos))
            .map(|(_, id, ..)| id)
    } else {
        None
    };
    if let Some(id) = action {
        let file = format!("{}.setup.json", c.save);
        let result = d.apply(id, reverse, &file);
        c.selected = modes::ALL
            .iter()
            .position(|m| *m == d.preset.mode)
            .unwrap_or(0);
        match result {
            Ok(Some(msg)) | Err(msg) => c.notify(msg, time),
            Ok(None) => {}
        }
        return true;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn large_rosters_keep_the_correct_seat_id_across_pages() {
        let mut draft = Setup {
            tab: 1,
            ..default()
        };
        for _ in 0..7 {
            draft.apply(Control::Add, false, "").unwrap();
        }
        assert_eq!(draft.seat_page, 1);
        assert!(
            ui_buttons(&draft)
                .iter()
                .any(|(_, op, ..)| matches!(op, Control::Team(10)))
        );
        draft.apply(Control::Remove(10), false, "").unwrap();
        assert_eq!(draft.seat_page, 0);
    }
    #[test]
    fn user_variants_are_discovered_as_distinct_levels() {
        let dir = std::env::temp_dir().join(format!("lt-variants-test-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        for name in [
            "Temple.variant.json",
            "Temple.json",
            "Temple.variant.json.tmp",
        ] {
            fs::write(dir.join(name), b"{}").unwrap();
        }
        let mut maps = vec![];
        variants(&dir, &mut maps);
        assert_eq!(maps.len(), 1);
        assert_eq!(map_name(&maps[0]), "Variant    /    Temple");
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn economy_controls_override_only_selected_bundle_values() {
        let mut d = Setup::default();
        d.select_mode(Mode::Survival);
        d.apply(Control::Rule(4), false, "").unwrap();
        d.apply(Control::Handicap(1), false, "").unwrap();
        for i in [0, 2, 4, 5] {
            d.apply(Control::Economy(i), false, "").unwrap();
        }
        for _ in 0..5 {
            d.apply(Control::Economy(11), true, "").unwrap();
        }
        let json = serde_json::to_string(&d.preset).unwrap();
        let loaded: Preset = serde_json::from_str(&json).unwrap();
        let mut rules = lichenthrope::shop::Config {
            free_choices: true,
            ..default()
        };
        loaded.apply_economy(&mut rules).unwrap();
        assert!(rules.free_choices && rules.healing && rules.gain_kill);
        assert!(!rules.shared && !rules.gain_damage);
        assert_eq!(rules.timer_seconds, None);
        assert!(rules.handicaps.contains(&2));
        let s = loaded.build(Arena::training()).unwrap();
        assert!(s.rules.progression && s.rules.economy.healing);
        assert!(!s.rules.economy.free_choices);
    }

    fn key(code: KeyCode, text: &str) -> KeyboardInput {
        KeyboardInput {
            key_code: code,
            logical_key: bevy::input::keyboard::Key::Character(text.into()),
            state: bevy::input::ButtonState::Pressed,
            text: Some(text.into()),
            repeat: false,
            window: Entity::PLACEHOLDER,
        }
    }

    #[test]
    fn search_selects_the_exact_map_and_preserves_variants() {
        let mut draft = Setup {
            maps: vec![
                "variants/High_Temple.variant.json".into(),
                "Data/Levels/valley/high_temple.xml".into(),
                "Data/Levels/parkour/High_Temple.xml".into(),
                "Data/Mods/Hero/Data/Levels/High_Temple.xml".into(),
            ],
            ..default()
        };
        draft.apply(Control::Search, false, "").unwrap();
        draft.edit(&mut vec![key(KeyCode::KeyH, "high temple")]);
        assert_eq!(draft.results(), 4);
        draft.edit(&mut vec![
            key(KeyCode::KeyP, " PARKOUR"),
            key(KeyCode::Enter, ""),
        ]);
        assert_eq!(draft.results(), 1);
        assert!(!draft.searching());
        let level = ui_buttons(&draft)
            .into_iter()
            .find(|(_, op, ..)| matches!(op,Control::Level(i) if *i>0))
            .unwrap()
            .1;
        draft.apply(level, false, "").unwrap();
        assert_eq!(
            draft.preset.map.as_deref(),
            Some("Data/Levels/parkour/High_Temple.xml")
        );
        draft.apply(Control::Search, false, "").unwrap();
        draft.edit(&mut vec![
            key(KeyCode::Delete, ""),
            key(KeyCode::KeyV, "Variant temple"),
        ]);
        assert!(
            ui_buttons(&draft)
                .iter()
                .any(|(_, op, name, _)| matches!(op, Control::Level(1))
                    && name.starts_with("Variant"))
        );
        draft.edit(&mut vec![
            key(KeyCode::Delete, ""),
            key(KeyCode::KeyH, "Hero/High"),
        ]);
        assert_eq!(draft.search.matches, [3]);
        draft.edit(&mut vec![key(KeyCode::Escape, "")]);
        assert_eq!(draft.search.matches, [2]);
        draft.apply(Control::ClearSearch, false, "").unwrap();
        assert_eq!(draft.results(), 4);
        assert_eq!(
            draft.preset.map.as_deref(),
            Some("Data/Levels/parkour/High_Temple.xml")
        );
    }

    #[test]
    fn filter_paginates_without_losing_selection_or_page_on_escape() {
        let mut draft = Setup {
            maps: (0..100)
                .map(|i| PathBuf::from(format!("Data/Levels/Maze{i}.xml")))
                .collect(),
            page: 4,
            ..default()
        };
        draft.apply(Control::Search, false, "").unwrap();
        draft.edit(&mut vec![key(KeyCode::KeyX, "xyz")]);
        assert_eq!((draft.page, draft.pages(), draft.results()), (0, 1, 0));
        draft.edit(&mut vec![key(KeyCode::Escape, "")]);
        assert_eq!((draft.page, draft.pages(), draft.results()), (4, 12, 100));
        draft.apply(Control::Search, false, "").unwrap();
        draft.edit(&mut vec![
            key(KeyCode::Digit1, "Maze1"),
            key(KeyCode::NumpadEnter, ""),
        ]);
        assert_eq!((draft.page, draft.pages(), draft.results()), (0, 2, 11));
        draft.apply(Control::Next, false, "").unwrap();
        draft.apply(Control::Next, false, "").unwrap();
        assert_eq!(draft.page, 1);
        assert_eq!(
            ui_buttons(&draft)
                .iter()
                .filter_map(|(_, op, ..)| if let Control::Level(i) = op {
                    Some(*i)
                } else {
                    None
                })
                .collect::<Vec<_>>(),
            vec![0, 19, 20]
        );
    }
}
