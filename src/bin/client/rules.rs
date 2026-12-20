//! Typed options editor. Stored mode variants deliberately omit the map,
//! seed and roster so they can be reused across different lobbies.
use super::*;
use bevy::input::keyboard::KeyboardInput;
use lichenthrope::{
    lobby::{GameRules, Preset},
    traits::{Layer, Role},
};
use serde::{Deserialize, Serialize};
use std::{fs, io::Write, path::Path};

#[derive(Clone, Copy)]
pub enum Op {
    Page(usize),
    Value(usize),
    Layer,
    Target,
    TraitPage,
    Clear,
    Rate(usize),
    MapStyle,
    AddPowerup,
    RemovePowerup,
    Select(usize),
    Save,
    Prev,
    Next,
}
const COUNT: usize = 7;
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Saved {
    name: String,
    description: String,
    preset: Preset,
}

#[derive(Default)]
pub struct Editor {
    pub page: usize,
    index: usize,
    layer: usize,
    target: usize,
    side: usize,
    inherited: Option<GameRules>,
    choices: Vec<Saved>,
    stock: usize,
    selected: Option<usize>,
    pub typing: Option<(String, Option<String>)>,
    drafts: std::collections::BTreeMap<usize, GameRules>,
}
fn directory() -> PathBuf {
    profiles::catalog_file().with_file_name("rulesets")
}
fn cycle<T: PartialEq + Copy>(v: &mut T, values: &[T], back: bool) {
    let n = values.len();
    if n > 0 {
        let pos = values.iter().position(|x| x == v).unwrap_or_default();
        *v = values[(pos + if back { n - 1 } else { 1 }) % n];
    }
}
fn builtins(mode: Mode) -> Vec<Saved> {
    use Mode::*;
    use Role as R;
    let mut list = Vec::new();
    let mut make = |name: &str, description: &str, change: fn(&mut GameRules)| {
        let mut rules = GameRules::new(mode);
        change(&mut rules);
        list.push(Saved {
            name: name.into(),
            description: description.into(),
            preset: Preset {
                mode,
                variant: Some(rules),
                ..default()
            },
        });
    };
    use modes::{AssaultMode, GoalMotion, Points, TeamScore};
    let name = if mode == Ctf {
        "Multi-flag"
    } else {
        mode.label()
    };
    make(name, "Standard rules for this game.", |_| {});
    match mode {
        Deathmatch => {
            make(
                "Free for all",
                "Every player has an independent score and fights alone.",
                |r| r.options.versus.teams = 1,
            );
            make(
                "Blades only",
                "Start each life with a sword. Map pickups are disabled.",
                |r| {
                    r.traits.base.gear = Some(Gear::Sword);
                    r.traits.base.pickup = Some(false);
                },
            );
            make(
                "Last life",
                "One life per round with 50% more bone health.",
                |r| {
                    r.options.lives = 1;
                    r.options.rounds = 3;
                    r.traits.base.bone = Some(150);
                },
            );
            make(
                "Shadow deathmatch",
                "Light camouflage and two-second recognition. Choke kills earn three extra points.",
                |r| {
                    r.traits.base.appearance.camo = Some(1);
                    r.traits.base.recognition = Some(2 * HZ as u16);
                    r.options.versus.scoring.insert(Points::Choke, 3);
                },
            );
        }
        Ctf => {
            make(
                "One flag",
                "Defend for three minutes or capture the enemy flag. Swap sides each round.",
                |r| {
                    r.options.one_sided = true;
                    r.options.rounds = 4;
                    r.options.limit = 1;
                },
            );
            make(
                "Tank",
                "Carriers have triple health and move at 70% speed.",
                |r| {
                    let t = r.traits.roles.entry(R::Carrier).or_default();
                    t.speed = Some(70);
                    t.bone = Some(300);
                    t.bleed = Some(300);
                },
            );
            make(
                "Attrition",
                "Wait 30 seconds to respawn or return early on a capture.",
                |r| {
                    r.options.respawn_ticks = 30 * HZ;
                    r.options.versus.respawn_on_capture = true;
                },
            );
            make(
                "Hardcore",
                "Bring your flag home before scoring. Enemy carriers have no marker.",
                |r| {
                    r.options.flag_home = true;
                    r.options.enemy_carriers = false;
                },
            );
        }
        Blade => {
            make(
                "Lone swordsman",
                "Fight alone. Each second carrying the blade is worth one point.",
                |r| r.options.versus.teams = 1,
            );
            make(
                "Weakest link",
                "Pass the blade around. Your lowest scorer determines your score.",
                |r| r.options.versus.aggregate = TeamScore::Lowest,
            );
            make(
                "Fleet of foot",
                "Carry the blade for 50% more speed and a stronger jump.",
                |r| {
                    let t = r.traits.roles.entry(R::Carrier).or_default();
                    t.speed = Some(150);
                    t.jump = Some(125);
                },
            );
        }
        Hill => {
            make(
                "Open hill",
                "Fight solo. Everyone on the hill scores even when contested.",
                |r| {
                    let v = &mut r.options.versus;
                    v.teams = 1;
                    v.aggregate = TeamScore::Sum;
                    v.scoring.extend([(Points::Hill, 1), (Points::Control, 0)]);
                },
            );
            make(
                "Fortress",
                "A stationary hill doubles the health of all occupants.",
                |r| {
                    r.options.hill_interval = u32::MAX;
                    let t = r.traits.roles.entry(R::Hill).or_default();
                    t.bone = Some(200);
                    t.bleed = Some(200);
                },
            );
            make(
                "Roaming hill",
                "A new hill is chosen at random every 30 seconds.",
                |r| {
                    r.options.hill_interval = 30 * HZ;
                    r.options.versus.random_order = true;
                },
            );
        }
        Juggernaut => {
            make(
                "Mad Dash",
                "The wolf races from goal to goal for three points per arrival.",
                |r| {
                    let v = &mut r.options.versus;
                    v.goals = true;
                    v.motion = GoalMotion::Arrival;
                    v.scoring
                        .extend([(Points::SpecialKill, 0), (Points::Goal, 3)]);
                    r.traits.roles.entry(R::Juggernaut).or_default().speed = Some(125);
                },
            );
            make(
                "Night Wolf",
                "A swift camouflaged wolf has no automatic enemy marker.",
                |r| {
                    let t = r.traits.roles.entry(R::Juggernaut).or_default();
                    t.speed = Some(175);
                    t.bone = Some(40);
                    t.bleed = Some(40);
                    t.appearance.camo = Some(2);
                    t.appearance.waypoint = Some(0);
                    r.options.enemy_markers = false;
                },
            );
        }
        Infection => {
            make(
                "Defection",
                "Every team converts opponents. The last teammate stays loyal.",
                |r| {
                    r.options.symmetric = true;
                    r.options.protect_last = true;
                    r.traits.roles.entry(R::Last).or_default().convertible = Some(false);
                },
            );
            make(
                "Flu d'etat",
                "Convert every opponent including the last. No kill points or time limit.",
                |r| {
                    r.options.symmetric = true;
                    r.options.limit = 0;
                    r.options.time_limit = 0;
                    r.options.versus.scoring.extend([
                        (Points::Kill, 0),
                        (Points::ZombieKill, 0),
                        (Points::Last, 0),
                    ]);
                    r.traits.roles.entry(R::Last).or_default().convertible = Some(true);
                },
            );
            make(
                "Tug of Gore",
                "Two sides convert rivals. Kills revive teammates and the last member stays loyal.",
                |r| {
                    r.options.symmetric = true;
                    r.options.protect_last = true;
                    r.options.respawn_on_kill = true;
                    r.options.versus.teams = 2;
                    r.options.versus.scoring.insert(Points::Assist, 1);
                    r.traits.roles.entry(R::Last).or_default().convertible = Some(false);
                },
            );
            make(
                "Alpha zombie",
                "Initial infected have stronger bones, move faster and hit harder.",
                |r| {
                    let t = r.traits.roles.entry(R::Alpha).or_default();
                    t.bone = Some(250);
                    t.damage = Some(150);
                    t.speed = Some(140);
                },
            );
            make(
                "Hide and seek",
                "Humans are camouflaged and take longer to spot. Infected remain visible.",
                |r| {
                    r.traits.base.appearance.camo = Some(2);
                    r.traits.base.appearance.recognition_mult = Some(175);
                    let t = r.traits.roles.entry(R::Zombie).or_default();
                    t.appearance.camo = Some(0);
                    t.appearance.recognition_mult = Some(100);
                },
            );
            make(
                "Last knife",
                "Humans start with one dagger. Nobody can replace it.",
                |r| {
                    r.traits.base.gear = Some(Gear::Dagger);
                    r.traits.base.pickup = Some(false);
                    r.traits.roles.entry(R::Zombie).or_default().gear = Some(Gear::Empty);
                },
            );
        }
        Vip => {
            make(
                "One VIP",
                "Defend a single VIP for three minutes. Roles rotate.",
                |r| {
                    r.options.one_sided = true;
                    r.options.rounds = 2;
                    r.options.time_limit = 180 * HZ;
                    r.options.versus.vip_elimination = true;
                },
            );
            make(
                "Escort",
                "Lead your VIP to each new destination for two points.",
                |r| {
                    let v = &mut r.options.versus;
                    v.goals = true;
                    v.motion = GoalMotion::Arrival;
                    v.scoring.insert(Points::Goal, 2);
                },
            );
            make(
                "Honor guard",
                "Allies within eight metres of their VIP gain speed and damage.",
                |r| {
                    r.traits.vip_radius = 8;
                    let t = r.traits.roles.entry(R::VipProximity).or_default();
                    t.damage = Some(150);
                    t.speed = Some(125);
                },
            );
        }
        Territories => {
            make(
                "Siege",
                "Take three defended zones in five minutes. Captures lock until sides swap.",
                |r| {
                    r.options.time_limit = 300 * HZ;
                    r.options.rounds = 2;
                    r.options.limit = 3;
                    r.options.one_sided = true;
                    r.options.lock_territories = true;
                },
            );
            make(
                "Land grab",
                "Lock three neutral zones before your rivals do.",
                |r| {
                    r.options.lock_territories = true;
                    r.options.limit = 3;
                },
            );
            make(
                "Domination",
                "Hold zones for two points each per second. First to 250 wins.",
                |r| {
                    r.options.limit = 250;
                    r.options.versus.hold_points = Some(2);
                },
            );
        }
        Assault => {
            make(
                "Neutral blade",
                "Carry the single central blade to an opposing base.",
                |r| r.options.versus.assault = AssaultMode::Neutral,
            );
            make(
                "One-sided assault",
                "One team defends while attackers plant at its base. Roles rotate.",
                |r| {
                    r.options.versus.assault = AssaultMode::OneSided;
                    r.options.time_limit = 300 * HZ;
                    r.options.rounds = 2;
                    r.options.limit = 1;
                },
            );
            make(
                "Flash point",
                "Arm in one second. A five-second fuse leaves two seconds to disarm.",
                |r| {
                    r.options.arm_ticks = HZ;
                    r.options.fuse_ticks = 5 * HZ;
                    r.options.disarm_ticks = 2 * HZ;
                },
            );
        }
        _ => {}
    }

    list
}
fn clean(p: &Preset) -> Preset {
    Preset {
        map: None,
        seed: 7,
        seats: Preset::default().seats,
        ..p.clone()
    }
}
fn persist(root: &Path, name: &str, description: &str, p: &Preset) -> Result<(), String> {
    let name = name.trim();
    if name.is_empty()
        || name.chars().count() > 28
        || name.chars().any(|c| c.is_control())
        || description.chars().count() > 70
    {
        return Err("Use a name of 1–28 characters and a description up to 70 characters".into());
    }
    let key = name.to_lowercase();
    if builtins(p.mode)
        .iter()
        .any(|b| b.name.to_lowercase() == key)
    {
        return Err("That name belongs to a built-in variant".into());
    }
    let folder = root.join(format!("{:?}", p.mode));
    fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
    let path = folder.join(format!("{}.json", blake3::hash(key.as_bytes()).to_hex()));
    let bytes = serde_json::to_vec_pretty(&Saved {
        name: name.to_owned(),
        description: description.to_string(),
        preset: clean(p),
    })
    .map_err(|e| e.to_string())?;
    let mut file = fs::File::create_new(&path).map_err(|e| {
        if e.kind() == std::io::ErrorKind::AlreadyExists {
            "Variant already exists. Choose another name.".to_string()
        } else {
            e.to_string()
        }
    })?;
    if let Err(e) = file.write_all(&bytes).and_then(|_| file.sync_all()) {
        drop(file);
        let _ = fs::remove_file(&path);
        return Err(e.to_string());
    }
    Ok(())
}

#[derive(Clone, Copy)]
enum Scope {
    Base,
    Respawn,
    Team,
    Player,
    Role(Role),
    Powerup,
}
fn scopes(mode: Mode) -> Vec<(Scope, &'static str)> {
    let mut scopes = vec![
        (Scope::Base, "Base"),
        (Scope::Respawn, "Respawn"),
        (Scope::Team, "Team"),
        (Scope::Player, "Player"),
    ];
    use Role as R;
    let roles: &[_] = match mode {
        Mode::Deathmatch => &[(R::Leader, "Leader")],
        Mode::Ctf | Mode::Blade | Mode::Assault => &[(R::Carrier, "Carrier")],
        Mode::Infection => &[
            (R::Zombie, "Infected"),
            (R::Alpha, "Alpha"),
            (R::Last, "Last alive"),
        ],
        Mode::Vip => &[
            (R::Vip, "VIP"),
            (R::VipTeam, "VIP team"),
            (R::VipProximity, "Near VIP"),
        ],
        Mode::Hill => &[(R::Hill, "On hill")],
        Mode::Juggernaut => &[(R::Juggernaut, "Wolf")],
        Mode::Territories => &[(R::Attacker, "Attacker"), (R::Defender, "Defender")],
        _ => &[],
    };
    scopes.extend(roles.iter().map(|&(r, label)| (Scope::Role(r), label)));
    scopes.push((Scope::Powerup, "Power-up"));
    scopes
}
#[derive(Default)]
struct Rows {
    values: Vec<String>,
    click: Option<usize>,
    back: bool,
}
impl Rows {
    fn field<T: Copy + PartialEq>(
        &mut self,
        label: &str,
        v: &mut T,
        values: &[T],
        name: impl Fn(T) -> String,
    ) {
        if self.click == Some(self.values.len()) {
            cycle(v, values, self.back);
        }
        self.values.push(format!("{label}    /    {}", name(*v)));
    }
    fn check(&mut self, label: &str, v: &mut bool) {
        self.field(label, v, &[false, true], |b| {
            if b { "On" } else { "Off" }.to_string()
        });
    }
    fn duration(&mut self, label: &str, v: &mut u32, zero: bool) {
        let vals: Vec<_> = [
            0, 1, 2, 3, 4, 5, 8, 10, 12, 15, 20, 25, 30, 45, 60, 90, 120, 180, 240, 300, 600, 900,
            1200, 1800,
        ]
        .into_iter()
        .filter(|&x| x > 0 || zero)
        .map(|x| x * HZ)
        .collect();
        self.field(label, v, &vals, |n| {
            if n == 0 {
                "0 s".into()
            } else if n % HZ == 0 {
                format!("{} s", n / HZ)
            } else {
                format!("{n} ticks")
            }
        });
    }
    fn match_options(&mut self, mode: Mode, r: &mut GameRules) {
        let m = &mut r.options;
        self.field(
            "Score limit",
            &mut m.limit,
            &[
                0, 1, 2, 3, 4, 5, 7, 10, 15, 20, 25, 30, 40, 50, 75, 100, 150, 200, 250, 500,
            ],
            |v| {
                if v == 0 {
                    "Unlimited".into()
                } else {
                    v.to_string()
                }
            },
        );
        self.field(
            "Rounds",
            &mut m.rounds,
            &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 15, 20],
            |v| v.to_string(),
        );
        self.field(
            "Lives",
            &mut m.lives,
            &[0, 1, 2, 3, 4, 5, 7, 10, 15, 20, 25, 50],
            |v| {
                if v == 0 {
                    "Unlimited".into()
                } else {
                    v.to_string()
                }
            },
        );
        self.duration("Time limit", &mut m.time_limit, true);
        self.duration("Respawn", &mut m.respawn_ticks, true);
        self.duration("Spawn traits", &mut r.traits.respawn_ticks, true);
        self.check("Team respawn", &mut m.sync_respawn);
        self.check("Respawn on kill", &mut m.respawn_on_kill);
        self.versus(mode, m);
        match mode {
            Mode::Ctf => {
                self.check("Flag home to score", &mut m.flag_home);
                self.check("Loose capture", &mut m.loose_capture);
                self.duration("Return time", &mut m.flag_return, true);
                self.check("Asymmetric", &mut m.one_sided);
                self.check("Shuffle roles", &mut m.shuffle_roles);
                self.duration("Defense timer", &mut m.defense_time, true);
                self.check("Enemy carriers", &mut m.enemy_carriers);
                self.field("Flag radius", &mut m.flag_radius, &[1, 2, 3, 5], |v| {
                    format!("{v} m")
                });
                self.field(
                    "Capture radius",
                    &mut m.capture_radius,
                    &[2, 3, 5, 8],
                    |v| format!("{v} m"),
                );
                self.field(
                    "Base exclusion",
                    &mut m.base_radius,
                    &[8, 14, 20, 30],
                    |v| format!("{v} m"),
                );
            }
            Mode::Assault => {
                self.duration("Arm", &mut m.arm_ticks, true);
                self.duration("Disarm", &mut m.disarm_ticks, true);
                self.duration("Fuse", &mut m.fuse_ticks, true);
            }
            Mode::Territories => {
                self.check("One-sided", &mut m.one_sided);
                let mut hold = m.versus.hold_points.unwrap_or(1);
                self.field(
                    "Points held",
                    &mut hold,
                    &[-3, -2, -1, 0, 1, 2, 3, 4, 5, 10],
                    |v| v.to_string(),
                );
                if hold != m.versus.hold_points.unwrap_or(1) {
                    m.versus.hold_points = Some(hold);
                }
                self.duration("Capture", &mut m.capture_ticks, true);
                self.check("Lock on capture", &mut m.lock_territories);
            }
            Mode::Hill => self.duration("Hill movement", &mut m.hill_interval, false),
            Mode::Infection => {
                self.check("Symmetric", &mut m.symmetric);
                self.check("Protect last", &mut m.protect_last);
            }
            Mode::Vip => self.field(
                "VIP influence",
                &mut r.traits.vip_radius,
                &[0, 1, 2, 3, 4, 5, 6, 8, 10, 15, 20, 30, 50, 100],
                |v| format!("{v} m"),
            ),
            _ => {}
        }
        if matches!(mode, Mode::Ctf | Mode::Blade | Mode::Assault) {
            self.duration("Object reset", &mut m.reset_ticks, true);
        }
        if matches!(
            mode,
            Mode::Ctf
                | Mode::Blade
                | Mode::Assault
                | Mode::Hill
                | Mode::Territories
                | Mode::Vip
                | Mode::Juggernaut
        ) {
            self.check("Friendly markers", &mut m.friendly_markers);
            self.check("Enemy markers", &mut m.enemy_markers);
            self.field("Pillar height", &mut m.pillar_height, &[0, 3, 6, 10], |v| {
                if v == 0 {
                    "Off".into()
                } else {
                    format!("{v} m")
                }
            });
        }
    }
    fn versus(&mut self, mode: Mode, m: &mut modes::MatchOptions) {
        use Mode::*;
        use modes::{
            AssaultMode, FirstWolf, GoalMotion, NextVip, NextWolf,
            Points::{
                Assist, Betrayal, CarrierDown, CarrierKill, Carry, Choke, Control, Eliminate, Fall,
                Goal, Hill as HillPoint, Kill, Last, Leader, Outside, SpecialDeath, SpecialDown,
                SpecialKill, Spree, Suicide, Throw, Unarmed, Weapon, ZombieKill,
            },
            TeamScore,
        };
        if matches!(mode, Survival | Arena | Sandbox | Campaign) {
            return;
        }
        let v = &mut m.versus;
        if matches!(mode, Blade | Hill | Deathmatch) || (mode == Infection && m.symmetric) {
            self.field(
                "Teams",
                &mut v.teams,
                &[0, 1, 2, 3, 4, 5, 6, 8, 10, 12, 16],
                |n| match n {
                    0 => "From lobby".into(),
                    1 => "Free for all".into(),
                    _ => n.to_string(),
                },
            );
        }
        if matches!(mode, Ctf | Assault | Territories) {
            self.field(
                "Sudden death",
                &mut v.overtime,
                &[
                    None,
                    Some(5 * HZ),
                    Some(10 * HZ),
                    Some(15 * HZ),
                    Some(30 * HZ),
                    Some(60 * HZ),
                    Some(120 * HZ),
                    Some(u32::MAX),
                ],
                |v| match v {
                    None => "Off".into(),
                    Some(u32::MAX) => "Unlimited".into(),
                    Some(t) => format!("{} s", t / HZ),
                },
            );
        }
        self.duration("Delay per death", &mut v.death_growth, true);
        self.duration("Suicide delay", &mut v.suicide_delay, true);
        self.duration("Betrayal delay", &mut v.betrayal_delay, true);
        if matches!(mode, Deathmatch | Blade | Hill) {
            self.field(
                "Team scoring",
                &mut v.aggregate,
                &[
                    TeamScore::Standard,
                    TeamScore::Sum,
                    TeamScore::Highest,
                    TeamScore::Lowest,
                ],
                |n| match n {
                    TeamScore::Standard if mode == Hill => "Team control".into(),
                    TeamScore::Standard => "Standard".into(),
                    _ => format!("{n:?}"),
                },
            );
        }
        match mode {
            Assault => {
                self.field(
                    "Blades",
                    &mut v.assault,
                    &[
                        AssaultMode::Multiple,
                        AssaultMode::Neutral,
                        AssaultMode::OneSided,
                    ],
                    |n| match n {
                        AssaultMode::OneSided => "One-sided".into(),
                        _ => format!("{n:?}"),
                    },
                );
                self.check("Drop on disarm", &mut v.leave_on_disarm);
            }
            Ctf => self.check("Respawn on capture", &mut v.respawn_on_capture),
            Infection if !m.symmetric => {
                self.check("Infected by %", &mut v.infected_percent);
                self.field(
                    "Initial infected",
                    &mut v.starting_infected,
                    &[
                        0, 1, 2, 3, 4, 5, 6, 8, 10, 15, 20, 25, 30, 33, 40, 50, 67, 75, 90,
                    ],
                    |n| if n == 0 { "One".into() } else { n.to_string() },
                );
            }
            Juggernaut => {
                self.field(
                    "First wolf",
                    &mut v.first_wolf,
                    &[
                        FirstWolf::Random,
                        FirstWolf::FirstKill,
                        FirstWolf::FirstDeath,
                    ],
                    |n| {
                        match n {
                            FirstWolf::Random => "Random",
                            FirstWolf::FirstKill => "First killer",
                            FirstWolf::FirstDeath => "First victim",
                        }
                        .into()
                    },
                );
                self.field(
                    "Next wolf",
                    &mut v.next_wolf,
                    &[
                        NextWolf::Killer,
                        NextWolf::Victim,
                        NextWolf::Same,
                        NextWolf::Random,
                    ],
                    |n| format!("{n:?}"),
                );
                let mut delay = v.wolf_delay.unwrap_or(3 * HZ);
                self.duration("Wolf delay", &mut delay, true);
                if delay != v.wolf_delay.unwrap_or(3 * HZ) {
                    v.wolf_delay = Some(delay);
                }
                self.check("Pack infighting", &mut v.hostile_pack);
                self.check("Restore lives", &mut v.restore_lives);
            }
            Vip => {
                self.field(
                    "Next VIP",
                    &mut v.next_vip,
                    &[NextVip::Random, NextVip::Same, NextVip::NextDeath],
                    |n| {
                        if n == NextVip::NextDeath {
                            "Next death".into()
                        } else {
                            format!("{n:?}")
                        }
                    },
                );
                self.check("VIP ends round", &mut v.vip_elimination);
                self.check("One-sided", &mut m.one_sided);
            }
            _ => {}
        }
        if matches!(mode, Vip | Juggernaut) {
            self.check("Goal zones", &mut v.goals);
            if v.goals {
                self.field(
                    "Move goal",
                    &mut v.motion,
                    &[
                        GoalMotion::Stationary,
                        GoalMotion::Timer,
                        GoalMotion::Arrival,
                        GoalMotion::Succession,
                    ],
                    |n| format!("{n:?}"),
                );
                if v.motion == GoalMotion::Timer {
                    self.duration("Zone timer", &mut m.hill_interval, false);
                }
            }
        }
        if mode == Hill || v.goals {
            self.check("Random order", &mut v.random_order);
        }
        let mut scores = vec![
            (Kill, "Kill"),
            (Assist, "Assist"),
            (Suicide, "Suicide"),
            (Betrayal, "Betrayal"),
        ];
        match mode {
            Deathmatch => scores.extend([
                (Leader, "Leader kill"),
                (Weapon, "Weapon"),
                (Unarmed, "Unarmed"),
                (Choke, "Choke"),
                (Throw, "Throw"),
                (Fall, "Fall"),
                (Spree, "Five-kill spree"),
                (Eliminate, "Team wipe"),
            ]),
            Hill => scores.extend([
                (HillPoint, "On hill"),
                (Control, "Control"),
                (Outside, "Outside"),
            ]),
            Blade => scores.extend([
                (Carry, "Carry"),
                (CarrierKill, "Carrier kill"),
                (CarrierDown, "Carrier down"),
            ]),
            Juggernaut | Vip => {
                scores.extend([
                    (SpecialDown, "Takedown"),
                    (SpecialKill, "Role kill"),
                    (SpecialDeath, "Role death"),
                ]);
                if v.goals {
                    scores.push((Goal, "Arrival"));
                }
            }
            Infection if !m.symmetric => {
                scores.extend([(ZombieKill, "Infected kill"), (Last, "Last survivor")])
            }
            _ => {}
        }
        for (key, label) in scores {
            let before = v.value(mode, key);
            let mut value = before;
            self.field(
                &format!("{label} pts"),
                &mut value,
                &[
                    -20, -10, -5, -4, -3, -2, -1, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 15, 20, 25, 50,
                    100,
                ],
                |n| format!("{n:+}"),
            );
            if value != before {
                if value == key.standard(mode) {
                    v.scoring.remove(&key);
                } else {
                    v.scoring.insert(key, value);
                }
            }
        }
    }
    fn layer(&mut self, l: &mut Layer) {
        macro_rules! pct {
            ($label:literal,$f:ident,$min:literal,$max:literal) => {{
                let options: Vec<_> = std::iter::once(None)
                    .chain(
                        ($min..=$max)
                            .step_by(if $max == 100 { 5 } else { 10 })
                            .map(Some),
                    )
                    .collect();
                self.field($label, &mut l.$f, &options, |n| {
                    n.map_or("Inherit".into(), |n| format!("{n}%"))
                });
            }};
        }
        macro_rules! flag {
            ($label:literal,$f:ident) => {
                self.field($label, &mut l.$f, &[None, Some(true), Some(false)], |v| {
                    match v {
                        None => "Inherit",
                        Some(true) => "Yes",
                        Some(false) => "No",
                    }
                    .into()
                })
            };
        }
        pct!("Bone health", bone, 10, 400);
        pct!("Bleed health", bleed, 10, 400);
        pct!("Bone recovery", bone_regen, 0, 100);
        pct!("Bleed recovery", bleed_regen, 0, 100);
        pct!("Vampirism", vampirism, 0, 100);
        self.field(
            "Chokeable",
            &mut l.chokeable,
            &[None, Some(1), Some(0), Some(2)],
            |v| {
                match v {
                    None => "Inherit",
                    Some(0) => "Never",
                    Some(1) => "Unseen",
                    _ => "Always",
                }
                .into()
            },
        );
        flag!("Can choke", can_choke);
        flag!("Assassination", assassinate);
        flag!("Can convert", convert);
        flag!("Convertible", convertible);
        pct!("Damage", damage, 0, 400);
        pct!("Choke damage", choke_damage, 0, 400);
        self.field(
            "Race",
            &mut l.race,
            &[
                None,
                Some(Race::Mouse),
                Some(Race::Rabbit),
                Some(Race::Cat),
                Some(Race::Dog),
                Some(Race::Wolf),
            ],
            |v| v.map_or("Inherit".into(), |n| format!("{n:?}")),
        );
        pct!("Speed", speed, 0, 400);
        pct!("Carry speed", carry_speed, 0, 400);
        pct!("Jump", jump, 0, 400);
        pct!("Gravity", gravity, 10, 400);
        pct!("Sight", sight, 0, 400);
        pct!("Hearing", hearing, 0, 400);
        flag!("See all", see_all);
        flag!("Team vision", team_sight);
        let times = [
            None,
            Some(0),
            Some(30),
            Some(60),
            Some(90),
            Some(120),
            Some(180),
            Some(240),
            Some(360),
            Some(600),
            Some(1200),
            Some(3600),
        ];
        for (label, field) in [("Recognize", &mut l.recognition), ("Forget", &mut l.forget)] {
            self.field(label, field, &times, |v| {
                v.map_or("Inherit".into(), |n| {
                    format!("{} ms", u32::from(n) * 1000 / HZ)
                })
            });
        }
        let ap = &mut l.appearance;
        self.field(
            "Camouflage",
            &mut ap.camo,
            &[None, Some(0), Some(1), Some(2)],
            |v| {
                match v {
                    None => "Inherit",
                    Some(0) => "None",
                    Some(1) => "Light",
                    _ => "Heavy",
                }
                .into()
            },
        );
        self.field(
            "Waypoint",
            &mut ap.waypoint,
            &[None, Some(0), Some(1), Some(2)],
            |v| {
                match v {
                    None => "Inherit",
                    Some(0) => "None",
                    Some(1) => "Seen",
                    _ => "Always",
                }
                .into()
            },
        );
        self.field(
            "Mark seen",
            &mut ap.seen_markers,
            &[None, Some(false), Some(true)],
            |v| {
                match v {
                    None => "Inherit",
                    Some(false) => "No",
                    Some(true) => "Yes",
                }
                .into()
            },
        );
        for (name, field) in [
            ("Time to be seen", &mut ap.recognition_mult),
            ("Be forgotten", &mut ap.forget_mult),
        ] {
            self.field(
                name,
                field,
                &[
                    None,
                    Some(0),
                    Some(25),
                    Some(50),
                    Some(75),
                    Some(100),
                    Some(125),
                    Some(150),
                    Some(175),
                    Some(200),
                    Some(250),
                    Some(300),
                    Some(400),
                    Some(u16::MAX),
                ],
                |v| match v {
                    None => "Inherit".into(),
                    Some(u16::MAX) => "Never".into(),
                    Some(0) => "Instant".into(),
                    Some(n) => format!("{n}%"),
                },
            );
        }
        pct!("Throw speed", throw_speed, 0, 400);
        pct!("Throw range", throw_distance, 0, 400);
        flag!("Pick up", pickup);
        flag!("Regenerate gear", regenerate);
        let choices = [
            None,
            Some(Gear::Empty),
            Some(Gear::Dagger),
            Some(Gear::Staff),
            Some(Gear::Sword),
            Some(Gear::Spear),
        ];
        let text = |v: Option<Gear>| v.map_or("Inherit".into(), |n| format!("{n:?}"));
        self.field("Main hand", &mut l.gear, &choices, text);
        for (label, gear) in ["Off hand", "Left belt", "Right belt"]
            .into_iter()
            .zip(&mut l.reserve)
        {
            self.field(label, gear, &choices[..3], text);
        }
    }
}

impl Editor {
    pub fn mode(&mut self, p: &mut Preset, next: Mode) {
        if p.mode == next {
            return;
        }
        if let Some(old) = p.variant.take() {
            self.drafts.insert(p.mode as usize, old);
        }
        p.variant = self.drafts.remove(&(next as usize));
        self.inherited = None;
        self.layer = 0;
        self.index = 0;
        self.page = 0;
        self.selected = None;
    }
    fn draft(&self, p: &Preset) -> GameRules {
        let mut v = p
            .variant
            .clone()
            .or_else(|| self.inherited.clone())
            .unwrap_or_else(|| GameRules::new(p.mode));
        if p.limit > 0 {
            v.options.limit = p.limit;
        }
        if p.rounds > 0 {
            v.options.rounds = p.rounds;
        }
        v
    }
    pub fn refresh(&mut self, p: &Preset) -> Result<(), String> {
        self.inherited = None;
        if let Some(file) = &p.rules {
            let mut s = Snapshot {
                mode: p.mode,
                ..default()
            };
            s.game.options = modes::MatchOptions::for_mode(p.mode);
            lichenthrope::mods::apply_file(&mut s, Path::new(file))?;
            self.inherited = Some(GameRules {
                options: s.game.options,
                traits: s.rules.traits,
            });
        }
        Ok(())
    }
    fn variants(&mut self, p: &Preset, root: &Path) {
        self.choices = builtins(p.mode);
        self.stock = self.choices.len();
        if let Ok(dir) = fs::read_dir(root.join(format!("{:?}", p.mode))) {
            for file in dir.flatten() {
                if file.path().extension().is_some_and(|e| e == "json")
                    && file.metadata().is_ok_and(|m| m.len() < 2_000_000)
                    && let Ok(bytes) = fs::read(file.path())
                    && let Ok(v) = serde_json::from_slice::<Saved>(&bytes)
                    && v.preset.mode == p.mode
                    && v.preset
                        .variant
                        .as_ref()
                        .is_none_or(|x| x.validate().is_ok())
                {
                    self.choices.push(v);
                }
            }
        }
        self.choices[self.stock..].sort_by(|a, b| a.name.cmp(&b.name));
        self.selected = self.choices.iter().position(|v| v.preset == clean(p));
        self.index = self.selected.unwrap_or(0) / COUNT;
    }
    pub fn type_name(
        &mut self,
        p: &Preset,
        messages: &[KeyboardInput],
    ) -> Result<Option<String>, String> {
        let Some((name, desc)) = &mut self.typing else {
            return Ok(None);
        };
        for event in messages.iter().filter(|e| e.state.is_pressed()) {
            match event.key_code {
                KeyCode::Escape => {
                    self.typing = None;
                    break;
                }
                KeyCode::Enter | KeyCode::NumpadEnter => {
                    if let Some(text) = desc {
                        let root = directory();
                        persist(&root, name, text, p)?;
                        let saved = name.trim().to_string();
                        self.typing = None;
                        self.variants(p, &root);
                        self.selected = self.choices.iter().position(|s| s.name == saved);
                        self.index = self.selected.unwrap_or(0) / COUNT;
                        return Ok(Some(format!("Saved variant   /   {saved}")));
                    }
                    *desc = Some(String::new());
                    break;
                }
                KeyCode::Backspace => {
                    desc.as_mut().unwrap_or(name).pop();
                }
                _ => {
                    if let Some(text) = &event.text {
                        let limit = if desc.is_some() { 70 } else { 28 };
                        let field = desc.as_mut().unwrap_or(name);
                        for k in text.chars().filter(|k| !k.is_control()) {
                            if field.chars().count() < limit {
                                field.push(k);
                            }
                        }
                    }
                }
            }
        }
        Ok(None)
    }
    fn fields(
        &self,
        p: &Preset,
        v: &mut GameRules,
        click: Option<usize>,
        back: bool,
    ) -> Vec<String> {
        let mut rows = Rows {
            click,
            back,
            ..default()
        };
        if self.page == 1 {
            rows.match_options(p.mode, v);
        }
        if self.page == 2 {
            let t = &mut v.traits;
            let choices = scopes(p.mode);
            let scope = choices[self.layer % choices.len()].0;
            if p.mode == Mode::Ctf && matches!(scope, Scope::Team) {
                use modes::FlagRole::*;
                rows.field(
                    "Opening role",
                    v.options
                        .flag_roles
                        .entry(self.target as Team + 1)
                        .or_default(),
                    &[Auto, Attacker, Defender, Both],
                    |v| format!("{v:?}"),
                );
            }
            let layer = match scope {
                Scope::Base => &mut t.base,
                Scope::Respawn => &mut t.respawn,
                Scope::Team => t.teams.entry(self.target as u16 + 1).or_default(),
                Scope::Player => t.players.entry(self.target as Id + 1).or_default(),
                Scope::Role(role) => t.roles.entry(role).or_default(),
                Scope::Powerup => {
                    if t.powerups.is_empty() {
                        return vec![];
                    }
                    let max = t.powerups.len();
                    let powerup = &mut t.powerups[self.target % max];
                    rows.duration("Duration", &mut powerup.duration, false);
                    rows.duration("Cooldown", &mut powerup.cooldown, false);
                    rows.field(
                        "Radius",
                        &mut powerup.radius,
                        &[1, 2, 3, 4, 5, 8, 10, 15, 20, 25, 50],
                        |r| format!("{r} m"),
                    );
                    &mut powerup.layer
                }
            };
            rows.layer(layer);
        }
        rows.values
    }
    fn pages(&self) -> usize {
        self.choices.len().div_ceil(COUNT).max(1)
    }
    pub fn apply(&mut self, p: &mut Preset, op: Op, back: bool) -> Result<Option<String>, String> {
        use Op::*;
        let mut v = self.draft(p);
        match op {
            Page(i) => {
                self.page = i;
                self.index = 0;
                self.selected = None;
                if i == 3 {
                    self.variants(p, &directory());
                }
                if i == 1 || i == 2 {
                    self.refresh(p)?;
                }
            }
            MapStyle => {
                use lichenthrope::variant::Preset::*;
                cycle(&mut p.map_style, &[Original, Clear, Sparse], back);
            }
            Value(i) => {
                self.fields(p, &mut v, Some(i), back);
                v.validate()?;
                p.limit = 0;
                p.rounds = 0;
                p.variant = Some(v);
            }
            Layer => {
                let n = scopes(p.mode).len();
                self.layer = (self.layer + if back { n - 1 } else { 1 }) % n;
                self.target = 0;
                self.side = 0;
            }
            Target => {
                let choices = scopes(p.mode);
                let n = match choices[self.layer % choices.len()].0 {
                    Scope::Powerup => v.traits.powerups.len().max(1),
                    _ => 32,
                };
                self.target = (self.target + if back { n - 1 } else { 1 }) % n;
            }
            TraitPage => {
                let n = self
                    .fields(p, &mut v, None, false)
                    .len()
                    .div_ceil(12)
                    .max(1);
                self.side = (self.side + if back { n - 1 } else { 1 }) % n;
            }
            Clear => {
                p.variant = None;
                p.limit = 0;
                p.rounds = 0;
                self.side = 0;
                self.layer = 0;
            }
            AddPowerup => {
                let arena = match &p.map {
                    Some(file) => lichenthrope::import::load(Path::new(file))?,
                    None => lichenthrope::scenery::default_arena()?,
                };
                self.target = v.traits.powerups.len();
                let pos = arena
                    .goals
                    .get(self.target % arena.goals.len().max(1))
                    .copied()
                    .unwrap_or_else(|| arena.spawn(1));
                v.traits
                    .powerups
                    .push(lichenthrope::traits::Powerup { pos, ..default() });
                v.validate()?;
                p.variant = Some(v);
                self.side = 0;
            }
            RemovePowerup => {
                let powers = &mut v.traits.powerups;
                if !powers.is_empty() {
                    powers.remove(self.target % powers.len());
                }
                self.target = 0;
                self.side = 0;
                p.variant = Some(v);
            }
            Rate(i) => {
                let options = if i == 2 {
                    &[None, Some(0), Some(1), Some(2), Some(3)][..]
                } else {
                    &[None, Some(0), Some(1), Some(2), Some(3), Some(4)][..]
                };
                cycle(&mut p.rates[i], options, back);
            }
            Select(i) => {
                let saved = &self.choices[i];
                let mut next = saved.preset.clone();
                next.map = p.map.clone();
                next.seats = p.seats.clone();
                next.seed = p.seed;
                self.refresh(&next)?;
                *p = next;
                self.selected = Some(i);
            }
            Save => self.typing = Some((String::new(), None)),
            Prev => self.index = self.index.saturating_sub(1),
            Next => self.index = (self.index + 1).min(self.pages() - 1),
        }
        Ok(None)
    }
    pub fn help(&self, hover: Option<Op>) -> String {
        let index = if let Some(Op::Select(i)) = hover {
            Some(i)
        } else {
            self.selected
        };
        let text = match self.page {
            1 => "Timers use seconds. Set the time or score limit to zero to disable it.",
            2 => "Click the layer and page selectors. Inherit leaves the lower layer in effect.",
            3 if self.typing.is_some() => {
                "Enter confirms the name, then the description. Esc cancels."
            }
            3 => index
                .and_then(|i| self.choices.get(i))
                .map_or("Choose a variant or save your current rules.", |v| {
                    &v.description
                }),
            5 => "Scaling applies in Campaign, Arena and Survival. Performance is optional.",
            _ => "Left / right click to step up / down. Match and Traits are saved in Variants.",
        };
        text.chars().take(82).collect()
    }
    pub fn buttons(
        &self,
        p: &Preset,
        mut button: impl FnMut(f32, f32, f32, setup::Control, String, bool),
    ) {
        let op = setup::Control::Options;
        for (i, name) in ["General", "Match", "Traits", "Variants", "Mods", "Scaling"]
            .iter()
            .enumerate()
        {
            button(
                590. + 106.5 * i as f32,
                149.,
                100.,
                if i == 4 {
                    setup::Control::Page(6)
                } else {
                    op(Op::Page(i))
                },
                name.to_string(),
                self.page == i,
            );
        }
        if let Some((n, desc)) = &self.typing {
            let label = if let Some(d) = desc {
                format!("Description   /   {d}_")
            } else {
                format!("Name   /   {n}_")
            };
            button(590., 213., 633., op(Op::Save), label, true);
            return;
        }
        match self.page {
            0 => {
                let flag = |v: Option<bool>| {
                    match v {
                        None => "Default",
                        Some(true) => "On",
                        Some(false) => "Off",
                    }
                    .to_owned()
                };
                let rate = |v: Option<i32>| v.map_or("Default".into(), |n| format!("{n}%"));
                let v = self.draft(p);
                let list = [
                    ("Seed", p.seed.to_string()),
                    ("Rounds", v.options.rounds.to_string()),
                    ("Score limit", v.options.limit.to_string()),
                    ("Friendly fire", flag(p.friendly_fire)),
                    ("Progression", flag(p.progression)),
                    ("Scaling", flag(p.scaling)),
                    ("Gravity", rate(p.gravity)),
                    ("Speed", rate(p.speed)),
                    ("Damage", rate(p.damage)),
                    ("Jump", rate(p.jump)),
                ];
                for (i, (label, value)) in list.into_iter().enumerate() {
                    button(
                        590. + 319. * (i % 2) as f32,
                        202. + 49. * (i / 2) as f32,
                        314.,
                        setup::Control::Rule(i),
                        format!("{label}    /    {value}"),
                        false,
                    );
                }
                button(
                    590.,
                    454.,
                    633.,
                    op(Op::MapStyle),
                    format!(
                        "Map pickups    /    {}",
                        match p.map_style {
                            lichenthrope::variant::Preset::Original => "As authored",
                            lichenthrope::variant::Preset::Clear => "Clear",
                            lichenthrope::variant::Preset::Sparse => "Sparse • up to five",
                        }
                    ),
                    false,
                );
            }
            1 | 2 => {
                let mut v = self.draft(p);
                let fields = self.fields(p, &mut v, None, false);
                let pages = fields.len().div_ceil(12).max(1);
                let y = if self.page == 2 {
                    let choices = scopes(p.mode);
                    let (scope, label) = choices[self.layer % choices.len()];
                    button(
                        590.,
                        195.,
                        213.,
                        op(Op::Layer),
                        format!("Layer    /    {label}"),
                        true,
                    );
                    if matches!(scope, Scope::Player | Scope::Team | Scope::Powerup) {
                        let max = if matches!(scope, Scope::Powerup) {
                            v.traits.powerups.len().max(1)
                        } else {
                            32
                        };
                        button(
                            809.,
                            195.,
                            74.,
                            op(Op::Target),
                            format!("#{}", self.target % max + 1),
                            false,
                        );
                    }
                    if matches!(scope, Scope::Powerup) {
                        button(888., 195., 59., op(Op::AddPowerup), "+".into(), false);
                        button(952., 195., 59., op(Op::RemovePowerup), "-".into(), false);
                    }
                    button(
                        1017.,
                        195.,
                        206.,
                        op(Op::TraitPage),
                        format!("Page {} of {pages}    >", self.side % pages + 1),
                        false,
                    );
                    240.
                } else if pages > 1 {
                    button(
                        590.,
                        195.,
                        633.,
                        op(Op::TraitPage),
                        format!(
                            "Match options     /     Page {} of {pages}    >",
                            self.side % pages + 1
                        ),
                        false,
                    );
                    240.
                } else {
                    202.
                };
                let offset = self.side % pages * 12;
                for (i, name) in fields.into_iter().enumerate().skip(offset).take(12) {
                    let j = i - offset;
                    button(
                        590. + 319. * (j % 2) as f32,
                        y + 43. * (j / 2) as f32,
                        314.,
                        op(Op::Value(i)),
                        name,
                        false,
                    );
                }
                button(
                    590.,
                    518.,
                    633.,
                    op(Op::Clear),
                    "Reset match options and trait layers".into(),
                    false,
                );
            }
            3 => {
                for i in (self.index * COUNT..self.choices.len()).take(COUNT) {
                    let label = if i < self.stock { "Built-in" } else { "Custom" };
                    button(
                        590.,
                        199. + (i % COUNT) as f32 * 42.,
                        633.,
                        op(Op::Select(i)),
                        format!("{label}   /   {}", self.choices[i].name),
                        self.selected == Some(i),
                    );
                }
                button(590., 506., 150., op(Op::Prev), "<   Previous".into(), false);
                button(1073., 506., 150., op(Op::Next), "Next   >".into(), false);
                button(
                    747.,
                    506.,
                    319.,
                    op(Op::Save),
                    "Save current rules as…".into(),
                    true,
                );
            }
            _ => {
                button(
                    590.,
                    201.,
                    633.,
                    setup::Control::Rule(5),
                    format!(
                        "Scaling    /    {}",
                        match p.scaling {
                            None => "Default",
                            Some(true) => "On",
                            Some(false) => "Off",
                        }
                    ),
                    p.scaling == Some(true),
                );
                for (i, label) in [
                    "Time",
                    "Completion",
                    "Performance",
                    "Response rate",
                    "Stats",
                    "AI",
                    "Equipment",
                ]
                .iter()
                .enumerate()
                {
                    let index = p.rates[i].unwrap_or(if i == 2 { 0 } else { 2 }) as usize;
                    let choices = if i == 2 {
                        &["Off", "Wins", "Losses", "Both"][..]
                    } else {
                        &["Off", "Gentle", "Standard", "Brisk", "Nightmare"][..]
                    };
                    let value = if p.rates[i].is_none() && p.rules.is_some() {
                        "From rules"
                    } else {
                        choices.get(index).copied().unwrap_or("Invalid")
                    };
                    button(
                        590. + 319. * (i % 2) as f32,
                        257. + 53. * (i / 2) as f32,
                        314.,
                        op(Op::Rate(i)),
                        format!("{label}    /    {value}"),
                        p.rates[i].is_some(),
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_builtin_modes_and_trait_pages_are_live() {
        let count = modes::ALL
            .iter()
            .skip(4)
            .map(|&mode| builtins(mode).len())
            .sum::<usize>();
        assert_eq!(count, 40);
        for mode in modes::ALL {
            for saved in builtins(mode) {
                let p = saved.preset;
                let state = p.build(Arena::training()).unwrap();
                let rules = p.variant.unwrap();
                assert_eq!(state.game.options, rules.options);
                assert_eq!(state.rules.traits, rules.traits);
            }
            let mut editor = Editor {
                page: 2,
                ..default()
            };
            let mut p = Preset { mode, ..default() };
            let mut draft = editor.draft(&p);
            let rows = editor.fields(&p, &mut draft, None, false);
            assert_eq!(rows.len(), 36);
            for i in 0..rows.len() {
                editor.apply(&mut p, Op::Value(i), false).unwrap();
            }
            p.build(Arena::training()).unwrap();
            assert_eq!(p.variant.as_ref().unwrap().traits.base.bone, Some(10));
            editor.apply(&mut p, Op::Layer, false).unwrap();
            editor.apply(&mut p, Op::Value(0), true).unwrap();
            assert_eq!(p.variant.unwrap().traits.respawn.bone, Some(400));
        }
    }
    #[test]
    fn saved_variants_survive_new_lobbies_without_replacing_their_rosters_or_maps() {
        let root = std::env::temp_dir().join(format!("lt-saved-rules-{}", std::process::id()));
        let mut p = Preset {
            mode: Mode::Infection,
            ..default()
        };
        let mut ed = Editor {
            page: 1,
            ..default()
        };
        let index = ed
            .fields(&p, &mut ed.draft(&p), None, false)
            .iter()
            .position(|label| label.starts_with("Symmetric"))
            .unwrap();
        ed.apply(&mut p, Op::Value(index), false).unwrap();
        assert!(p.build(Arena::training()).unwrap().game.options.symmetric);
        persist(&root, "Mine", "This is the description", &p).unwrap();
        assert!(persist(&root, "mine", "", &p).is_err());
        assert!(persist(&root, "INFECTION", "", &p).is_err());
        p.variant = None;
        p.seed = 733;
        p.map = Some("level.xml".into());
        p.seats[0].profile = "Hail".into();
        ed.page = 3;
        ed.variants(&p, &root);
        let last = ed.choices.len() - 1;
        assert_eq!(last, ed.stock);
        ed.apply(&mut p, Op::Select(last), false).unwrap();
        assert_eq!(ed.help(None), "This is the description");
        assert_eq!(p.seats[0].profile, "Hail");
        assert_eq!(p.seed, 733);
        assert_eq!(p.map.as_deref(), Some("level.xml"));
        assert!(p.variant.unwrap().options.symmetric);
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn all_scaling_channels_and_pickup_settings_resolve_at_genesis() {
        let mut p = Preset {
            mode: Mode::Survival,
            scaling: Some(true),
            ..default()
        };
        let mut ed = Editor::default();
        for i in 0..7 {
            ed.apply(&mut p, Op::Rate(i), true).unwrap();
        }
        ed.apply(&mut p, Op::MapStyle, false).unwrap();
        let s = p.build(Arena::training()).unwrap();
        let d = s.rules.difficulty;
        assert_eq!(
            [
                d.time,
                d.completion,
                d.performance,
                d.rate,
                d.stats,
                d.ai,
                d.equipment
            ],
            [4, 4, 3, 4, 4, 4, 4]
        );
        assert!(s.arena.pickups.is_empty());
    }
}
