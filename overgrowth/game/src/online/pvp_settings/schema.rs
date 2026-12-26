// SPDX-License-Identifier: Apache-2.0
//! Competitive option declarations, labels, wire indices and gameplay lookup.
//! Stored values are **indices**. Runtime consumers use the corresponding
//! gameplay numbers, including the unchanged sentinel for inherited traits.
use super::BTreeMap;

const INHERIT: i32 = i32::MIN;
const PERCENTAGES: &[i32] = &[
    0, 10, 25, 50, 60, 70, 75, 80, 85, 90, 95, 100, 105, 110, 115, 120, 125, 130, 140, 150, 175,
    200, 250, 300, 400, 500, 1000,
];
const SECONDS: &[i32] = &[
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 12, 15, 20, 25, 30, 45, 60, 90, 120, 180, 300,
];
const POINTS: &[i32] = &[
    -25, -10, -5, -4, -3, -2, -1, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 15, 20, 25, 50, 100,
];
const RACES: &[&str] = &["Mouse", "Rabbit", "Cat", "Dog", "Wolf"];
const RABBIT: i32 = 1;
const WOLF: i32 = 4;
pub(in crate::online) fn title(key: &str) -> Option<&'static str> {
    Some(match key {
        "deathmatch" => "Deathmatch",
        "team_deathmatch" => "Team Deathmatch",
        "ctf" => "Capture the Flag",
        "blade" => "Heavenly Blade",
        "hill" => "King of the Hill",
        "juggernaut" => "Big Bad Wolf",
        "infection" => "Infection",
        "vip" => "VIP",
        "territories" => "Territories",
        "assault" => "Assault",
        _ => return None,
    })
}
fn hint(key: &str) -> Option<&'static str> {
    Some(match key {
        "time" => "Set the length of each round. Objectives in progress can trigger sudden death.",
        "rounds" => "Play this many rounds before deciding the match.",
        "respawn" => "Wait this long after a defeat before returning to play.",
        "growth" => "Add this delay for every previous death in the current round.",
        "respawn_kill" => "Bring fallen teammates back when your team kills an opponent.",
        "spawn_duration" => "Apply respawn traits for this long after each deployment.",
        "friendly_fire" => {
            "Let teammates injure each other. Betrayals use the mode’s scoring rules."
        }
        "home_to_score" => "Your team's flag must be at its base before an enemy flag scores.",
        "return_time" => {
            "Time for one defender to recover a dropped flag. More defenders speed up recovery."
        }
        "reset_time" => "Return a loose objective to its starting point after this delay.",
        "sudden_death" => "Extend the clock while an objective is contested or in progress.",
        "scoring" => {
            "Combine individual scores by sum, lowest member or highest member. Team control pays once per occupied hill."
        }
        "limit" => "Reach this score to win the round.",
        "move_time" => "Change the active destination on a timer or the selected event.",
        "lock" => "A captured territory cannot change hands again this round.",
        "next_delay" => "Wait this long before giving the next Big Bad Wolf their powers.",
        "allies" => "Everyone except the current Big Bad Wolf fights on the same side.",
        "team_change" => "Choose who can move players between teams and when.",
        "influence" => "Nearby teammates receive the VIP proximity traits within this distance.",
        "bomb_mode" => "Choose personal team blades, one defending team, or one shared blade.",
        "reset_disarm" => {
            "Return a disarmed blade to its spawn instead of dropping it on the pedestal."
        }
        "arm_time" => "Stay on an enemy pedestal with the blade until it is planted.",
        "fuse" => "Defenders have this much time to disarm a planted blade.",
        _ => return None,
    })
}

#[derive(Clone)]
pub(super) struct Field {
    pub(super) key: String,
    pub(super) label: String,
    pub(super) path: String,
    pub(super) help: String,
    pub(super) values: Vec<i32>,
    pub(super) labels: Vec<String>,
    pub(super) normal: i32,
}
impl Field {
    fn new(key: &str, label: &str, path: &str, values: &[i32], normal: i32) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            path: path.into(),
            help: String::new(),
            values: values.to_vec(),
            labels: Vec::new(),
            normal,
        }
    }
    fn labels(mut self, labels: &[&str]) -> Self {
        self.labels = labels.iter().map(|s| (*s).to_owned()).collect();
        self
    }
    fn help(mut self, help: &str) -> Self {
        self.help = help.into();
        self
    }
    fn fill_labels(&mut self, unit: &str) {
        if self.labels.is_empty() {
            self.labels = self.values.iter().map(|v| format!("{v}{unit}")).collect();
        }
    }
    pub(super) fn default_index(&self) -> usize {
        self.values
            .iter()
            .position(|v| *v == self.normal)
            .unwrap_or(0)
    }
    pub(super) fn lookup(&self, index: i32) -> i32 {
        self.values
            .get(index as usize)
            .or_else(|| self.values.get(self.default_index()))
            .copied()
            .unwrap_or(0)
    }
}

fn toggle(key: &str, label: &str, path: &str, normal: i32) -> Field {
    Field::new(key, label, path, &[0, 1], normal).labels(&["No", "Yes"])
}
fn time(key: &str, label: &str, path: &str, normal: i32, zero: &str) -> Field {
    let mut f = Field::new(key, label, path, SECONDS, normal);
    f.fill_labels(" s");
    f.labels[0] = zero.into();
    f
}

#[derive(Default)]
pub(super) struct Catalog<'a> {
    // Keep the original catalog indices even when a category is hidden.
    pub(super) items: Vec<(i32, &'a str, bool)>,
    pub(super) extra: Vec<Field>,
}
pub(super) struct Extra<'a> {
    pub(super) key: &'a str,
    pub(super) label: &'a str,
    pub(super) modes: &'a str,
    pub(super) path: &'a str,
    pub(super) help: &'a str,
    pub(super) labels: Vec<&'a str>,
    pub(super) default: i32,
}

impl Catalog<'_> {
    pub(super) fn register(&mut self, mode: &str, field: Extra<'_>) {
        if field.labels.is_empty()
            || (!field.modes.is_empty() && !field.modes.split(',').any(|m| m == "pvp" || m == mode))
        {
            return;
        }
        let path = if field.path.is_empty() {
            "Mods"
        } else {
            field.path
        };
        let ids = (0..field.labels.len() as i32).collect::<Vec<_>>();
        self.extra.push(
            Field::new(field.key, field.label, path, &ids, field.default)
                .labels(&field.labels)
                .help(field.help),
        );
    }

    fn map_weapons(&self) -> Field {
        let mut values = vec![0, 1];
        let mut labels = vec!["Map default".into(), "Random".into()];
        for &(id, label, _) in &self.items {
            values.extend([1 + id, -id]);
            labels.push(format!("Only {label}"));
            labels.push(format!("Exclude {label}"));
        }
        let mut f = Field::new(
            "map_weapons",
            "Map weapons",
            "Weapons and powerups",
            &values,
            0,
        )
        .help("Replace or filter loose weapons at map load.");
        f.labels = labels;
        f
    }
}

fn player_traits(catalog: &Catalog) -> Vec<Field> {
    const H: &str = "Shields and health";
    const W: &str = "Weapons and damage";
    const M: &str = "Movement";
    const V: &str = "Vision";
    const A: &str = "Appearance";
    const REGEN: &[i32] = &[0, 1, 2, 3, 5, 10, 15, 20, 25, 50, 100];
    let health = &PERCENTAGES[1..];
    let mut out=vec![
        Field::new("bone","Bone health",H,health,100).help("Higher values absorb more blunt damage. Changing roles preserves the fraction of health remaining."),
        Field::new("bone_regen","Bone healing per second",H,REGEN,0),
        Field::new("bleed","Bleed health",H,health,100).help("Higher values let a fighter sustain more blood loss."),
        Field::new("bleed_regen","Bleed healing per second",H,REGEN,0),
        Field::new("vampirism","Vampirism",H,PERCENTAGES,0).help("Recover a share of the damage dealt to opponents."),
        Field::new("chokeable","Can be chokeheld",H,&[0,1,2],1).labels(&["Never","By unseen enemies","Always"])
            .help("By unseen enemies allows a rear grab only until you or a teammate sharing vision recognizes the attacker."),
        toggle("assassinate","Can be assassinated",H,1).help("Disable to allow a hold without a finishing attack."),
        Field::new("assassination","Assassination vulnerability",H,PERCENTAGES,0),
        toggle("convertible","Can be converted",H,1).help("Allow an opponent to recruit this player on defeat in Infection."),
        toggle("convert","Can convert",H,0).help("In Infection, recruit defeated opponents who can be converted."),
        Field::new("damage","Damage",W,PERCENTAGES,100),
        Field::new("choke_damage","Unarmed choke damage",W,PERCENTAGES,100),
        toggle("can_choke","Can start chokeholds",W,1),
    ];
    for (i, label) in ["Left hand", "Right hand", "Left belt", "Right belt"]
        .into_iter()
        .enumerate()
    {
        let mut f=Field::new(&format!("weapon{i}"),label,W,&[0],0).labels(&["None"])
            .help("Equip this slot when the layer becomes active. Two-handed equipment uses both hands.");
        for &(id, name, belt) in &catalog.items {
            if i < 2 || belt {
                f.labels.push(name.into());
                f.values.push(id);
            }
        }
        out.push(f);
    }
    out.extend([
        toggle("pickup","Weapon pickup",W,1),
        Field::new("throw_speed","Throw speed",W,PERCENTAGES,100),
        Field::new("throw_distance","Throw targeting distance",W,PERCENTAGES,100),
        toggle("regenerate","Replace dropped weapons",W,0).help("Refill a free assigned slot 1.5 seconds after its weapon leaves your inventory."),
        Field::new("speed","Movement speed",M,PERCENTAGES,100),
        Field::new("carry_speed","Speed while holding an opponent",M,PERCENTAGES,100),
        Field::new("gravity","Gravity",M,PERCENTAGES,100),
        Field::new("jump","Jump strength",M,PERCENTAGES,100),
        Field::new("incline","Uphill resistance",M,PERCENTAGES,100),
        Field::new("decline","Downhill acceleration",M,PERCENTAGES,100),
        toggle("see_all","See all enemies",V,0).help("Track enemies even outside the normal field of view. Enable Mark seen enemies to show them."),
        toggle("markers","Mark seen enemies",V,0).help("Show waypoints over enemies you or your team have recognized. Sightings still count for chokeholds when this is off."),
    ]);
    let mut times = vec![
        0, 100, 250, 500, 750, 1000, 1500, 2000, 3000, 5000, 10000, 15000, 30000,
    ];
    let mut durations = vec![
        "Instant", "0.1 s", "0.25 s", "0.5 s", "0.75 s", "1 s", "1.5 s", "2 s", "3 s", "5 s",
        "10 s", "15 s", "30 s",
    ];
    out.push(
        Field::new("recognition", "Recognition delay", V, &times, 1500)
            .labels(&durations)
            .help("Continuous sight required before an enemy is recognized."),
    );
    times.push(-1);
    durations.push("Never");
    out.push(
        Field::new("memory", "Lost vision delay", V, &times, 3000)
            .labels(&durations)
            .help("How long an enemy stays recognized after leaving view."),
    );
    out.push(
        toggle("share", "Share sightings", V, 1).help("Report confirmed enemies to teammates."),
    );
    out.push(Field::new("race", "Race", A, &[0, 1, 2, 3, 4], RABBIT).labels(RACES));
    out.push(Field::new("camo", "Camouflage", A, &[0, 1, 2], 0).labels(&[
        "None",
        "Translucent",
        "Nearly invisible",
    ]));
    let mut mult = PERCENTAGES.to_vec();
    mult.push(-1);
    for (key, label, help) in [
        (
            "recognition_mult",
            "Time to be recognized",
            "Multiply an observer's recognition delay for this player.",
        ),
        (
            "memory_mult",
            "Time to be forgotten",
            "Multiply how long an observer remembers this player.",
        ),
    ] {
        let mut f = Field::new(key, label, A, &mult, 100).help(help);
        f.labels = mult
            .iter()
            .map(|n| match n {
                -1 => "Never".into(),
                0 => "Instant".into(),
                _ => format!("{n}%"),
            })
            .collect();
        out.push(f);
    }
    out.push(Field::new("waypoint","Waypoint",A,&[0,1,2],0).labels(&["None","When seen","Always"])
        .help("Show this player to enemies even when they have Mark seen enemies off. Objective waypoints have separate settings."));
    out.push(
        Field::new("color", "Forced color", A, &[0, 1, 2, 3, 4, 5, 6, 7, 8], 0).labels(&[
            "None", "Blue", "Red", "Green", "Gold", "Purple", "Cyan", "Orange", "Pink",
        ]),
    );
    for f in &mut out {
        f.fill_labels("%");
        if f.key == "assassination" {
            f.labels[0] = "Instant kill".into();
        }
    }
    out.extend(catalog.extra.iter().cloned());
    out
}

#[derive(Default)]
pub(super) struct Schema {
    pub(super) mode: String,
    pub(super) fields: Vec<Field>,
    pub(super) index: BTreeMap<String, usize>,
}
impl Schema {
    fn add(&mut self, mut f: Field) {
        f.fill_labels("");
        if f.help.is_empty() {
            f.help = hint(&f.key)
                .map(str::to_owned)
                .unwrap_or_else(|| format!("{} for this ruleset.", f.label));
        }
        self.index.insert(f.key.clone(), self.fields.len());
        f.key = format!("pvp.{}.{}", self.mode, f.key);
        self.fields.push(f);
    }

    fn layer(&mut self, traits: &[Field], layer: &str, path: &str, defaults: &[(&str, i32)]) {
        let base = layer == "base";
        for mut f in traits.iter().cloned() {
            if f.key == "race" {
                f.help = if base {
                    "Choose the starting race for players and bots. Wolves cannot carry weapons."
                } else {
                    "Unchanged keeps the previous race. Wolves cannot carry weapons."
                }
                .into();
            }
            if !base {
                f.values.insert(0, INHERIT);
                f.labels.insert(0, "Unchanged".into());
                f.normal = defaults
                    .iter()
                    .find(|(key, _)| *key == f.key)
                    .map_or(INHERIT, |(_, v)| *v);
            }
            if f.help.is_empty() {
                f.help = if base {
                    "Starting value for every player."
                } else {
                    "Unchanged keeps the value from the previous trait layer."
                }
                .into();
            }
            f.key = format!("{layer}.{}", f.key);
            f.path = format!("{path}/{}", f.path);
            self.add(f);
        }
    }
    fn markers(&mut self, key: &str, label: &str) {
        let path = "General settings/Objective waypoints";
        for (side, caption, help) in [
            ("friendly", "Friendly", "friendly and neutral"),
            ("enemy", "Enemy", "opposing"),
        ] {
            self.add(
                toggle(
                    &format!("markers_{side}_{key}"),
                    &format!("{caption} {label}"),
                    path,
                    1,
                )
                .help(&format!("Mark {help} {label} on each player's screen.")),
            );
        }
    }
    fn score(&mut self, path: &str, key: &str, label: &str, normal: i32) {
        self.add(
            Field::new(key, label, path, POINTS, normal)
                .help("Points awarded for this event. Negative values deduct points."),
        );
    }
    fn sudden(&mut self, path: &str) {
        self.add(
            Field::new(
                "sudden_death",
                "Sudden death",
                path,
                &[-1, 0, 5, 10, 15, 30, 60, 120, 180, 300],
                30,
            )
            .labels(&[
                "Unlimited",
                "Off",
                "5 s",
                "10 s",
                "15 s",
                "30 s",
                "1 min",
                "2 min",
                "3 min",
                "5 min",
            ]),
        );
    }
    fn goals(&mut self, path: &str) {
        let hill = self.mode == "hill";
        let mut choices = vec![0, 10, 15, 30, 45, 60, 90, 120, 180, 300];
        let mut labels = vec![
            "Fixed", "10 s", "15 s", "30 s", "45 s", "1 min", "90 s", "2 min", "3 min", "5 min",
        ];
        if !hill {
            self.add(toggle("goals", "Goal zones", path, 0));
            choices.extend([-1, -2]);
            labels.extend(["On arrival", "On role change"]);
        }
        self.add(
            Field::new(
                "move_time",
                "Zone movement",
                path,
                &choices,
                if hill { 60 } else { -1 },
            )
            .labels(&labels),
        );
        self.add(
            Field::new("random_order", "Movement order", path, &[0, 1], 0)
                .labels(&["Sequence", "Random"]),
        );
    }
    pub(super) fn build(mode: &str, catalog: &Catalog) -> Self {
        let Some(name) = title(mode) else {
            return Self::default();
        };
        let traits = player_traits(catalog);
        let mut s = Self {
            mode: mode.into(),
            ..Self::default()
        };
        let deathmatch = matches!(mode, "deathmatch" | "team_deathmatch");
        let general = "General settings";
        let respawn = "General settings/Respawn settings";
        let advanced = "General settings/Respawn settings/Advanced respawn";
        let mods = &format!("{advanced}/Modifiers");
        let custom = &format!("{name} settings");
        let scoring = &format!("{custom}/Scoring");
        if mode != "ctf" && !deathmatch {
            s.add(Field::new(
                "rounds",
                "Rounds",
                general,
                &[1, 2, 3, 4, 5, 7, 9, 10, 15],
                1,
            ));
        }
        s.add(
            Field::new(
                "time",
                "Time limit",
                general,
                &[
                    0, 60, 120, 180, 300, 480, 600, 720, 900, 1200, 1800, 2700, 3600,
                ],
                if mode == "infection" { 300 } else { 0 },
            )
            .labels(&[
                "Unlimited",
                "1 min",
                "2 min",
                "3 min",
                "5 min",
                "8 min",
                "10 min",
                "12 min",
                "15 min",
                "20 min",
                "30 min",
                "45 min",
                "60 min",
            ]),
        );
        s.layer(&traits, "base", "General settings/Player traits", &[]);
        if matches!(
            mode,
            "ctf" | "hill" | "territories" | "assault" | "vip" | "juggernaut"
        ) {
            s.markers("zone", "zones");
        }
        if matches!(mode, "ctf" | "assault") {
            s.markers("base", "bases");
        }
        if mode == "ctf" {
            s.markers("flag", "flags");
        }
        if matches!(mode, "blade" | "assault") {
            s.markers("blade", "objective blades");
        }
        if matches!(mode, "vip" | "juggernaut") {
            s.markers(
                "role",
                if mode == "vip" {
                    "VIPs"
                } else {
                    "Big Bad Wolves"
                },
            );
        }
        s.add(time("respawn", "Respawn time", respawn, 3, "Instant"));
        s.add(time(
            "suicide_delay",
            "Suicide penalty",
            respawn,
            0,
            "Instant",
        ));
        s.add(time(
            "betrayal_delay",
            "Betrayal penalty",
            respawn,
            0,
            "Instant",
        ));
        if !deathmatch {
            s.add(
                Field::new(
                    "lives",
                    "Lives per round",
                    respawn,
                    &[0, 1, 2, 3, 4, 5, 10, 15, 20, 25, 50],
                    0,
                )
                .labels(&[
                    "Unlimited",
                    "1",
                    "2",
                    "3",
                    "4",
                    "5",
                    "10",
                    "15",
                    "20",
                    "25",
                    "50",
                ]),
            );
        }
        s.add(
            toggle("sync_respawn", "Synchronize team respawns", mods, 0)
                .help("Respawn waiting teammates together when the first timer ends."),
        );
        s.add(time("growth", "Extra time per death", mods, 0, "Off"));
        s.add(toggle("respawn_kill", "Respawn on team kill", mods, 0));
        let spawn = &format!("{advanced}/Respawn traits");
        s.add(time("spawn_duration", "Duration", spawn, 0, "Off"));
        s.layer(&traits, "respawn", spawn, &[]);
        s.add(toggle("friendly_fire", "Friendly fire", general, 0));
        s.add(
            toggle("boot", "Betrayal booting", general, 0)
                .help("Disconnect a remote player after three friendly kills in a match."),
        );
        s.add(catalog.map_weapons());
        for (layer, label, settings) in [
            ("custom", "Custom", &[][..]),
            ("haste", "Haste", &[("speed", 150)][..]),
            ("guard", "Guard", &[("bone", 200), ("bleed", 200)][..]),
        ] {
            let group = &format!("Weapons and powerups/Powerup traits/{label}");
            s.add(time(
                &format!("{layer}_duration"),
                "Duration",
                group,
                30,
                "Off",
            ));
            s.layer(&traits, layer, group, settings);
        }
        if deathmatch || matches!(mode, "blade" | "hill") {
            let mut choices = vec![0, 1, 2];
            let mut labels = vec!["Sum of team", "Lowest member", "Highest member"];
            if mode == "hill" {
                choices.push(3);
                labels.push("Team control");
            }
            s.add(
                Field::new(
                    "scoring",
                    "Team scoring",
                    scoring,
                    &choices,
                    if mode == "hill" { 3 } else { 0 },
                )
                .labels(&labels),
            );
        }
        if deathmatch || matches!(mode, "juggernaut" | "infection" | "vip") {
            s.score(scoring, "suicide", "Suicide", -1);
            s.score(scoring, "betrayal", "Betrayal", -1);
        }
        if deathmatch || matches!(mode, "hill" | "blade" | "juggernaut" | "vip") {
            s.score(scoring, "kill", "Kill", deathmatch.into());
        }
        match mode {
            "deathmatch" | "team_deathmatch" => {
                for (key, label) in [
                    ("assist", "Assist"),
                    ("leader_kill", "Leader kill bonus"),
                    ("weapon_kill", "Weapon bonus"),
                    ("melee_kill", "Unarmed bonus"),
                    ("throw_kill", "Thrown weapon bonus"),
                    ("fall_kill", "Fall bonus"),
                    ("spree", "Killing spree bonus"),
                    ("assassination_kill", "Assassination bonus"),
                    ("elimination", "Elimination bonus"),
                ] {
                    s.score(scoring, key, label, 0);
                }
                s.layer(&traits, "leader", &format!("{custom}/Leader traits"), &[]);
            }
            "ctf" => {
                s.sudden(custom);
                s.add(toggle("home_to_score", "Require home flag", custom, 0));
                s.add(
                    Field::new(
                        "return_time",
                        "Flag return time",
                        custom,
                        &[-1, 0, 1, 2, 3, 5, 10, 15, 30],
                        3,
                    )
                    .labels(&[
                        "Disabled", "Instant", "1 s", "2 s", "3 s", "5 s", "10 s", "15 s", "30 s",
                    ]),
                );
                s.add(time("reset_time", "Unattended reset", custom, 30, "Off"));
                s.add(toggle("respawn_cap", "Respawn on capture", mods, 0));
                s.layer(
                    &traits,
                    "carrier",
                    &format!("{custom}/Flag carrier traits"),
                    &[("speed", 80), ("jump", 85)],
                );
            }
            "blade" => {
                s.score(scoring, "carry_points", "Holding the blade per second", 1);
                s.score(scoring, "carrier_kill", "Kill as carrier", 0);
                s.score(scoring, "takedown", "Kill the carrier", 0);
                s.layer(&traits, "carrier", &format!("{custom}/Carrier traits"), &[]);
            }
            "hill" => {
                s.score(scoring, "hill_points", "On hill per second", 0);
                s.score(scoring, "uncontested", "Uncontested per second", 1);
                s.score(scoring, "off_hill", "Off hill per second", 0);
                s.goals(custom);
                s.layer(&traits, "hill", &format!("{custom}/On hill traits"), &[]);
            }
            "juggernaut" => {
                s.score(scoring, "takedown", "Kill the Big Bad Wolf", 1);
                s.score(scoring, "carrier_kill", "Kill as the Big Bad Wolf", 1);
                s.score(scoring, "arrival", "Goal arrival", 0);
                s.add(
                    Field::new("first", "First Big Bad Wolf", custom, &[0, 1, 2], 0).labels(&[
                        "Random",
                        "First kill",
                        "First death",
                    ]),
                );
                s.add(
                    Field::new("next", "Next Big Bad Wolf", custom, &[0, 1, 2, 3], 0).labels(&[
                        "Killer",
                        "Victim",
                        "Unchanged",
                        "Random",
                    ]),
                );
                s.add(time("next_delay", "Succession delay", custom, 3, "Instant"));
                s.add(toggle(
                    "allies",
                    "Allied against the Big Bad Wolf",
                    custom,
                    1,
                ));
                s.add(toggle("revive", "Respawn on Big Bad Wolf death", custom, 0));
                s.goals(custom);
                s.layer(
                    &traits,
                    "juggernaut",
                    &format!("{custom}/Big Bad Wolf traits"),
                    &[
                        ("race", WOLF),
                        ("bone", 250),
                        ("bleed", 250),
                        ("speed", 80),
                        ("damage", 150),
                    ],
                );
            }
            "infection" => {
                s.score(scoring, "assist", "Assist", 0);
                s.score(scoring, "human_kill", "Kill as human", 1);
                s.score(scoring, "zombie_kill", "Kill as zombie", 1);
                s.score(scoring, "last_bonus", "Last survivor bonus", 2);
                s.add(
                    toggle("symmetric", "Symmetric conversion", custom, 0).help(
                        "Teams recruit enemies on kills. The base traits apply to every team.",
                    ),
                );
                s.add(
                    toggle("conversion_win", "Win by conversion", custom, 0)
                        .help("End the round when only one faction remains."),
                );
                s.add(
                    Field::new("next", "Next starting zombie", custom, &[0, 1, 2, 3], 3).labels(&[
                        "Winner",
                        "First infected",
                        "Unchanged",
                        "Random",
                    ]),
                );
                s.add(
                    Field::new(
                        "zombies",
                        "Initial zombies",
                        "",
                        &[1, 2, 3, 4, 5, 6, 8, -10, -20, -25, -33, -50, -75],
                        1,
                    )
                    .labels(&[
                        "1", "2", "3", "4", "5", "6", "8", "10%", "20%", "25%", "33%", "50%", "75%",
                    ]),
                );
                s.layer(
                    &traits,
                    "zombie",
                    &format!("{custom}/Zombie traits"),
                    &[
                        ("convert", 1),
                        ("convertible", 0),
                        ("speed", 120),
                        ("color", 3),
                    ],
                );
                s.layer(
                    &traits,
                    "alpha",
                    &format!("{custom}/Alpha zombie traits"),
                    &[],
                );
                s.layer(
                    &traits,
                    "last",
                    &format!("{custom}/Last survivor traits"),
                    &[],
                );
            }
            "vip" => {
                for (key, label, normal) in [
                    ("takedown", "Kill a VIP", 1),
                    ("vip_death", "VIP death", 0),
                    ("vip_betrayal", "VIP betrayal", 0),
                    ("carrier_kill", "Kill as VIP", 0),
                    ("arrival", "Goal arrival", 0),
                ] {
                    s.score(scoring, key, label, normal);
                }
                s.add(
                    Field::new("next", "Next VIP", custom, &[0, 1, 2], 2).labels(&[
                        "Next death",
                        "Unchanged",
                        "Random",
                    ]),
                );
                s.add(toggle("end_on_death", "VIP death ends round", custom, 0));
                s.add(toggle("asymmetric", "One-sided VIP", "", 0));
                s.goals(custom);
                s.add(
                    Field::new(
                        "influence",
                        "Influence radius",
                        &format!("{custom}/Proximity traits"),
                        &[0, 2, 3, 4, 5, 8, 10, 12, 15, 25, 50],
                        0,
                    )
                    .labels(&[
                        "Off", "2 m", "3 m", "4 m", "5 m", "8 m", "10 m", "12 m", "15 m", "25 m",
                        "50 m",
                    ]),
                );
                s.layer(
                    &traits,
                    "vip_team",
                    &format!("{custom}/VIP team traits"),
                    &[],
                );
                s.layer(
                    &traits,
                    "proximity",
                    &format!("{custom}/Proximity traits"),
                    &[],
                );
                s.layer(&traits, "vip", &format!("{custom}/VIP traits"), &[]);
            }
            "territories" => {
                s.add(toggle("lock", "Lock after capture", custom, 0));
                s.sudden(custom);
                s.add(toggle("asymmetric", "One-sided territories", "", 0));
                s.add(time("capture_time", "Capture time", "", 5, "Instant"));
                s.score(scoring, "hold_points", "Holding a territory per second", 1);
                s.layer(
                    &traits,
                    "attacker",
                    &format!("{custom}/Attacker traits"),
                    &[],
                );
                s.layer(
                    &traits,
                    "defender",
                    &format!("{custom}/Defender traits"),
                    &[],
                );
            }
            "assault" => {
                s.add(toggle("reset_disarm", "Reset on disarm", custom, 1));
                s.add(time("arm_time", "Arming time", custom, 3, "Instant"));
                s.add(time("disarm_time", "Disarming time", custom, 5, "Instant"));
                s.add(time("fuse", "Fuse", custom, 15, "Instant"));
                s.add(time("reset_time", "Blade reset", custom, 30, "Instant"));
                s.sudden(custom);
                s.layer(
                    &traits,
                    "carrier",
                    &format!("{custom}/Bomb carrier traits"),
                    &[],
                );
                s.add(
                    Field::new("bomb_mode", "Blade distribution", "", &[0, 1, 2], 0).labels(&[
                        "One per team",
                        "One defending team",
                        "Neutral blade",
                    ]),
                );
            }
            _ => {}
        }
        if mode != "juggernaut" {
            let mut teams = vec![0, 2, 3, 4, 6, 8];
            let mut labels = vec![
                "Lobby teams",
                "2 teams",
                "3 teams",
                "4 teams",
                "6 teams",
                "8 teams",
            ];
            if deathmatch || matches!(mode, "hill" | "blade") {
                teams.push(1);
                labels.push("Free for all");
            }
            s.add(
                Field::new("teams", "Teams", "", &teams, 0)
                    .labels(&labels)
                    .help("Use lobby assignments or divide the roster evenly."),
            );
        }
        if !deathmatch && mode != "ctf" {
            let limit = match mode {
                "assault" => 3,
                "vip" => 5,
                "juggernaut" => 10,
                "infection" => 25,
                _ => 100,
            };
            s.add(Field::new(
                "limit",
                if mode == "assault" {
                    "Detonations to win"
                } else {
                    "Score to win"
                },
                "",
                &[
                    1, 2, 3, 4, 5, 10, 15, 20, 25, 30, 50, 60, 75, 90, 100, 120, 150, 180, 200,
                    250, 300, 500, 1000,
                ],
                limit,
            ));
        }
        s.add(
            Field::new("team_change", "Team changing", "", &[0, 1, 2], 2).labels(&[
                "Leader only",
                "Pre-game only",
                "Always",
            ]),
        );
        s
    }
    pub(super) fn field(&self, key: &str) -> Option<&Field> {
        self.fields.get(*self.index.get(key)?)
    }
    pub(super) fn choice(&self, key: &str, value: i32) -> Option<usize> {
        self.field(key)?.values.iter().position(|v| *v == value)
    }

    pub(super) fn rule(
        &self,
        key: &str,
        dm: bool,
        ctf: bool,
        choice: impl Fn(&str, bool) -> i32,
    ) -> i32 {
        if self.mode.is_empty() {
            return 0;
        }
        let legacy: &[i32] = match key {
            "rounds" if dm || ctf => &[1, 3, 5, 7],
            "limit" if ctf => &[1, 3, 5, 10],
            "limit" if dm => &[5, 10, 25, 50, 100],
            "lives" if dm => &[0, 1, 2, 3, 5, 10],
            _ => &[],
        };
        if !legacy.is_empty() {
            let prefix = if ctf {
                "og-online-ctf."
            } else {
                "og-online-deathmatch."
            };
            let index = choice(&format!("{prefix}{key}"), true);
            return legacy.get(index as usize).copied().unwrap_or(legacy[0]);
        }
        self.field(key)
            .map_or(0, |f| f.lookup(choice(&f.key, false)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fmt::Write;

    fn fixture(mode: &str) -> Catalog<'static> {
        let mut catalog = Catalog {
            items: vec![(1, "A", true), (3, "C", false)],
            extra: Vec::new(),
        };
        catalog.register(
            mode,
            Extra {
                key: "mod.extra",
                label: "Labels",
                modes: "ctf,hill",
                default: 1,
                path: "",
                help: "",
                labels: vec!["x", "y"],
            },
        );
        catalog
    }

    #[test]
    fn native_schema_order_and_values() {
        // Captured from the original Schema::Build with catalog B hidden and
        // the test trait enabled in CTF and Hill. Each digest covers every
        // label, path, explanation, default index, cooked value and choice.
        let reference = [
            ("assault", 260, 0xb26aa0bc9d1f01d6u64),
            ("blade", 254, 0x3a8b81d59e00fd2e),
            ("ctf", 262, 0x9b45f58a1a20f544),
            ("deathmatch", 257, 0x7e8f1da56715abb0),
            ("hill", 262, 0x75d27724ede6f8fe),
            ("infection", 333, 0x7c005f7c8c63ca8d),
            ("juggernaut", 264, 0x9855a573222c9f6b),
            ("team_deathmatch", 257, 0x7b5aa91b0c338511),
            ("territories", 292, 0xa61a7f3bcfeddd55),
            ("vip", 342, 0x80f183e382fb19bb),
        ];
        for (mode, n, hash) in reference {
            let s = Schema::build(mode, &fixture(mode));
            assert_eq!(s.fields.len(), n, "{mode}");
            let mut rows = String::new();
            for f in &s.fields {
                assert_eq!(f.values.len(), f.labels.len(), "{}", f.key);
                write!(
                    rows,
                    "{}|{}|{}|{}|{}",
                    f.key,
                    f.label,
                    f.path,
                    f.help,
                    f.default_index()
                )
                .unwrap();
                for v in &f.values {
                    write!(rows, "|{v}").unwrap();
                }
                for label in &f.labels {
                    write!(rows, "|{label}").unwrap();
                }
                rows.push('\n');
            }
            let digest = rows.bytes().fold(0xcbf29ce484222325u64, |h, b| {
                (h ^ u64::from(b)).wrapping_mul(0x100000001b3)
            });
            assert_eq!(digest, hash, "{mode}");
        }
    }
    #[test]
    fn role_defaults_and_legacy_choices() {
        let wolf = Schema::build("juggernaut", &Catalog::default());
        assert_eq!(wolf.rule("base.race", false, false, |_, _| -1), RABBIT);
        assert_eq!(wolf.rule("juggernaut.race", false, false, |_, _| -1), WOLF);
        assert_eq!(
            wolf.rule("juggernaut.race", false, false, |_, _| 0),
            INHERIT
        );
        assert_eq!(wolf.rule("juggernaut.race", false, false, |_, _| 1), 0);
        assert_eq!(wolf.rule("base.race", false, false, |_, _| 555), RABBIT);
        let dm = Schema::build("deathmatch", &Catalog::default());
        assert_eq!(
            dm.rule("limit", true, false, |key, legacy| {
                assert!(legacy);
                assert_eq!(key, "og-online-deathmatch.limit");
                2
            }),
            25
        );
        assert_eq!(dm.rule("rounds", true, false, |_, _| 3), 7);
        assert_eq!(dm.rule("lives", true, false, |_, _| 5), 10);
        let ctf = Schema::build("ctf", &fixture("ctf"));
        assert_eq!(ctf.rule("limit", false, true, |_, _| 3), 10);
        assert_eq!(ctf.rule("carrier.speed", false, true, |_, _| -1), 80);
        assert_eq!(ctf.rule("carrier.jump", false, true, |_, _| -1), 85);
    }
    #[test]
    fn extra_traits_and_stable_catalog_indices() {
        let ctf = Schema::build("ctf", &fixture("ctf"));
        assert_eq!(ctf.choice("base.weapon1", 3), Some(2));
        assert_eq!(ctf.choice("base.weapon3", 3), None);
        assert_eq!(ctf.choice("map_weapons", -3), Some(5));
        assert_eq!(
            ctf.rule("carrier.mod.extra", false, true, |key, b| {
                assert_eq!(key, "pvp.ctf.carrier.mod.extra");
                assert!(!b);
                2
            }),
            1
        );
        assert_eq!(
            ctf.rule("carrier.mod.extra", false, true, |_, _| -1),
            INHERIT
        );
        assert_eq!(ctf.rule("base.mod.extra", false, true, |_, _| -1), 1);
        assert!(
            Schema::build("vip", &fixture("vip"))
                .field("vip.mod.extra")
                .is_none()
        );
        assert!(
            Schema::build("survival", &fixture("survival"))
                .fields
                .is_empty()
        );
    }
}
