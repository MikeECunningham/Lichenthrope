# PvP rules

> This page covers the experimental simulation. See [the game client](../README.md) to play the Overgrowth port.

Choose the game on the left, then open **Setup → Options → Variants**. The 40 choices below adapt the presets in Overdone’s `Source/Online/lobby_variants.cpp`. Rules are independent of map saves. Selecting a preset keeps your roster, map and seed. Use **Match** or **Traits** to adjust it, then **Save current rules as…** to make a named copy. Each client receives the same resolved rules when the game starts.

| Game | Built-in choices |
| --- | --- |
| Deathmatch | Deathmatch, Free for all, Blades only, Last life, Shadow deathmatch |
| Capture the Flag | Multi-flag, One flag, Tank, Attrition, Hardcore |
| Heavenly Blade | Heavenly Blade, Lone swordsman, Weakest link, Fleet of foot |
| King of the Hill | King of the Hill, Open hill, Fortress, Roaming hill |
| Big Bad Wolf | Big Bad Wolf, Mad Dash, Night Wolf |
| Infection | Infection, Defection, Flu d'etat, Tug of Gore, Alpha zombie, Hide and seek, Last knife |
| VIP | VIP, One VIP, Escort, Honor guard |
| Territories | Territories, Siege, Land grab, Domination |
| Assault | Assault, Neutral blade, One-sided assault, Flash point |

## Configure a match

- **Teams** defaults to the roster from Players. Free for all assigns a side to each fighter. An explicit team count distributes seats in order, round robin. Returning to the lobby leaves the roster intact.
- **Team scoring** normally adds the team’s points. In King of the Hill, Team control awards one tick to a side, rotating credit among occupants. Sum gives every eligible fighter the full value. Lowest and Highest include teammates with zero personal points. Weakest link rewards passing the blade to teammates who haven’t carried it.
- **Scoring** lets kills, assists and specific roles earn or lose points. Kill bonuses add to the base value. Every fifth kill without a death qualifies for a spree bonus. A simultaneous team wipe earns one elimination bonus with a seeded tie break. A fall can earn a special bonus if a recent attacker still has damage credit. A death without such credit uses the suicide value unless a teammate is responsible.
- **Respawns** can take longer after each death or after a suicide or betrayal. The betrayal adds time to the offender’s next respawn. A capture or a kill can bring allies back early. Players out of lives still sit out unless the wolf rule restores lives.
- **Sudden death** extends a timed game during a contested capture, dropped objective or active delivery. The clock stops allowing extensions once the configured extra time runs out. A one-sided Assault plant can finish its countdown after time expires.

## Roles and objectives

In **VIP** and **Big Bad Wolf**, enable goal zones for escort or racing rules. A player scores once on entering a zone. Staying inside a stationary zone does not trigger another arrival. A goal can move on arrival, on a timer or when the role changes. Its order can be random or sequential. A VIP can keep the role, pass it to a random living teammate, or leave it open until a later teammate death. The first wolf can be random, the first killer or the first victim. The next can be its killer, its victim, the same fighter or a random selection.

In **Infection**, set the initial infected by count or percentage. The percentage rounds up and reserves one survivor when possible. Alpha traits apply to all initial infected. Symmetrical games let teams exchange members. Defection and Tug of Gore protect each side from a simultaneous wipe. Flu d'etat permits the last player to convert and has no kill score.

In **Territories**, locked zones score on capture. Other zones score every second they stay held. In Siege, attackers can claim the initial defender’s zones. The side on defense rotates each round. In **Assault**, choose a blade per side, one neutral blade or one defending team. A neutral blade keeps the planter’s team through the fuse and any intervening save or rollback. An uncontested disarm completed on the last tick beats the fuse.

## Rule files and checks

The [example hill rules](../examples/roaming-hill.json) combine moving objectives, signed points, inherited camouflage, respawn growth and explicit teams. Option durations in files are 120 Hz tick counts. The menu uses seconds. `options.versus.scoring` overrides individual point values. Unspecified values use that mode’s defaults. See [player traits](traits.md) for more on layers and [the rules module](../src/modes/versus.rs) for the field names.

```sh
target/release/lichenthrope-prototype --mode Hill --rules examples/roaming-hill.json
cargo test -p lichenthrope --locked --test versus --test modes --test traits
```

The automated suite constructs each preset and checks specific interactions. The port uses its own fixed-point movement, four equipment classes and bot decision logic. The exact encounter balance can differ from Overdone.
