//! Local preferences. Session setup copies the name and race into seats.
//! Only local profile edits and confirmed live milestones write to the catalog.
use super::*;
use bevy::input::keyboard::KeyboardInput;
use lichenthrope::cosmetics::{COLLECTIONS, Wardrobe};
use lichenthrope::lobby::{
    Seat,
    room::{Identity, Room},
};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::ErrorKind,
    path::Path,
};

#[derive(Default, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Catalog {
    #[serde(default)]
    hud_stats: bool,
    #[serde(default)]
    hud_difficulty: bool,
    primary: Option<String>,
    players: BTreeMap<String, Race>,
    #[serde(default)]
    cosmetic: bool,
    #[serde(default)]
    upgrades: bool,
    #[serde(default)]
    progress: BTreeMap<String, Progress>,
}
impl Catalog {
    fn race(&self, name: &str) -> Race {
        if (self.cosmetic || self.upgrades)
            && let Some(r) = self.progress.get(name).and_then(|p| p.race)
        {
            return r;
        }
        self.players[name]
    }
}
#[derive(Default)]
pub struct Profiles {
    data: Catalog,
    path: PathBuf,
    blocked: Option<String>,
    pub editing: Option<(Option<String>, String)>,
    confirm: Option<String>,
    page: usize,
    closet: Option<(usize, usize)>,
    live: Option<Live>,
}
#[derive(Clone, Copy)]
pub enum Op {
    StatsHud,
    DifficultyHud,
    New,
    ToggleCosmetic,
    ToggleUpgrades,
    Tint(usize),
    Style(usize),
    NextStyle(usize),
    Back,
    Category(usize),
    Look(usize),
    Roll(usize, bool),
    Rename(usize),
    Remove(usize),
    Primary(usize),
    Race(usize),
    Pick(usize, usize),
    Prev,
    Next,
}
const PAGE: usize = 9;

pub(super) fn catalog_file() -> PathBuf {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .or_else(|| std::env::var_os("APPDATA"))
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
        .unwrap_or_default();
    base.join("lichenthrope/profiles.json")
}

fn load(path: &Path) -> Result<Catalog, String> {
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Catalog::default()),
        Err(e) => return Err(e.to_string()),
    };
    let d: Catalog = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    if d.players.keys().any(|n| !valid(n))
        || d.primary
            .as_ref()
            .is_some_and(|n| !d.players.contains_key(n))
    {
        return Err("Invalid profile catalog".to_owned());
    }
    Ok(d)
}
fn valid(n: &str) -> bool {
    !n.is_empty()
        && n.trim() == n
        && n.chars().count() <= 16
        && n.len() <= 48
        && !n.chars().any(char::is_control)
}
impl Profiles {
    pub(super) fn open(path: PathBuf) -> Self {
        let mut p = Self { path, ..default() };
        match load(&p.path) {
            Ok(d) => p.data = d,
            Err(e) => p.blocked = Some(e),
        }
        p
    }
    fn store(&mut self, d: Catalog) -> Result<(), String> {
        if let Some(e) = &self.blocked {
            return Err(format!("Profiles unavailable. {e}"));
        }
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?
        }
        let json = serde_json::to_vec_pretty(&d).map_err(|e| e.to_string())?;
        let temp = self
            .path
            .with_extension(format!("{}.tmp", std::process::id()));
        fs::write(&temp, json)
            .and_then(|_| fs::rename(&temp, &self.path))
            .map_err(|e| e.to_string())?;
        self.data = d;
        self.page = self
            .page
            .min(self.data.players.len().saturating_sub(1) / PAGE);
        Ok(())
    }
    pub fn default_seat(&self, seat: &mut Seat) {
        if let Some(key) = self.data.primary.as_ref() {
            seat.profile = key.clone();
            seat.race = self.data.race(key);
        }
    }
    pub fn rows(&self, seats: &[Seat], mut add: impl FnMut(f32, f32, f32, Op, String, bool)) {
        use Op::*;
        if self.closet.is_some() {
            return self.wardrobe_rows(&mut add);
        }
        for (index, name) in self
            .data
            .players
            .keys()
            .enumerate()
            .skip(self.page * PAGE)
            .take(PAGE)
        {
            let y = 151. + (index % PAGE) as f32 * 41.;
            let race = self.data.race(name);
            let chosen = |player: usize| {
                seats
                    .get(player)
                    .is_some_and(|s| s.human && &s.profile == name)
            };
            let primary = self.data.primary.as_ref() == Some(name);
            let confirm = self.confirm.as_ref() == Some(name);
            add(
                590.,
                y,
                148.,
                Rename(index),
                name.chars().take(12).collect(),
                false,
            );
            add(744., y, 73., Race(index), format!("{race:?}"), false);
            add(823., y, 65., Style(index), "Style".into(), false);
            add(894., y, 100., Primary(index), "Primary".into(), primary);
            add(1000., y, 56., Pick(index, 0), "P1".into(), chosen(0));
            add(1062., y, 56., Pick(index, 1), "P2".into(), chosen(1));
            add(
                1124.,
                y,
                99.,
                Remove(index),
                if confirm { "Confirm" } else { "Delete" }.into(),
                confirm,
            );
        }
        let name = if let Some((_, name)) = &self.editing {
            format!("Name   /   {name}_")
        } else {
            "+   New profile".into()
        };
        add(590., 532., 321., New, name, self.editing.is_some());
        add(917., 532., 148., Prev, "<   Previous".into(), false);
        add(1071., 532., 152., Next, "Next   >".into(), false);
    }
    pub fn back(&mut self) -> bool {
        self.closet.take().is_some()
    }
    fn wardrobe_rows(&self, add: &mut impl FnMut(f32, f32, f32, Op, String, bool)) {
        let Some((i, group)) = self.closet else {
            return;
        };
        let key = self.name(i);
        let empty = Progress::default();
        let progress = self.data.progress.get(&key).unwrap_or(&empty);
        let metagame = self.data.cosmetic;
        let tint = progress.active_tint(metagame);
        let tint = if tint.is_empty() { "Natural" } else { tint };
        add(590., 151., 118., Op::Back, "<   Back".into(), false);
        add(
            714.,
            151.,
            225.,
            Op::NextStyle(i),
            format!(
                "{}   /   {} tokens   >",
                key.chars().take(10).collect::<String>(),
                progress.tokens
            ),
            false,
        );
        add(
            945.,
            151.,
            129.,
            Op::Tint(i),
            format!("Dye   {tint}"),
            false,
        );
        add(
            1080.,
            151.,
            143.,
            Op::Roll(i, true),
            "Roll cosmetic".into(),
            metagame && progress.tokens > 0,
        );
        for (j, c) in COLLECTIONS.iter().enumerate() {
            add(
                590.,
                196. + j as f32 * 41.,
                118.,
                Op::Category(j),
                c.name.to_owned(),
                j == group,
            );
        }
        let collection = &COLLECTIONS[group];
        let current = progress.wardrobe(metagame).selected(collection).id;
        for (j, look) in collection.looks.iter().enumerate() {
            let x = 714. + (j % 3) as f32 * 171.;
            let y = 196. + (j / 3) as f32 * 183.;
            add(
                x,
                y,
                165.,
                Op::Look(j),
                look.name.into(),
                current == look.id,
            );
        }
    }
    pub fn look(&self, j: usize) -> Option<(&'static lichenthrope::cosmetics::Look, bool)> {
        let (i, group) = self.closet?;
        let l = COLLECTIONS.get(group)?.looks.get(j)?;
        let name = self.data.players.keys().nth(i)?;
        Some((
            l,
            j > 0
                && self.data.cosmetic
                && self
                    .data
                    .progress
                    .get(name)
                    .is_none_or(|p| !p.dyes.contains(l.id)),
        ))
    }
    pub fn help(&self) -> &str {
        if self.blocked.is_some() {
            "Cannot read profiles.json. The existing file is protected."
        } else if self.closet.is_some() {
            if self.data.cosmetic {
                "Equipped by race and item. Roll a cosmetic to unlock another card or dye."
            } else {
                "Choose an outfit for each race and a finish for each shop purchase."
            }
        } else if self.editing.is_some() {
            "Enter saves the name. Esc cancels."
        } else if self.confirm.is_some() {
            "Click Confirm again to permanently delete this local profile."
        } else {
            "Select P1 or P2 to assign. Select again for Guest. Click a name to edit."
        }
    }
    fn name(&self, i: usize) -> String {
        self.data
            .players
            .keys()
            .nth(i)
            .expect("catalog row")
            .clone()
    }
    pub fn hud(&self) -> (bool, bool) {
        (self.data.hud_stats, self.data.hud_difficulty)
    }
    pub fn apply(
        &mut self,
        seats: &mut Vec<Seat>,
        op: Op,
        reverse: bool,
    ) -> Result<Option<String>, String> {
        use Op::*;
        let mut d = self.data.clone();
        let confirm = self.confirm.take();
        match op {
            StatsHud | DifficultyHud => {
                if matches!(op, StatsHud) {
                    d.hud_stats = !d.hud_stats
                } else {
                    d.hud_difficulty = !d.hud_difficulty
                }
                self.store(d)?;
            }
            ToggleCosmetic | ToggleUpgrades => {
                if matches!(op, ToggleCosmetic) {
                    d.cosmetic = !d.cosmetic;
                } else {
                    d.upgrades = !d.upgrades;
                }
                if d.cosmetic || d.upgrades {
                    for (key, &race) in &d.players {
                        d.progress
                            .entry(key.clone())
                            .or_default()
                            .race
                            .get_or_insert(race);
                    }
                }
                self.store(d)?;
                for s in seats
                    .iter_mut()
                    .filter(|s| s.human && self.data.players.contains_key(&s.profile))
                {
                    s.race = self.data.race(&s.profile);
                }
            }
            Style(i) => {
                let race = d.race(&self.name(i));
                self.closet = Some((
                    i,
                    COLLECTIONS
                        .iter()
                        .position(|c| c.category == lichenthrope::cosmetics::Category::Outfit(race))
                        .unwrap_or(0),
                ));
            }
            NextStyle(i) => {
                let n = d.players.len();
                let j = (i + if reverse { n - 1 } else { 1 }) % n;
                self.page = j / PAGE;
                if let Some((id, _)) = self.closet.as_mut() {
                    *id = j;
                }
            }
            Back => {
                self.closet = None;
            }
            Category(j) => {
                if let Some((_, group)) = self.closet.as_mut().filter(|_| j < COLLECTIONS.len()) {
                    *group = j;
                }
            }
            Look(j) => {
                let Some((i, group)) = self.closet else {
                    return Ok(None);
                };
                let Some((l, locked)) = self.look(j) else {
                    return Ok(None);
                };
                if locked {
                    return Err(
                        "Locked. Spend a token on Roll cosmetic to unlock new looks.".into(),
                    );
                }
                let p = d.progress.entry(self.name(i)).or_default();
                let choices = if d.cosmetic {
                    &mut p.earned
                } else {
                    &mut p.unrestricted
                };
                choices.set(&COLLECTIONS[group], l);
                self.store(d)?;
            }
            Tint(i) => {
                let key = self.name(i);
                let progress = d.progress.entry(key).or_default();
                let mut choices: Vec<_> = DYES
                    .iter()
                    .map(|(n, ..)| *n)
                    .filter(|&n| !d.cosmetic || progress.dyes.contains(n))
                    .collect();
                choices.insert(0, "");
                let current = if d.cosmetic {
                    &mut progress.tint
                } else {
                    &mut progress.freestyle
                };
                let pos = choices
                    .iter()
                    .position(|n| *n == *current)
                    .unwrap_or_default();
                let delta = if reverse { choices.len() - 1 } else { 1 };
                *current = choices[(pos + delta) % choices.len()].to_owned();
                self.store(d)?;
            }
            Roll(i, dye) => {
                if !(if dye { d.cosmetic } else { d.upgrades }) {
                    return Err(if dye {
                        "Enable cosmetic progression under Setup → Unlocks first."
                    } else {
                        "Enable upgrade progression under Setup → Unlocks first."
                    }
                    .into());
                }
                let key = self.name(i);
                let progress = d.progress.entry(key.clone()).or_default();
                let (item, tier) = progress.roll(&key, dye)?;
                self.store(d)?;
                if dye
                    && let Some((_, current)) = &mut self.closet
                    && let Some(group) = COLLECTIONS
                        .iter()
                        .position(|c| c.looks.iter().any(|l| l.name == item))
                {
                    *current = group;
                }
                return Ok(Some(format!(
                    "Unlocked {item}    /    {}",
                    ["Common", "Uncommon", "Rare", "Epic", "Legendary"][tier as usize]
                )));
            }
            Prev | Next => {
                let reverse = matches!(op, Prev);
                if let Some((_, group)) = &mut self.closet {
                    *group = (*group + if reverse { COLLECTIONS.len() - 1 } else { 1 })
                        % COLLECTIONS.len();
                } else {
                    self.page = if reverse {
                        self.page.saturating_sub(1)
                    } else {
                        (self.page + 1).min(d.players.len().saturating_sub(1) / PAGE)
                    }
                }
            }
            New => self.editing = Some((None, String::new())),
            Rename(i) => {
                let n = self.name(i);
                self.editing = Some((Some(n.clone()), n))
            }
            Primary(i) => {
                let key = self.name(i);
                d.primary = Some(key);
                self.store(d)?;
                self.default_seat(&mut seats[0]);
            }
            Remove(i) => {
                let key = self.name(i);
                if confirm != Some(key.clone()) {
                    self.confirm = Some(key);
                    return Ok(None);
                }
                d.players.remove(&key);
                d.progress.remove(&key);
                if d.primary.as_ref() == Some(&key) {
                    d.primary = d.players.keys().next().cloned()
                }
                self.store(d)?;
                for seat in seats.iter_mut().filter(|s| s.human && s.profile == key) {
                    seat.profile.clear();
                    seat.race = super::Race::Rabbit;
                }
            }
            Race(i) => {
                let key = self.name(i);
                let next = setup::next_race(d.race(&key), reverse);
                if d.cosmetic || d.upgrades {
                    d.progress.entry(key.clone()).or_default().race = Some(next);
                } else {
                    d.players.insert(key.clone(), next);
                }
                self.store(d)?;
                for seat in seats.iter_mut().filter(|s| s.human && s.profile == key) {
                    seat.race = next
                }
            }
            Pick(i, target) => {
                let key = self.name(i);
                if target >= seats.len() {
                    seats.push(Seat::default())
                }
                let already = seats[target].profile == key && seats[target].human;
                for (i, s) in seats.iter_mut().enumerate() {
                    if s.human && s.profile == key {
                        s.profile.clear();
                        s.race = super::Race::Rabbit
                    }
                    if target == 1 && i > 1 {
                        s.human = false
                    }
                }
                let seat = &mut seats[target];
                seat.human = true;
                if !already {
                    seat.profile = key.clone();
                    seat.race = d.race(&key)
                }
            }
        }
        Ok(None)
    }
    fn rename(&mut self, seats: &mut [Seat], old: Option<String>, new: &str) -> Result<(), String> {
        let mut d = self.data.clone();
        let name = new.trim().to_string();
        if !valid(&name) {
            return Err("Choose a name of 1–16 characters".into());
        }
        if d.players
            .keys()
            .any(|n| Some(n) != old.as_ref() && n.eq_ignore_ascii_case(&name))
        {
            return Err("That profile name is already in use".into());
        }
        let race = old
            .as_ref()
            .and_then(|n| d.players.remove(n))
            .unwrap_or_default();
        d.players.insert(name.clone(), race);
        if let Some(old) = &old
            && let Some(v) = d.progress.remove(old)
        {
            d.progress.insert(name.clone(), v);
        }
        let first = self.data.players.is_empty();
        if d.primary.is_none() || d.primary == old {
            d.primary = Some(name.clone())
        }
        self.store(d)?;
        self.page = self
            .data
            .players
            .keys()
            .position(|n| n == &name)
            .unwrap_or_default()
            / PAGE;
        for s in seats
            .iter_mut()
            .filter(|s| s.human && Some(&s.profile) == old.as_ref())
        {
            s.profile = name.clone()
        }
        if first {
            self.default_seat(&mut seats[0])
        }
        self.editing = None;
        Ok(())
    }
    pub fn type_name(
        &mut self,
        messages: &[KeyboardInput],
        seats: &mut [Seat],
    ) -> Result<(), String> {
        let Some((old, name)) = &mut self.editing else {
            return Ok(());
        };
        for event in messages.iter().filter(|e| e.state.is_pressed()) {
            match event.key_code {
                KeyCode::Escape => {
                    self.editing = None;
                    return Ok(());
                }
                KeyCode::Enter => {
                    let (old, name) = (old.clone(), name.clone());
                    return self.rename(seats, old, &name);
                }
                KeyCode::Backspace => {
                    name.pop();
                }
                _ => {
                    if let Some(text) = &event.text {
                        for k in text.chars().filter(|k| !k.is_control()) {
                            if name.chars().count() < 16 && name.len() + k.len_utf8() <= 48 {
                                name.push(k)
                            }
                        }
                    }
                }
            }
        }
        Ok(())
    }
}

impl setup::Setup {
    pub fn load_profiles(&mut self, autoselect: bool) {
        self.profiles = Profiles::open(catalog_file());
        if autoselect {
            self.profiles.default_seat(&mut self.preset.seats[0])
        }
    }
}

// Local, presentation-only data. The only causal output is the union of
// available upgrade names explicitly frozen into a new game's rules.
const DYES: [(&str, u8, [u8; 3]); 10] = [
    ("Clay", 0, [196, 120, 84]),
    ("Moss", 0, [151, 180, 96]),
    ("Slate", 0, [126, 157, 185]),
    ("Teal", 1, [53, 192, 182]),
    ("Rose", 1, [242, 133, 141]),
    ("Amber", 1, [241, 179, 57]),
    ("Indigo", 2, [115, 101, 224]),
    ("Frost", 2, [159, 230, 253]),
    ("Orchid", 3, [229, 105, 248]),
    ("Ember", 4, [255, 73, 31]),
];

#[derive(Default, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Progress {
    tokens: u32,
    stages: u32,
    runs: BTreeMap<String, u32>,
    upgrades: BTreeSet<String>,
    dyes: BTreeSet<String>,
    tint: String,
    freestyle: String,
    unrestricted: Wardrobe,
    earned: Wardrobe,
    race: Option<Race>,
}
impl Progress {
    fn wardrobe(&self, cosmetic: bool) -> Wardrobe {
        if !cosmetic {
            let mut clean = Wardrobe::default();
            for c in COLLECTIONS {
                let look = self.unrestricted.selected(c);
                if look.id != c.looks[0].id {
                    clean.set(c, look)
                }
            }
            return clean;
        }
        let mut result = Wardrobe::default();
        for c in COLLECTIONS {
            let l = self.earned.selected(c);
            if self.dyes.contains(l.id) {
                result.set(c, l)
            }
        }
        result
    }
    fn active_tint(&self, cosmetic: bool) -> &str {
        if !cosmetic {
            &self.freestyle
        } else if self.dyes.contains(&self.tint) {
            &self.tint
        } else {
            ""
        }
    }
    fn bank(&mut self, run: &str, baseline: u32, current: u32) -> u32 {
        let seen = self.runs.entry(run.to_owned()).or_default();
        let delta = current.saturating_sub((*seen).max(baseline));
        *seen = (*seen).max(current);
        self.stages = self.stages.saturating_add(delta);
        let earned = self.stages / 10;
        self.stages %= 10;
        self.tokens = self.tokens.saturating_add(earned);
        earned
    }
    fn roll(&mut self, player: &str, dye: bool) -> Result<(&'static str, u8), String> {
        if self.tokens == 0 {
            return Err("Earn a token by completing ten stages".into());
        }
        let choices = if dye {
            DYES.iter()
                .map(|&(name, tier, _)| (name, tier))
                .chain(
                    COLLECTIONS
                        .iter()
                        .flat_map(|c| c.looks[1..].iter().map(|l| (l.id, l.rarity))),
                )
                .collect()
        } else {
            lichenthrope::shop::unlocks()
        };
        let owned = if dye {
            &mut self.dyes
        } else {
            &mut self.upgrades
        };
        let mut total = 0u64;
        let mut pool = Vec::new();
        for (name, tier) in choices {
            if owned.contains(name) {
                continue;
            }
            total += 1u64 << ((4 - tier.min(4)) * 5);
            pool.push((name, tier, total));
        }
        if pool.is_empty() {
            return Err("Everything in this category is unlocked".into());
        }
        let hash = blake3::hash(format!("{player}/{dye}/{}", owned.len()).as_bytes());
        let pick = u64::from_le_bytes(hash.as_bytes()[..8].try_into().unwrap()) % total;
        let (name, tier, _) = pool[pool.partition_point(|x| x.2 <= pick)];
        owned.insert(name.to_string());
        self.tokens -= 1;
        if dye {
            for c in COLLECTIONS {
                if let Some(l) = c.looks.iter().find(|l| l.id == name) {
                    self.earned.set(c, l);
                    return Ok((l.name, tier));
                }
            }
            self.tint = name.to_string();
        }
        Ok((name, tier))
    }
}

struct Live {
    run: String,
    // The baseline excludes the prefix that was already present on disk.
    players: Vec<(Id, String, u32)>,
}
impl Profiles {
    /// The menu mannequin follows the first seat without copying wallets or
    /// reward history into every presentation frame.
    pub fn preview(&self, seat: &Seat) -> Option<(&'static str, Option<[u8; 3]>)> {
        self.data.players.get(&seat.profile)?;
        let c = COLLECTIONS
            .iter()
            .find(|c| c.category == lichenthrope::cosmetics::Category::Outfit(seat.race))?;
        let Some(p) = self.data.progress.get(&seat.profile) else {
            return Some((c.looks[0].id, None));
        };
        let look = if self.data.cosmetic {
            let l = p.earned.selected(c);
            if p.dyes.contains(l.id) {
                l
            } else {
                &c.looks[0]
            }
        } else {
            p.unrestricted.selected(c)
        };
        Some((
            look.id,
            DYES.iter()
                .find(|(n, ..)| *n == p.active_tint(self.data.cosmetic))
                .map(|v| v.2),
        ))
    }
    pub fn identity(&self, seat: &Seat) -> Identity {
        let mut id = Identity {
            name: seat.profile.clone(),
            ..default()
        };
        if self.data.players.contains_key(&seat.profile) {
            id.wardrobe = Some(default());
        }
        if let Some(p) = self.data.progress.get(&seat.profile) {
            id.wardrobe = Some(p.wardrobe(self.data.cosmetic));
            id.tint = DYES
                .iter()
                .find(|(n, ..)| *n == p.active_tint(self.data.cosmetic))
                .map(|v| v.2);
            id.unlocks = p.upgrades.clone();
        }
        id
    }
    pub fn begin(&self, mut s: Snapshot, seats: &[Seat], room: Option<&Room>) -> Timeline {
        s.rules.host = room.and_then(|r| r.slots.iter().find(|s| s.owner == Some(0)).map(|s| s.id));
        let mut tints = BTreeMap::new();
        let mut outfits = BTreeMap::new();
        let mut unlocked = BTreeSet::new();
        for (i, seat) in seats.iter().enumerate().filter(|(_, s)| s.human) {
            let chosen = room
                .and_then(|r| r.slots.get(i))
                .and_then(|slot| slot.visitor.clone())
                .unwrap_or_else(|| self.identity(seat));
            if let Some(tint) = chosen.tint {
                tints.insert(i as Id + 1, tint);
            }
            if let Some(choices) = chosen.wardrobe {
                outfits.insert(i as Id + 1, choices);
            }
            unlocked.extend(chosen.unlocks);
        }
        if self.data.upgrades && lichenthrope::shop::enabled(&s) {
            s.rules.economy.unlocked = Some(unlocked);
        }
        let mut t = Timeline::with_seats(s, seats);
        // This is a local ledger key, never an RNG input or checksum field.
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let key = blake3::hash(format!("{stamp}/{}", std::process::id()).as_bytes());
        t.annotate_styles(key.as_bytes()[..16].try_into().unwrap(), tints, outfits);
        t
    }
    pub fn unlock_rows(&self, mut add: impl FnMut(f32, f32, f32, Op, String, bool)) {
        use Op::*;
        add(
            590.,
            151.,
            314.,
            ToggleCosmetic,
            "Cosmetic progression".into(),
            self.data.cosmetic,
        );
        add(
            909.,
            151.,
            314.,
            ToggleUpgrades,
            "Non-cosmetic progression".into(),
            self.data.upgrades,
        );
        for (i, name) in self
            .data
            .players
            .keys()
            .enumerate()
            .skip(self.page * PAGE)
            .take(PAGE)
        {
            let y = 194. + (i % PAGE) as f32 * 40.;
            let empty = Progress::default();
            let p = self.data.progress.get(name).unwrap_or(&empty);
            let tint = p.active_tint(self.data.cosmetic);
            let tint = if tint.is_empty() { "Natural" } else { tint };
            add(
                590.,
                y,
                207.,
                Rename(i),
                format!(
                    "{}   /   {} token{}",
                    name.chars().take(10).collect::<String>(),
                    p.tokens,
                    if p.tokens == 1 { "" } else { "s" }
                ),
                false,
            );
            add(802., y, 112., Tint(i), tint.to_owned(), false);
            add(
                919.,
                y,
                139.,
                Roll(i, true),
                "Roll cosmetic".into(),
                self.data.cosmetic && p.tokens > 0,
            );
            add(
                1063.,
                y,
                160.,
                Roll(i, false),
                format!("Roll upgrade   {}", p.upgrades.len()),
                self.data.upgrades && p.tokens > 0,
            );
        }
        let label = if let Some((_, name)) = &self.editing {
            format!("Name   /   {name}_")
        } else {
            "+   New profile".to_owned()
        };
        add(590., 556., 314., New, label, self.editing.is_some());
        add(909., 556., 153., Prev, "<   Previous".into(), false);
        add(1068., 556., 155., Next, "Next   >".into(), false);
    }
}

pub fn bind(c: &mut Client) {
    c.setup.profiles.live = None;
    if c.screen != Screen::Play
        || !lichenthrope::shop::enabled(c.state())
        || !(c.setup.profiles.data.upgrades || c.setup.profiles.data.cosmetic)
    {
        return;
    }
    let t = c.timeline();
    let Some(key) = t.run() else {
        return;
    };
    let mut players = Vec::new();
    for (index, id) in [Some(c.actor), c.partner].into_iter().flatten().enumerate() {
        let profile = if matches!(c.session, Match::Peer(_)) {
            c.setup
                .preset
                .seats
                .iter()
                .filter(|s| s.human)
                .nth(index)
                .map_or("", |s| s.profile.as_str())
        } else {
            t.profile(id)
        };
        if !c.setup.profiles.data.players.contains_key(profile) {
            continue;
        }
        let baseline = t
            .state()
            .progression
            .stages
            .get(&id)
            .copied()
            .unwrap_or_default();
        players.push((id, profile.to_string(), baseline));
    }
    if !players.is_empty() {
        c.setup.profiles.live = Some(Live {
            run: blake3::hash(&key).to_hex().to_string(),
            players,
        });
    }
}

pub fn settle(c: &mut Client, time: &Time) {
    let Some(live) = &c.setup.profiles.live else {
        return;
    };
    if !matches!(c.screen, Screen::Play | Screen::Finished) {
        return;
    }
    let confirmed = match &c.session {
        Match::Local(t) => t.state().tick,
        Match::Peer(p) => p.rollback().confirmed(),
    };
    let stages = c.timeline().stages(confirmed);
    if !live
        .players
        .iter()
        .any(|(id, _, n)| stages.get(id).is_some_and(|v| v > n))
    {
        return;
    }
    let mut data = c.setup.profiles.data.clone();
    let mut players = live.players.clone();
    let mut earned = 0;
    for (id, key, baseline) in &mut players {
        let current = stages.get(id).copied().unwrap_or_default();
        if current > *baseline {
            earned += data
                .progress
                .entry(key.clone())
                .or_default()
                .bank(&live.run, *baseline, current);
            *baseline = current;
        }
    }
    match c.setup.profiles.store(data) {
        Ok(()) => {
            c.setup.profiles.live.as_mut().unwrap().players = players;
            if earned > 0 {
                c.notify(
                    format!("Earned {earned} token(s)   /   Setup → Unlocks"),
                    time,
                );
            }
        }
        Err(e) => {
            c.setup.profiles.live = None;
            c.notify(format!("Profile rewards unavailable. {e}"), time);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hud_settings_have_local_defaults_and_survive_reopening() {
        let path = std::env::temp_dir().join(format!("lt-{}-hud.json", std::process::id()));
        let mut p = Profiles::open(path.clone());
        assert_eq!(p.hud(), (false, false));
        let mut seats = vec![Seat::default()];
        p.apply(&mut seats, Op::StatsHud, false).unwrap();
        p.apply(&mut seats, Op::DifficultyHud, false).unwrap();
        let mut p = Profiles::open(path.clone());
        assert_eq!(p.hud(), (true, true));
        p.apply(&mut seats, Op::StatsHud, false).unwrap();
        assert_eq!(p.hud(), (false, true));
        assert_eq!(seats, vec![Seat::default()]);
        fs::remove_file(path).unwrap();
    }
    #[test]
    fn primary_rename_assign_and_delete() {
        let path = std::env::temp_dir().join(format!("lt-{}-profiles.json", std::process::id()));
        let mut p = Profiles::open(path.clone());
        let mut slots = vec![Seat {
            human: true,
            ..default()
        }];
        p.rename(&mut slots, None, "Rain").unwrap();
        assert_eq!(slots[0].profile, "Rain");
        p.rename(&mut slots, None, "River").unwrap();
        p.apply(&mut slots, Op::Primary(1), false).unwrap();
        p.apply(&mut slots, Op::Race(1), false).unwrap();
        assert_eq!(slots[0].race, Race::Cat);
        p.rename(&mut slots, Some("River".into()), "Rain")
            .unwrap_err();
        p.rename(&mut slots, Some("River".into()), "Sky").unwrap();
        let mut p = Profiles::open(path.clone());
        p.default_seat(&mut slots[0]);
        assert_eq!(slots[0].profile, "Sky");
        p.apply(&mut slots, Op::Pick(0, 1), false).unwrap();
        assert!(slots[1].human);
        assert_eq!(slots[1].profile, "Rain");
        for _ in 0..2 {
            p.apply(&mut slots, Op::Remove(1), false).unwrap();
        }
        assert_eq!(
            Profiles::open(path.clone()).data.primary.as_deref(),
            Some("Rain")
        );
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn progress_ledger_ignores_loaded_stages_and_replayed_branches() {
        let mut p = Progress::default();
        assert_eq!(p.bank("a", 120, 123), 0);
        assert_eq!(p.bank("a", 0, 122), 0);
        assert_eq!(p.bank("b", 0, 7), 1);
        assert_eq!(p.bank("a", 123, 133), 1);
        assert_eq!(p.bank("a", 0, 133), 0);
        assert_eq!(p.tokens, 2);
        assert_eq!(p.stages, 0);
    }

    #[test]
    fn weighted_rolls_exhaust_only_the_unowned_entries_and_preserve_each_profile() {
        let path = std::env::temp_dir().join(format!("lt-{}-progress.json", std::process::id()));
        let mut p = Profiles::open(path.clone());
        let mut seats = vec![Seat {
            human: true,
            ..default()
        }];
        p.rename(&mut seats, None, "Rain").unwrap();
        p.apply(&mut seats, Op::ToggleUpgrades, false).unwrap();
        p.apply(&mut seats, Op::ToggleCosmetic, false).unwrap();
        let cards = lichenthrope::shop::unlocks().len();
        let cosmetics = DYES.len() + COLLECTIONS.iter().map(|c| c.looks.len() - 1).sum::<usize>();
        p.data.progress.entry("Rain".into()).or_default().tokens = (cards + cosmetics + 1) as u32;
        for (dye, count) in [(true, cosmetics), (false, cards)] {
            for _ in 0..count {
                p.apply(&mut seats, Op::Roll(0, dye), false).unwrap();
            }
            assert!(p.apply(&mut seats, Op::Roll(0, dye), false).is_err());
        }
        p.rename(&mut seats, Some("Rain".into()), "Hail").unwrap();
        let mut p = Profiles::open(path.clone());
        let all = &p.data.progress["Hail"];
        assert_eq!(all.tokens, 1);
        assert_eq!(all.dyes.len(), cosmetics);
        assert_eq!(all.upgrades.len(), cards);
        let mut s = Snapshot::new(Mode::Survival, 44, Arena::training());
        s.rules.progression = true;
        let t = p.begin(s.clone(), &seats, None);
        assert_eq!(
            t.state().rules.economy.unlocked.as_ref().unwrap().len(),
            cards
        );
        assert!(t.tint(1).is_some());
        p.apply(&mut seats, Op::ToggleUpgrades, false).unwrap();
        let t2 = p.begin(s, &seats, None);
        assert_eq!(t2.state().rules.economy.unlocked, None);
        assert_ne!(t.run(), t2.run());
        let save = path.with_extension("ltln");
        t.save(save.to_str().unwrap()).unwrap();
        let loaded = Timeline::load(save.to_str().unwrap()).unwrap();
        assert_eq!(loaded.run(), t.run());
        assert_eq!(loaded.tint(1), t.tint(1));
        assert_eq!(loaded.state().hash(), t.state().hash());
        for _ in 0..2 {
            p.apply(&mut seats, Op::Remove(0), false).unwrap();
        }
        assert!(Profiles::open(path.clone()).data.progress.is_empty());
        fs::remove_file(path).unwrap();
        fs::remove_file(save).unwrap();
    }

    #[test]
    fn lobby_union_is_captured_once() {
        let mut preset = lichenthrope::lobby::Preset {
            mode: Mode::Arena,
            progression: Some(true),
            ..default()
        };
        preset.seats[0].profile = "Rain".into();
        preset.seats[1].human = true;
        let mut room = Room::fresh(&preset, "A".into()).unwrap();
        let mut profiles = Profiles::default();
        profiles.data.upgrades = true;
        let s = preset.build(Arena::training()).unwrap();
        let first = profiles.begin(s.clone(), &preset.seats, Some(&room));
        assert_eq!(first.state().rules.economy.unlocked, Some(BTreeSet::new()));
        profiles
            .data
            .progress
            .entry("Rain".into())
            .or_default()
            .upgrades
            .insert("Fall resistance".into());
        room.slots[1].visitor = Some(Identity {
            name: "Stone".into(),
            tint: Some([0, 112, 112]),
            wardrobe: Some(default()),
            unlocks: BTreeSet::from(["Dagger".to_string()]),
        });
        let t = profiles.begin(s, &preset.seats, Some(&room));
        profiles.data.progress.clear();
        assert_eq!(t.tint(2), Some([0, 112, 112]));
        assert_eq!(
            t.state().rules.economy.unlocked,
            Some(BTreeSet::from([
                "Fall resistance".to_owned(),
                "Dagger".to_owned()
            ]))
        );
    }

    #[test]
    fn shared_wallet_and_resume_follow_the_actual_host_after_a_swap() {
        let mut p = lichenthrope::lobby::Preset {
            mode: Mode::Survival,
            progression: Some(true),
            ..default()
        };
        p.seats.truncate(2);
        p.seats[1].human = true;
        let mut room = Room::fresh(&p, "Yard".into()).unwrap();
        room.slots[0].owner = Some(1);
        let mut s = p.build(Arena::training()).unwrap();
        s.actors.get_mut(&1).unwrap().xp = 110;
        s.actors.get_mut(&2).unwrap().xp = 205;
        let mut t = Profiles::default().begin(s, &p.seats, Some(&room));
        t.step(Frame::new());
        assert_eq!(t.state().rules.host, Some(2));
        assert_eq!(lichenthrope::shop::wallet(t.state(), 1), 2);
        assert_eq!(t.state().actors[&2].xp, 315);
        assert_eq!(t.state().actors[&1].xp, 0);
        let loaded = Room::saved(&t, 1).unwrap();
        assert_eq!(loaded.slots[0].id, 2);
        assert_eq!(loaded.slots[0].owner, Some(0));
        assert_eq!(loaded.slots[1].owner, None);
    }

    #[test]
    fn unrestricted_appearance_and_progression_preferences_are_independent() {
        let path = std::env::temp_dir().join(format!("lt-{}-dyes.json", std::process::id()));
        let mut p = Profiles::open(path.clone());
        let mut slots = vec![Seat {
            human: true,
            ..default()
        }];
        p.rename(&mut slots, None, "Rain").unwrap();
        p.apply(&mut slots, Op::Tint(0), false).unwrap();
        let natural = p.identity(&slots[0]).tint;
        assert!(natural.is_some());
        p.apply(&mut slots, Op::ToggleCosmetic, false).unwrap();
        assert_eq!(p.identity(&slots[0]).tint, None);
        p.apply(&mut slots, Op::Race(0), false).unwrap();
        assert_eq!(slots[0].race, Race::Cat);
        p.apply(&mut slots, Op::ToggleCosmetic, false).unwrap();
        assert_eq!(slots[0].race, Race::Rabbit);
        assert_eq!(p.identity(&slots[0]).tint, natural);
        p.apply(&mut slots, Op::ToggleCosmetic, false).unwrap();
        assert_eq!(slots[0].race, Race::Cat);
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn style_cards_are_per_profile_per_race_and_snapshotted_on_purchase() {
        let path = std::env::temp_dir().join(format!("lt-{}-styles.json", std::process::id()));
        let mut p = Profiles::open(path.clone());
        let mut seats = vec![Seat {
            human: true,
            ..default()
        }];
        p.rename(&mut seats, None, "Pine").unwrap();
        p.apply(&mut seats, Op::Style(0), false).unwrap();
        let mut cards = 0;
        p.rows(&seats, |_, _, _, op, _, _| {
            if matches!(op, Op::Look(_)) {
                cards += 1
            }
        });
        assert_eq!(cards, 6);
        for (k, c) in COLLECTIONS.iter().enumerate() {
            p.apply(&mut seats, Op::Category(k), false).unwrap();
            p.apply(&mut seats, Op::Look(c.looks.len() - 1), false)
                .unwrap();
        }
        assert!(p.back());
        let mut p = Profiles::open(path.clone());
        let mut s = Snapshot::new(Mode::Arena, 1, Arena::training());
        s.progression.weapons.push(default());
        let item = &mut s.progression.weapons[0];
        item.buyer = 1;
        item.gear = Gear::Spear;
        item.held = Some((2, 0));
        s.actors.get_mut(&2).unwrap().gear = Gear::Spear;
        let mut first = p.begin(s.clone(), &seats, None);
        assert_eq!(first.costume(1, Race::Rabbit), Some("raider_rabbit"));
        assert_eq!(p.preview(&seats[0]).unwrap().0, "raider_rabbit");
        assert_eq!(first.costume(1, Race::Cat), Some("ouranian_hand"));
        assert_eq!(first.costume(2, Race::Cat), None);
        assert_eq!(first.finish(0), None);
        assert_eq!(first.finish(1), Some("cinder_spear"));
        p.apply(&mut seats, Op::ToggleCosmetic, false).unwrap();
        p.apply(&mut seats, Op::Style(0), false).unwrap();
        assert!(p.look(1).unwrap().1);
        assert!(p.apply(&mut seats, Op::Look(1), false).is_err());
        let restricted = p.begin(s, &seats, None);
        assert_eq!(restricted.costume(1, Race::Rabbit), Some("turner"));
        assert_eq!(p.preview(&seats[0]).unwrap().0, "turner");
        assert_eq!(restricted.finish(1), None);
        assert_eq!(first.state().hash(), restricted.state().hash());
        first.step(Frame::new());
        let save = path.with_extension("ltln");
        first.save(save.to_str().unwrap()).unwrap();
        let mut loaded = Timeline::load(save.to_str().unwrap()).unwrap();
        loaded.seek(0).unwrap();
        loaded.branch();
        assert_eq!(loaded.costume(1, Race::Cat), Some("ouranian_hand"));
        assert_eq!(loaded.finish(1), Some("cinder_spear"));
        p.apply(&mut seats, Op::ToggleCosmetic, false).unwrap();
        assert_eq!(
            p.identity(&seats[0])
                .wardrobe
                .unwrap()
                .costume(Race::Rabbit),
            Some("raider_rabbit")
        );
        fs::remove_file(path).unwrap();
        fs::remove_file(save).unwrap();
    }
}
