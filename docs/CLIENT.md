# Playing Lichenthrope

> This page covers the experimental simulation. See [the game client](../README.md) to play the Overgrowth port.

The graphical client reads assets from an installed copy of Overgrowth. On a standard Steam installation it discovers the game automatically. For a custom Steam library, set `OVERGROWTH_DATA` to its **Data** directory before launching.

```sh
cargo run -p lichenthrope --locked --features client --bin lichenthrope-prototype
```

The examples below use the executable built by that command. Starting from the project root, try a Survival game with the example rules and a named save.

```sh
target/debug/lichenthrope-prototype --mode Survival --rules examples/tide.json --save expedition.ltln
```

## Set up a game

Select a mode on the left with the mouse, arrow keys, WASD or a controller. The map and seed appear above the mode list. Open **Tab → Setup** to change the match on the right. Start a local game with Enter, Space or **Start game**. **F3** opens network play. **F2** opens saves and replays. Escape closes the active menu or quits from the main screen.

* **Maps** lists map variants in `variants/*.variant.json` above the XML levels in the installation and levels discovered in mod manifests. Press Ctrl+F, /, or click the right stick to filter by filename, folder, or package. Words can appear in any order. Enter keeps the results and Escape restores your previous filter and page. Use the wheel or page controls. Stucco Courtyard is the default for standalone play.
* **Players** lets you edit names, teams, species and bots for up to 32 seats. Use the wheel or page buttons to reach larger rosters. Click a name, type, then press Enter to keep it or Escape to cancel. P or the **Split screen** button toggles a second local player. Selecting Survival keeps a separate roster. Sandbox is solo.
* **Options** sets the seed, rounds, point limit, friendly fire, progression, scaling, gravity, movement, damage and jump strength. Left and right clicks cycle forward and backward. Default inherits the mode and rules file. Progression and scaling apply in Campaign, Arena and Survival. See [Match rules](#match-rules-traits-and-variants) below.
* **Profiles** stores local names and preferred races. New profile begins editing. Press Enter to save or Escape to cancel. The first profile becomes primary. Selecting **Primary** assigns that profile to P1 by default. Click a name to edit it, click the race to cycle, or assign P1 or P2. Select **Style** for portrait cards, dyes and item finishes. Select the same player button twice to return to Guest. Removing a profile requires confirmation. The recording keeps display names so switching profiles later leaves the replay roster intact. These preferences live under `lichenthrope/profiles.json` in the local config folder, normally `~/.config` on Linux. Network games and explicit presets use their configured seats.
* **Progression** configures XP and the shop for the current setup. **Unlocks** controls persistent profile rewards. See [Progression and local profiles](#progression-and-local-profiles).
* **Mods** checks local packages and rule scripts before adding them to the next match. The same browser opens from **Options → Mods**. See [Choosing mods](#choosing-mods).
* With setup open, **F6** writes the preset to the save name plus `.setup.json`. **F8** reads it back. A preset can refer to files on this machine. Adjust those paths when moving it.

```sh
target/debug/lichenthrope-prototype --setup --mode Ctf --seed 11
target/debug/lichenthrope-prototype --preset expedition.ltln.setup.json
target/debug/lichenthrope-prototype --mode Sandbox --map "$OVERGROWTH_DATA/Levels/arenas/stucco_courtyard_arena.xml"
```

A mode or preset starts immediately unless you use `--setup`. Mode names are `Campaign`, `Arena`, `Survival`, `Sandbox`, `Deathmatch`, `Ctf`, `Blade`, `Hill`, `Juggernaut`, `Infection`, `Vip`, `Territories` and `Assault`. Campaign automatically uses Overgrowth Story when installed. Use **Setup → Maps → Next story** to choose Lugaru, Drika or Therium-2. Choose a map explicitly for a single encounter. To specify a manifest or a range of chapters, see [Campaign encounters](campaign.md).

During a local game press **P** to hand a bot to a second player, then press a gamepad button to bind their controller. The game prefers a teammate, then a rival. If a solo story has no bot, the newcomer starts near the living leader. Press **P** again to hand the character back to the AI. Network matches use the lobby to change ownership.

## Host or join a game

Choose your mode, map, rules and player count before opening **F3 → Host new**. Select **Host save** to browse existing multiplayer games. The host manages the roster, changes teams, assigns bots and swaps players between units. **Auto slots** creates seats for newcomers. **Open slots only** admits guests when enough vacant human seats exist.

On another machine, press **F3**, enter the host’s name or IP address and choose **Connect**. Use **Save host** for one-click reconnection later. Guest machines select **Ready** after any roster changes. The host starts the game once all human seats are filled and ready. The lobby distributes the starting timeline automatically.

**F10** lets the host reopen the lobby at the last confirmed tick. Guests can then press **F10** to reconnect. Use a trusted LAN or private network. Read [Network play](network.md) for ports, direct command-line connections, split screen, resuming with a different group and network limitations.

## Progression and local profiles

**Setup → Progression** controls shared upgrades, shop availability, free rewards, paid healing, XP gains and penalties, and the shop timer. A zero-second timer adds no extra time to Survival’s break. Unlimited waits for readiness. **Players → Handicap** awards XP for dying. Unedited settings inherit from the selected rules bundle.

**Stats HUD** and **Scaling HUD** sit together on the Progression page. Both start off and save on your machine. The first reports health, movement, attack and armor effects. The second shows the current difficulty budget and settings. These switches change the display only.

**Setup → Unlocks** independently enables cosmetic and upgrade progression. Enable PvE progression for the match and assign a profile to each local human. With either unlock option active, every ten completed batteries, levels or matches earn that profile one token. Only confirmed live completions count. The local ledger excludes the already played prefix of a load and tracks the furthest rewarded stage per recording, including branches. Replays do not pay rewards.

### Outfits and finishes

Open **Setup → Profiles → Style** on a local profile. Choose a race in the left column, then select a portrait. The wheel cycles categories. Click the profile name above the cards to switch profiles or **Dye** to cycle colors. Close Setup to see P1’s current outfit on the main menu. Escape returns from the wardrobe to the profiles list.

The wardrobe remembers one selection for each race. It offers 19 looks from the installed game, including Turner, the veteran guard, the hooded scout and the Ouranian Hand. Race changes during play select the corresponding outfit automatically.

The remaining four categories control the appearance of gear purchased in the shop. Painted flint, Handprint and Cinderbreathe use alternate installed materials. Redwood, ebony, blued steel and bronze are finishes on stock materials. A purchase keeps the buyer’s finish when another player equips it, drops it or throws it. Map pickups and the Heavenly Blade retain their original appearance. Cosmetic choices leave damage, movement and collision unchanged.

With cosmetic progression enabled, each race and gear category starts with its first card. **Roll cosmetic** spends one token on an unowned outfit, finish or dye and equips it. Rarity affects the odds. The wardrobe keeps unrestricted choices separate, so toggling cosmetic progression restores the corresponding selection.

**Roll upgrade** spends a token on an unowned upgrade. If the host enables upgrade progression, the new match starts with the union of participants’ unlocked upgrades. New profiles contribute none. A guest shares selected looks, tint and unlocked upgrade names at join time. Currency and reward history stay local. Turning off both options restores the original profile’s preferred race. See [Progression](progression.md) for shop controls, healing and rewards.

## Match rules, traits and variants

Open **Setup → Options** and choose a page. Left click to step forward or right click to go back.

- **General** selects the seed, friendly fire, movement and damage modifiers. The pickup selector keeps authored items, removes all items or generates up to five placements with a preference for elevated premium pickups.
- **Match** changes the score, round and life limits, respawn delays and mode-specific controls such as flag returns or territory capture. A zero time or score limit disables that limit. See [PvP rules](versus.md) for team scoring, overtime and role succession.
- **Traits** edits the base, team, player, respawn, role and power-up layers. The layer selector and numbered target choose who receives the changes. Inherit retains the value set lower in the stack. The page selector cycles through health, combat, movement, detection and equipment. See [Player traits](traits.md) for the resolution order. Set the respawn trait duration on Match. Adding a power-up places it at the next objective on the selected map. Power-up coordinates are stored in the variant, so check placement when reusing a variant on another map.
- **Variants** lists built-ins first, followed by saved rules for that mode. Hover over a row for its description. **Save current rules as…** accepts a name and description. Existing names are protected. Variants live in the local profile folder under `rulesets`. Applying one keeps the current map, seed and player list. F6 and F8 still save and restore the whole setup.
- **Mods** opens the [package browser](#choosing-mods).
- **Scaling** lets the host adjust elapsed time, completed stages, performance response and the director’s relative preference for stats, AI or equipment. Performance can respond to wins, losses or both. These settings apply to Campaign, Arena and Survival.

## Choosing mods

Open **Setup → Mods** before starting a game or hosting a new lobby. The browser reads the Overdone mod directory, your Steam Overgrowth installation and its Workshop folder. Add folders containing a `mod.xml` or a collection of mods to `LICHENTHROPE_MODS`. Separate paths with `:` on Linux and `;` on Windows. Use **Rescan** after adding or changing files.

* **Gameplay** shows validated choices. **Adapter** means Lichenthrope implements specific behavior for that mod version. **Script** means the declared gameplay hooks compiled for the deterministic runtime. **Bundle** is a JSON rules file from `rules/`, the installed project examples, or the file supplied with `--rules`. A bundle can refer to scripts and packages.
* **Selected** shows what the current setup requests. Select a row again to disable it. You can combine individual packages with one bundle. To remove a package marked **In bundle**, deselect the bundle. Explicit match settings and trait overrides take precedence. Check the bottom panel for mode restrictions and disabled options.
* **Content** lists packages with no portable gameplay hooks. Look for compatible levels in Maps. This browser cannot run arbitrary original engine scripts or add translation packs.
* **Issues** reports invalid manifests, incompatible scripts, duplicate package IDs and missing selections. Focusing a row shows the reason below the list. If adding a package would invalidate the combination, the existing selection stays in place. Select a missing or broken entry marked **Remove** to drop it from your setup.
* **All** lists every discovered entry. Page through any view with the wheel, Page Up and Page Down, or LB and RB.

To try a portable script, choose Survival and enable **boosts.json**. Start the game, or press F6 to save this setup for another launch. The setup file remembers package IDs and the rules path, so it still needs those files for a new game. The host resolves the actual rules and scripts at match start. Joining players receive that simulation state. Loading a game or watching its replay uses the recorded rules and bytecode, even if you changed your selections afterward. The client still needs the art assets. See [Rule scripts](scripts.md) for supported hooks.

## Controller navigation

A connected controller stays idle until it sends input. Use the D-pad or left stick to move between visible buttons. A selects, X steps a choice backwards, B returns, Y opens Setup and View opens saves. LB and RB change pages in lists. Use Start to launch or ready up. The text keyboard uses A to enter a character, X to erase, Y for uppercase, Start to confirm and B to cancel. A mouse click takes immediate priority.

The controller used to start or connect can play as P1. Enable split screen explicitly first and use another gamepad for P2. In a shop, the D-pad moves or pages, A selects, RT readies, LT heals, X sells floor items and Y switches individual upgrade recipients. During play hold View for scores. Start pauses local play. To leave an online match, hold View and press Start. Replay controls appear in the footer.

## Editing a map

Start Sandbox and press **F4** to draft a variant. Use Q and E to choose an object, spawn, objective or pickup. The mouse turns your view. The wheel moves the preview nearer or farther. Use W and S to adjust height, A and D for scale and R to rotate. T cycles the pickup preset. Left click places the selection and Z or right click undoes the last placement. Escape cancels. Enter saves a copy in `variants/` and starts a new timeline on that variant.

## Controls

Use `--split` for two local players at startup. P1 plays in the top viewport with mouse and keyboard or a gamepad. P2 uses a separate gamepad in the lower viewport. Press a button or move the stick to claim the second seat. Connecting a controller alone does not create a player.

| Action | Keyboard and mouse | Gamepad |
| --- | --- | --- |
| Move | WASD | Left stick |
| Look | Mouse | Right stick |
| Camera distance | Wheel | Shared |
| Jump higher | Hold Space | Hold A / south |
| Dodge | Left Shift | B / east |
| Crouch | Left Ctrl | LB |
| Strike | Left mouse | RT |
| Guard | Right mouse | LT |
| Grab | Q | Y / north |
| Interact | E | X / west |
| Throw | F | RB |
| Cycle carried equipment | X | D-pad right |
| Drop active equipment | G | D-pad down |
| Scoreboard | Hold Tab | Hold View on P1 |
| Local pause or resume | Esc | Start on P1 |

With progression enabled, hold B or click and hold the left stick to open the live shop. Combat continues outside scheduled breaks. See [Progression](progression.md) for shop input and team controls.

## Save and replay

**F2** opens Saves & replays from the menu, pause screen, results or playback. Select a recording to see the map, mode, progress, time, checkpoint count and seed. Use the wheel or page buttons for longer lists. Press Enter to load or R to replay. From the main menu select **Host saved game** on an unfinished recording to reassign its player and bot seats. Pause a game and choose **New save** or press N to create a named slot. Replacing or deleting a slot requires a second confirmation. The browser lists `.ltln` files in the directory of the current save. Use `--saves --save path/to/game.ltln` to browse a different folder.

Local quick saves and named saves include a 320 × 180 preview from the first player's camera, without menus or HUD. The image lives beside the recording as `game.ltln.preview.png`. You can copy just the `.ltln` file and still load or replay it. The browser hides missing, unreadable or mismatched images and deletes a matching preview with the recording. Network saves omit previews.

**F5** writes a checkpointed timeline to `lichenthrope.ltln` or the file chosen with `--save`. **F9** loads the save for local play. **R** watches the current session, or the save when pressed from the main menu. When paused, Enter resumes and M returns to the menu. In a live network game F5 saves only confirmed ticks. Escape leaves the match. Pausing, rewinding and loading are unavailable during network play.

```sh
target/debug/lichenthrope-prototype --saves
target/debug/lichenthrope-prototype --resume expedition.ltln
target/debug/lichenthrope-prototype --replay expedition.ltln
# Start paused exactly two seconds in
target/debug/lichenthrope-prototype --replay expedition.ltln --at 240
```

* Space pauses playback. Left and right seek five seconds. Hold left Shift to seek a single simulation tick. Home and End jump to the beginning and end. Drag the progress bar to scrub.
* Up and down change playback speed from a quarter of normal to four times normal. The bracket keys **[** and **]** jump to the previous or next event. Red ticks mark eliminations. Gold ticks mark captures, wave and round changes, encounters and match results.
* Tab changes the followed actor. Hold the right mouse button to orbit. Escape returns to the menu.
* Enter resumes live play as player one at the current tick. This requires a human first seat and at most two human seats. F5 saves the new branch to a separate file such as `expedition.branch-120.ltln`. In replay, F5 also saves the prefix to a branch file.

## Rendering

The client loads stock models, textures, animation clips, sounds and interface assets at runtime. [Map import](IMPORT.md) and [rendering](RENDERING.md) describe collision approximations, animation limitations and optional GPU features. Art and camera transforms use floating point on the presentation side. The simulation receives only quantized input. A headless test fixture without a corresponding installed level has no visual scenery.

Append `--screenshot /tmp/lichenthrope.png` to capture the view after startup and exit. This opens a hidden window and still requires a display and a graphics adapter.
