# Player traits

> This page covers the experimental simulation. See [the game client](../README.md) to play the Overgrowth port.

Set `rules.traits` in a JSON rules file. The example below gives the leading
player in Deathmatch a drawback and puts a temporary mobility boost at the
origin of the training map. One second is 120 simulation ticks.

```json
{
  "rules": {
    "traits": {
      "base": {"team_sight": true, "chokeable": 1},
      "teams": {"1": {"hearing": 110}},
      "players": {"3": {"race": "Cat"}},
      "respawn_ticks": 240,
      "respawn": {"bone": 160, "bleed": 160},
      "roles": {
        "leader": {"speed": 90, "bone": 90},
        "carrier": {"speed": 85},
        "vip": {"bone": 160},
        "vip_proximity": {"bleed_regen": 2}
      },
      "vip_radius": 6,
      "powerups": [
        {
          "pos": {"x": 0, "y": 0, "z": 0},
          "radius": 2,
          "duration": 600,
          "cooldown": 1800,
          "layer": {"speed": 150, "jump": 125}
        }
      ]
    }
  }
}
```

Use `--rules path/to/rules.json` on a new match. A replay includes both
configuration and temporary effects, including the outcome of contested
pickups. It can be verified without the original rules file.

## Inheritance

Each field starts with the engine default. The resolver reads the following
layers from top to bottom and retains the last explicit value in each field.
Omitting a field inherits it. Both `false` and `0` override earlier values.

1. `base`, then `teams` by team number, then `players` by actor ID.
2. `respawn` while the actor is inside the initial or post-respawn protection
   window. Set its duration with `respawn_ticks`, which defaults to zero.
3. Active mode roles, including the built-in carrier, zombie and wolf modifiers.
4. A collected powerup. Collecting another replaces the active one.

| Mode | Role keys in application order |
| --- | --- |
| Deathmatch | `leader` for every player tied with the highest positive kill count |
| CTF, Heavenly Blade, Assault | `carrier` |
| King of the Hill | `hill` inside the active zone |
| Big Bad Wolf | `juggernaut` |
| Infection | `zombie`, then `alpha` for the initial infected player. `last` applies to the final human or the final member of a symmetric team. |
| VIP | `vip_team`, then `vip` or `vip_proximity` for allies inside `vip_radius` metres of the living VIP |
| Territories | `attacker` or `defender` in the closest occupied zone, according to ownership |

In Infection, explicit team policies for `convert` and `convertible` override
the faction defaults before the last survivor and powerup layers. The
`protect_last` match option also protects one team member against a simultaneous
wipe. Rounds and campaign area changes clear temporary effects and refresh pads.

## Values

| Field | Values |
| --- | --- |
| `speed`, `jump`, `carry_speed`, `damage`, `choke_damage`, `throw_speed`, `throw_distance`, `sight`, `hearing` | Percent from 0 to 400, default 100 |
| `gravity`, `bone`, `bleed` | Percent from 10 to 400, default 100. Health traits adjust incoming damage to preserve existing wounds. |
| `bone_regen`, `bleed_regen` | Percent of capacity restored per second, 0 to 100 |
| `vampirism` | Percent of damage restored, 0 to 100 |
| `recognition`, `forget` | Tick counts, 0 to 65535. Defaults come from the match rules. |
| `chokeable` | 0 disables holds, 1 permits unseen attackers, 2 permits all |
| `see_all`, `team_sight`, `can_choke`, `assassinate`, `pickup`, `convert`, `convertible`, `regenerate` | Booleans |
| `race` | `Mouse`, `Rabbit`, `Cat`, `Dog`, `Wolf`. Changes restore the prior race on expiry without replenishing health. |
| `gear` | `Empty`, `Dagger`, `Staff`, `Sword`, `Spear`. Grants one held item on entry. Ordinary inventory remains after expiry. `regenerate` replaces an empty slot after 180 ticks while the layer is active. |
| `reserve` | Three entries in off-hand, first belt, second belt order. Each entry may be `"Dagger"`, `"Empty"` or `null` to inherit. |

For example, `{"gear":"Staff","reserve":["Empty","Dagger",null]}` gives a
two-handed staff and one belt dagger while inheriting the second belt. A
staff, spear or sword occupies both hands. Each eligible slot has its own
regeneration timer. Wolves drop their gear. The objective blade suspends
trait loadouts while carried.

Up to 64 pickup pads may be supplied. Positions use world coordinates in
1/4096 metres. Radii use whole metres, from 1 to 100. An optional `team`
limits eligibility. Duration and cooldown must be positive tick counts.
Both start at collection. The closest eligible player wins a contested pad,
with seeded ties and at most one pickup per actor per tick. Death removes
the active power without resetting the pad. Legacy visual traits and the
original game's settings menus are outside this API. See [Movement](movement.md)
for the effect of movement modifiers.

## Appearance and perception

Each layer accepts a nested `appearance` object. Missing fields inherit individually, including across a power-up or role change.

| Field | Effect |
| --- | --- |
| `camo` | 0 for normal appearance, 1 for 64% opacity, 2 for 18% opacity. Equipment and fur follow the wearer. Loose items and objectives stay visible. |
| `recognition_mult` | Target’s percentage multiplier on time to be recognized. Defaults to 100. |
| `forget_mult` | Target’s percentage multiplier on how long the observer remembers them after losing sight. Defaults to 100. |
| `waypoint` | 0 disables the personal marker, 1 shows the marker to enemies who have seen the fighter, 2 always shows it to opponents. |
| `seen_markers` | As an observer, mark enemies registered as seen. Defaults to false. Objective markers have separate settings. |

For either delay multiplier use 0 for instant, a value from 1 through 400 for a percentage, or 65535 for never. A three-tick recognition time at 175% takes six ticks. A teammate learns of the sighting when recognition completes. Team vision and the observer’s personal memory are independent of material opacity. For example, the Hide and seek preset combines heavy camouflage with slower recognition of humans.
