// SPDX-License-Identifier: Apache-2.0
//! Mode-specific defaults from Online/lobby_variants.cpp. Presets store
//! gameplay values, resolved against the current schema on application.
#[derive(Clone, Copy)]
pub(super) enum Setting {
    Choice(i32),
    Category(&'static str),
}
use Setting::{Category, Choice};

pub(super) struct Preset {
    pub name: &'static str,
    pub description: &'static str,
    pub values: &'static [(&'static str, Setting)],
}

pub(super) fn defaults(mode: &str) -> &'static [Preset] {
    match mode {
        "deathmatch" => &[
            Preset {
                name: "Deathmatch",
                description: "Score for your team by defeating enemies. Reach the score limit to win.",
                values: &[],
            },
            Preset {
                name: "Free for all",
                description: "Everyone fights alone. The first player to reach the score limit wins.",
                values: &[("teams", Choice(1))],
            },
            Preset {
                name: "Blades only",
                description: "Everyone starts with a sword. Weapon pickups are disabled.",
                values: &[
                    ("base.weapon1", Category("sword")),
                    ("base.pickup", Choice(0)),
                ],
            },
            Preset {
                name: "Last life",
                description: "One life per round with extra bone health. Make it count.",
                values: &[
                    ("og-online-deathmatch.lives", Choice(1)),
                    ("og-online-deathmatch.rounds", Choice(1)),
                    ("base.bone", Choice(150)),
                ],
            },
            Preset {
                name: "Shadow deathmatch",
                description: "Move under light camouflage. Recognition takes two seconds and assassinations earn a three-point bonus.",
                values: &[
                    ("base.camo", Choice(1)),
                    ("assassination_kill", Choice(3)),
                    ("base.recognition", Choice(2000)),
                ],
            },
        ],
        "team_deathmatch" => &[Preset {
            name: "Team Deathmatch",
            description: "Work together to reach the team kill limit.",
            values: &[],
        }],
        "ctf" => &[
            Preset {
                name: "Multi-flag",
                description: "Defend your flag and bring enemy flags back to your base. Your flag can be away when you score.",
                values: &[],
            },
            Preset {
                name: "One flag",
                description: "Take turns attacking and defending a single flag.",
                values: &[
                    ("og-online-ctf.asymmetric", Choice(1)),
                    ("og-online-ctf.rounds", Choice(1)),
                ],
            },
            Preset {
                name: "Tank",
                description: "Flag carriers have triple health and move at 70% speed. Give them an escort.",
                values: &[
                    ("carrier.bone", Choice(300)),
                    ("carrier.bleed", Choice(300)),
                    ("carrier.speed", Choice(70)),
                ],
            },
            Preset {
                name: "Attrition",
                description: "Respawns take 30 seconds. Capture a flag to bring your teammates back early.",
                values: &[("respawn", Choice(30)), ("respawn_cap", Choice(1))],
            },
            Preset {
                name: "Hardcore",
                description: "Your flag must be home to score. Enemy flag carriers have no automatic marker.",
                values: &[
                    ("home_to_score", Choice(1)),
                    ("og-online-ctf.enemy_marker", Choice(0)),
                ],
            },
        ],
        "blade" => &[
            Preset {
                name: "Heavenly Blade",
                description: "Pick up the Heavenly Blade and keep it in your hands to earn points over time.",
                values: &[],
            },
            Preset {
                name: "Lone swordsman",
                description: "Fight alone for possession of the blade. Every second in your hands counts.",
                values: &[("teams", Choice(1))],
            },
            Preset {
                name: "Weakest link",
                description: "Your lowest-scoring teammate sets your team score. Pass the blade around.",
                values: &[("scoring", Choice(1))],
            },
            Preset {
                name: "Fleet of foot",
                description: "The blade gives its bearer 50% more speed and a stronger jump.",
                values: &[
                    ("carrier.speed", Choice(150)),
                    ("carrier.jump", Choice(125)),
                ],
            },
        ],
        "hill" => &[
            Preset {
                name: "King of the Hill",
                description: "Hold the hill without enemies inside to score. Follow the hill as it moves.",
                values: &[],
            },
            Preset {
                name: "Open hill",
                description: "Every player in the hill earns points, even when the hill is contested. No teams.",
                values: &[
                    ("teams", Choice(1)),
                    ("hill_points", Choice(1)),
                    ("uncontested", Choice(0)),
                    ("scoring", Choice(0)),
                ],
            },
            Preset {
                name: "Fortress",
                description: "The hill stays put. Occupants have twice their normal health.",
                values: &[
                    ("move_time", Choice(0)),
                    ("hill.bone", Choice(200)),
                    ("hill.bleed", Choice(200)),
                ],
            },
            Preset {
                name: "Roaming hill",
                description: "The hill moves to a random location every 30 seconds.",
                values: &[("move_time", Choice(30)), ("random_order", Choice(1))],
            },
        ],
        "juggernaut" => &[
            Preset {
                name: "Big Bad Wolf",
                description: "Defeat the Big Bad Wolf to become the next one. Score by hunting the other players.",
                values: &[],
            },
            Preset {
                name: "Mad Dash",
                description: "As the Big Bad Wolf, race to goal zones for three points each.",
                values: &[
                    ("goals", Choice(1)),
                    ("arrival", Choice(3)),
                    ("carrier_kill", Choice(0)),
                    ("juggernaut.speed", Choice(125)),
                ],
            },
            Preset {
                name: "Night Wolf",
                description: "The Big Bad Wolf trades durability for speed, camouflage and a hidden location.",
                values: &[
                    ("juggernaut.speed", Choice(175)),
                    ("juggernaut.bone", Choice(100)),
                    ("juggernaut.camo", Choice(2)),
                    ("juggernaut.waypoint", Choice(0)),
                    ("markers_enemy_role", Choice(0)),
                ],
            },
        ],
        "infection" => &[
            Preset {
                name: "Infection",
                description: "Survive the outbreak or join the infected. Each human the infected kill changes sides.",
                values: &[],
            },
            Preset {
                name: "Defection",
                description: "All teams convert defeated enemies. The last member of each team cannot be converted.",
                values: &[
                    ("symmetric", Choice(1)),
                    ("base.convert", Choice(1)),
                    ("last.convertible", Choice(0)),
                ],
            },
            Preset {
                name: "Flu d'etat",
                description: "Convert every opposing player to win. Even the last member can switch sides. No kill score or time limit.",
                values: &[
                    ("symmetric", Choice(1)),
                    ("base.convert", Choice(1)),
                    ("last.convertible", Choice(1)),
                    ("conversion_win", Choice(1)),
                    ("human_kill", Choice(0)),
                    ("zombie_kill", Choice(0)),
                    ("last_bonus", Choice(0)),
                    ("suicide", Choice(0)),
                    ("betrayal", Choice(0)),
                    ("time", Choice(0)),
                ],
            },
            Preset {
                name: "Tug of Gore",
                description: "Two teams fight to convert each other. Kills bring allies back and the last member holds the line.",
                values: &[
                    ("symmetric", Choice(1)),
                    ("base.convert", Choice(1)),
                    ("last.convertible", Choice(0)),
                    ("teams", Choice(2)),
                    ("assist", Choice(1)),
                    ("respawn_kill", Choice(1)),
                ],
            },
            Preset {
                name: "Alpha zombie",
                description: "The original infected are faster, hit harder and have extra bone health.",
                values: &[
                    ("alpha.bone", Choice(250)),
                    ("alpha.damage", Choice(150)),
                    ("alpha.speed", Choice(140)),
                ],
            },
            Preset {
                name: "Hide and seek",
                description: "Camouflaged humans are harder to spot. Infected players remain visible.",
                values: &[
                    ("base.camo", Choice(2)),
                    ("zombie.camo", Choice(0)),
                    ("base.recognition_mult", Choice(175)),
                ],
            },
            Preset {
                name: "Last knife",
                description: "Humans start with a throwing knife. Nobody can pick up replacements.",
                values: &[
                    ("base.weapon0", Category("throwing_knife")),
                    ("base.pickup", Choice(0)),
                    ("zombie.weapon0", Choice(0)),
                ],
            },
        ],
        "vip" => &[
            Preset {
                name: "VIP",
                description: "Protect your team's VIP while hunting the enemy VIP.",
                values: &[],
            },
            Preset {
                name: "One VIP",
                description: "One team escorts a VIP while the other hunts them. Switch sides next round.",
                values: &[("asymmetric", Choice(1)), ("rounds", Choice(2))],
            },
            Preset {
                name: "Escort",
                description: "Guide your VIP to each destination for two points. The goal moves on arrival.",
                values: &[
                    ("goals", Choice(1)),
                    ("arrival", Choice(2)),
                    ("move_time", Choice(-1)),
                ],
            },
            Preset {
                name: "Honor guard",
                description: "Stay within eight metres of your VIP for extra speed and damage.",
                values: &[
                    ("influence", Choice(8)),
                    ("proximity.damage", Choice(150)),
                    ("proximity.speed", Choice(125)),
                ],
            },
        ],
        "territories" => &[
            Preset {
                name: "Territories",
                description: "Stand in a zone to claim it. Keep enemy teams out and hold territories to earn points.",
                values: &[],
            },
            Preset {
                name: "Siege",
                description: "Attackers have five minutes to take the defended territories. Captures lock for the round.",
                values: &[
                    ("asymmetric", Choice(1)),
                    ("rounds", Choice(2)),
                    ("time", Choice(300)),
                    ("hold_points", Choice(0)),
                    ("lock", Choice(1)),
                    ("limit", Choice(3)),
                ],
            },
            Preset {
                name: "Land grab",
                description: "Race to claim three territories. Each capture locks the zone for the rest of the round.",
                values: &[
                    ("lock", Choice(1)),
                    ("hold_points", Choice(0)),
                    ("limit", Choice(3)),
                ],
            },
            Preset {
                name: "Domination",
                description: "Earn two points per tick for each territory you control. Reach 250 to win.",
                values: &[("hold_points", Choice(2)), ("limit", Choice(250))],
            },
        ],
        "assault" => &[
            Preset {
                name: "Assault",
                description: "Carry your team's blade to an enemy pedestal, plant it and defend it until it detonates.",
                values: &[],
            },
            Preset {
                name: "Neutral blade",
                description: "All teams compete for one blade. Plant it at an enemy base and protect it.",
                values: &[("bomb_mode", Choice(2))],
            },
            Preset {
                name: "One-sided assault",
                description: "One team defends while attackers carry their blades to its base. Swap roles next round.",
                values: &[
                    ("bomb_mode", Choice(1)),
                    ("rounds", Choice(2)),
                    ("time", Choice(300)),
                ],
            },
            Preset {
                name: "Flash point",
                description: "Plant in one second. Defenders have a five-second fuse and need two seconds to disarm.",
                values: &[
                    ("arm_time", Choice(1)),
                    ("fuse", Choice(5)),
                    ("disarm_time", Choice(2)),
                ],
            },
        ],
        "survival" => &[
            Preset {
                name: "Standard",
                description: "Fight off waves of enemies with a break between batteries.",
                values: &[],
            },
            Preset {
                name: "Wolfire Survivors",
                description: "Level up on your first kill. Fight a steady stream of enemies, choose upgrades on the move and face a boss every five minutes.",
                values: &[
                    ("og-online-survival.continuous", Choice(1)),
                    ("progression", Choice(1)),
                    ("progression_shop", Choice(0)),
                    ("progression_levels", Choice(1)),
                    ("progression_shared_xp", Choice(1)),
                ],
            },
        ],
        "build" => &[Preset {
            name: "Standard",
            description: "Edit the chosen map and save a new build under its original map.",
            values: &[],
        }],
        "freeplay" => &[Preset {
            name: "Standard",
            description: "Explore the level together without a competitive objective.",
            values: &[],
        }],
        "sandbox" => &[Preset {
            name: "Standard",
            description: "Play the selected sandbox level with its usual rules.",
            values: &[],
        }],
        "com-wolfire-arena" => &[Preset {
            name: "Standard",
            description: "Fight through arena matches using the standard arena rules.",
            values: &[],
        }],
        _ => &[Preset {
            name: "Standard",
            description: "Play this campaign with its standard rules.",
            values: &[],
        }],
    }
}
