# Lichenthrope

Install Overgrowth through Steam and extract the complete archive into its own folder. The game reads the original art, music and levels from your Steam installation. Keep the executable, libraries and Data folder together.

| Platform | Launch | Settings, saves and recordings |
| --- | --- | --- |
| Windows 10 or 11 x64 | **lichenthrope-client.exe** | %LOCALAPPDATA%\Lichenthrope |
| Linux x86-64 | ./lichenthrope-client | $XDG_DATA_HOME/Lichenthrope, usually ~/.local/share/Lichenthrope |

To change renderers, go to **Settings → Screen → Renderer** and restart.
Choose **Vulkan** for ray tracing or FSR.

On Windows, Vulkan is the default. Older DirectX preferences switch to Vulkan
automatically. If Vulkan fails to start, the game tries OpenGL 4.6. To select
OpenGL manually, set `renderer: gl` in
`%LOCALAPPDATA%\Lichenthrope\Data\config.txt`.

For a rendering error, copy **logfile.txt** from this folder before launching again. On Windows, paste `%LOCALAPPDATA%\Lichenthrope` into File Explorer. Include the map and your Steam branch. For an OpenGL buffer error, keep the nearby lines with the buffer number and the operation that used it.

To copy a save, open **Data/SessionSaves** under that folder. Take **slotN.json** and the matching **slotN-ID.lct** together. The ID is the **image_id** in the JSON. Slot 0 is the autosave. Full recordings are in **Replays**. If you launched with **--write-dir**, look under that directory instead.

If the game cannot find Overgrowth, open a terminal in the extracted folder and supply the directory containing Data. On Windows, use PowerShell.

~~~powershell
.\lichenthrope-client.exe --game-data "D:\SteamLibrary\steamapps\common\Overgrowth"
~~~

On Linux, use the same option with the path to your Steam library.

~~~sh
./lichenthrope-client --game-data "/path/to/steamapps/common/Overgrowth"
~~~

## Playing

- Hold **Grab** to catch a ledge. To grab automatically, turn on **Settings → Game → Automatic Ledge Grab**.
- **Profiles** on the main menu lets you create a profile and choose your default. In the lobby, use **…** beside a player to edit their seat.
- **Play** opens a local lobby. Pick a game and mode, set options and choose a map. Add controllers and bots as needed. Use **Load game** to reopen a save.
- For friends on other computers, choose **Play**, then **Open to online players** below the roster. Guests choose **Join**, enter your address or select a saved host, and set the number of local players beside the address before connecting. Use matching game builds, data and gameplay mods. Enable **Allow latecomers** to keep an online lobby open when you start alone.
- For a direct invitation with a fixed roster, enable **Command Link** in Hosting options, then choose **Invite players**. Guests use **Join → Command Link**. Both ways of playing matches online use prediction and rollback.
- Turn on **Settings → Game → Performance HUD** for FPS, TPS, frame time and average network traffic. **TPS** counts simulation steps per real second. **Net avg** shows total traffic on this computer with incoming and outgoing rates in kbit/s.

### Playing with friends

**Ready check** in **Hosting options** gives each computer with active players one vote. The local leader readies the whole party. Anyone can withdraw their vote during the five-second countdown. One party can start right away.

If you started a local match, choose **Pause → Open to online players**. The host reloads the map at the current tick using the recorded inputs. This leaves your manual saves alone. Honour games and some campaigns or mods with private starting data cannot be opened this way.

The host can change **Allow latecomers** in **Pause → Players** during an online match. A joining computer fast-forwards the shared inputs before taking control. If it has watched or played an earlier part of the same game, it can reuse a local checkpoint. A first visit to a long match can take a while.

When **Allow latecomers** is on, set **Late arrivals** to join now, join next round or spectate. Spectators can switch between fighters with **Q / E** or **LB / RB**. The host can admit them from **Pause → Players**.

During a lull, co-op companions pick up spare weapons and look for upgrades. A bot with a knife can sheathe it to take a sword. With both hip slots free it can put away two one-handed weapons to take a spear. Companions keep what they carry if they have no room, and break off the search to fight.

For **Teammate revival**, choose the mode default, **Manual** (crouch and hold Grab to drag an ally for three seconds), **Auto after combat** (six seconds out of combat) or **Off**. Lives and round limits still apply.

After a match, open **Last match** to check scores. **Queue rematch** restores the map and rules for the current party. If you recorded the match, **Watch replay** selects that recording for playback.

### Generated maps

Under **Map**, choose **Generated arena** for a new field between matches. Rounds within a match keep the same field. In Survival, PvP and Freeplay, choose **Abandoned field** for a compact fight or **Generated landscape** for a larger map. The lower row lets you choose one of nine landforms or shuffle them with **Any landscape**.

The host selects a seed when the match starts. Each computer uses its own Overgrowth installation to build the same map. The level name in a save or replay identifies that exact layout. You can clear the generated cache between sessions without losing the map.

### PvP objectives

The PvP and PvP Weapons variants use the same base and zone locations on built-in maps. Saved builds inherit those placements and check them against the edited terrain and obstacles. On generated landscapes the game picks dry ground near the route. In Abandoned Field it stays inside the fence. Other maps use navigation and ground checks. Automatic placements avoid deep or lethal water, spikes and active death volumes. Use **Build** to place markers for a jump course, a custom water effect or a specific attack route. Your markers take priority.

### Wolfire Survivors

Under **Survival** choose the **Wolfire Survivors** mode for continuous arrivals. The **Survival** mode has its own wave rules and saved variants. The Director can spend on the next enemy or shorten the default 20-second interval to as little as ten seconds. Adjust the pace, bosses and weapon timers under **Spawns**. Every five minutes a boss arrives on its own schedule. The first team to reach each boss kill milestone triggers an autosave. In classic Survival a boss takes the final wave of every fifth battery.

In continuous play, enemy weapons sell for coins after 30 seconds out of enemy hands by default. Grabbing one gives you the rest of that time. Throwing or dropping it keeps the clock running. Your own weapons and those from the map do not expire.

In **Options → Progression** you can enable **Levels** in other modes, including PvP. Continuous Survival starts at 20 XP and adds 20 to each target. Your first credited kill covers the opening level with kill rewards enabled, including a full team target. Other modes start at 75 XP and add 25 to each target. Each level gives a small stat boost and an upgrade. Press **1–4** or the indicated D-pad direction to choose while fighting. Luck starts at 6 with two cards. You get three at 20 and four at 40. Only the current hand is rolled, so each pick can affect the next. Replaying or loading a save preserves this order.

With **Shared XP pool**, the target multiplies by the number of players and companion bots on your team. Each gets a pick. You also choose for your bots, one hand at a time. Spectators only count once they join the fight. Turn on **Shared level choices** and the target returns to the solo price. The host makes one pick per level for the next teammate in rotation.

With **Boss chests** enabled, a boss also awards one, three or five upgrades immediately. Luck improves chest size and the odds of valuable upgrades. Shared choices rotate the rewards around the team. Otherwise everyone gets a chest. A receipt appears at the side while you keep playing.

**Levels** and **Coin shop** are both on by default in cooperative play. Open **Options → Currency rewards** and scroll sideways. Each column lists the wallets paid by one event. Damage and kills give XP, weapon sales give coins, and completed checkpoints, waves, batteries, rounds and matches pay both by default. You can check either wallet, both or neither. Spending coins leaves your XP intact.

Choose **Shop access → Anytime** to toggle the shop with **G** or controller **Y**. Only the shopper gives up control of their character. Enemies and allies keep moving. With shared purchases the host shops for everyone. Wolfire Survivors always uses this access setting. **At breaks** opens the shop automatically between stages in other modes.

 Penalties can empty your progress toward the next level. Campaign retries return to the checkpoint. Arena keeps your levels between fights.

### Survival on high ground

Waves keep at least 10 metres clear of the defending team. Raiders can approach from another elevation, including the foot of a spire. If **Move to open ground** appears, the remaining enemies need room to arrive. Move toward a wider path or platform.

### Insane AI

Select **Insane** in the lobby to put Overhaul tactics on top of Expert rules. Tune skill variation, aerial combat, jump kicks, weapon throws and feints under **Insane AI**. A bot can inherit the room difficulty or have its own. Its last two training upgrades are **Insane** for tactics (10,000 coins) and **Scaling** for automatic stat training (15,000 coins).

Under **Difficulty → Scaling**, **Dynamic archetype** starts each enemy on Casual with 80% movement and attack speed. Players and the world stay at full speed. The selected difficulty sets the ceiling. At Standard, the Director needs a budget of 4 credits for Hardcore, 13 for Expert or 36 for Insane. Adjust **Archetype promotions** separately from AI training.

Only Insane enemies can learn tactical drills in judgment, feints, jump kicks, aerial combat and throws. Each skill has five ranks. The command host supplies the AI settings. Recordings retain those choices and the seed used for fighter styles.

## Mods

**Mods** groups your local mods, installed Steam Workshop items and any extra folders. Subscribe through Overgrowth's Workshop in Steam. Once Steam finishes downloading, choose **Mods → Sources → Rescan** and enable the mods you want.

To add another source, paste the full path to one mod or a directory of mods in **Sources** and choose **Add folder**. Removing a source leaves its files in place. When copies share an ID, the local copy takes priority, followed by Workshop and then the extra folders. Enable the same gameplay mods on every computer in a session.

## Recording a game

**Settings → Game → Local Replay Checks** controls how often your recording saves a checksum of the simulated world. **Every 8 ticks** is the default. **Every tick** helps diagnose a replay that goes wrong. **Off** still records your inputs, but playback cannot tell you when the simulation drifted. You can still save, rewind and take over.

Online matches check the simulation independently of this setting. The game checks each replay for file corruption before playing it and compares the world checks that were saved with it.

## Watching together

Select **Play → Game → Replay**. Use **Open to online players** below the roster to invite friends. Pick **Last multiplayer game** to watch the whole previous match or pick a save to watch up to the moment you saved. The list shows identical timelines once. Choose **Watch** when everyone is ready. Use **Remotes** to grant playback controls to individual players. Only the host controls the timeline by default. Every viewer can move their own camera. Lobby bots sit out playback.

Selecting a replay shares the whole `.lct` file with the lobby, including any player names and campaign or mod progress stored in it. Guests who already have it can use their own copy under any name. Other guests download it automatically and keep a verified copy in `Replays`. Everyone still needs matching game data and mods.

Choose **Refresh replays** to retry a failed download or allow another 512 MiB of automatic downloads. For a replay larger than 512 MiB, copy it into `Replays` manually and refresh.

If a recording reports a different mod list or map, check **Overgrowth → Properties → Betas** in Steam on both computers. Different branches can install different levels and built-in mods even when the Lichenthrope builds match.

| During playback | Keyboard and mouse | Controller |
| --- | --- | --- |
| Pause or play | K or P | A |
| Back or forward five seconds | Left / right arrows or J / L | D-pad left / right |
| Slower or faster | Down / up arrows or minus / equals | D-pad down / up |
| Step one tick | Comma / period | |
| Toggle the pointer and clickable controls | Tab, or hold Alt temporarily | |
| Scrub with the pointer | Drag the timeline | |
| First / last frame | Home / End | X for first frame |
| Orbit the target | Move mouse, or middle-drag with cursor visible | Right stick |
| Fly freely | W A S D | Left stick |
| Ascend / descend | Space / Ctrl | RB / LB |
| Fly faster | Hold Shift | Click L3, resets when the left stick centers |
| Return to target, then cycle next / previous | Left / right click outside controls | Right / left trigger |
| Show or hide the bar | H | Y |
| Play from a paused tick when alone | T | View / Back |
| Ask to leave, then confirm | Esc, then Enter | B, then A |

A player’s camera follows their recorded view until you turn 2.25° in one motion. Small movements separated by 0.3 seconds of rest do not accumulate. Orbit keeps following their position. Panning detaches the camera and the listener. You hear sounds from the free camera without the previous character’s wind noise. A bot starts in orbit, so cycling from there goes straight to the next target.

## Saving and loading a game

Choose **Pause → Save game → + New save** to keep another save without overwriting an older one. Scroll through manual saves by screenshot, newest first. The autosave stays at the top and is always the one **Continue** uses.

Use **Pause → Load game** to resume a save directly with the current party. If seats need to be reassigned or a new ready check is required, the lobby opens first. Loading from the main menu still opens setup for a lobby save.

A checkpoint ends at the moment it was saved. When you finish or leave a game, the full run also appears in **Load game → Autosaves**. This works for solo, split-screen and online games. Campaigns keep a recording for each chapter. Honour games leave no recording.

The **Autosaves** list holds up to 12 entries, including the checkpoint used by **Continue**. To preserve a whole run, select **Keep** beside **Last game played**. You can also keep an older run or a checkpoint. Each moves into a permanent manual slot. Keeping the Continue checkpoint makes a copy so you can still resume. **Watch** plays the timeline, **Take over** starts a branch and **Host** opens an eligible multiplayer game. Deletion always asks for confirmation.

An older online save with a `world` field and no `timeline` in its JSON can still load through the old multiplayer system. It has no inputs to replay. Start a new match to use shared timelines and the desync warning.

Keep the save card’s JSON and matching `.lct` together in `Data/SessionSaves`. Previews live in `Data/Textures/SessionSaves`.
For a standalone level with a recording, the game checks
the recording and installed mods before opening the level. It replays to the
saved moment and gives you control. Save to another slot to keep both outcomes.
The new branch keeps its own progress.

## Trying a different move

When watching alone, pause and step to the moment you want to change. Choose **Take over** or press **T** or **View** to start a new branch. **Load game → Replays** also lets you take over from the end of a recording or host an eligible saved party.

Keep the `.lct` files in `Replays` with your saves. You can also copy a recording directly into another computer’s Lichenthrope `Replays` folder. Keep the same mods available. The game caches checkpoints every ten seconds of simulation by default and rebuilds them locally when needed. Use the same game and timeline version on every computer. Version 0.1.17 uses timeline revision 47. Keep the original build for older recordings and saves that use different gameplay mods or a different timeline revision. This includes recordings made with Survival 1.7.0.

## If two players see different fights

The shared timeline checks the simulation once a second. A mismatch shows **MATCH OUT OF SYNC** by default and stops recording the divergent match. Copy both players’ logs before restarting. Look for `MULTIPLAYER DESYNC` and compare the tick and checksums. A disagreement that clears between checks may go undetected.

- Windows writes `%LOCALAPPDATA%\Lichenthrope\logfile.txt`.
- Linux writes `~/.local/share/Lichenthrope/logfile.txt` or `$XDG_DATA_HOME/Lichenthrope/logfile.txt`.
- With `--write-dir`, look for `logfile.txt` directly in that folder.


## Checking a replay with software arithmetic

If the folder includes `lichenthrope-software`, it can independently check a recording made with the normal game. Open a terminal in the game folder and run

```sh
./lichenthrope-software --verify "/path/to/recording.lct" --disable-rendering --step-batch 11
```

Use the same game data and mods as the original session. A successful check reports how many world checks matched. Verification requires at least one recorded check in the selected interval. The software build takes longer because it evaluates game and physics arithmetic with integers. Use `lichenthrope-client` for normal play.
