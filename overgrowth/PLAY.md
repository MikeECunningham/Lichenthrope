# Lichenthrope

Install Overgrowth through Steam and extract the complete archive into its own folder. The game reads the original art, music and levels from your Steam installation. Keep the executable, libraries and Data folder together.

| Platform | Launch | Settings, saves and recordings |
| --- | --- | --- |
| Windows 10 or 11 x64 | **lichenthrope-client.exe** | %LOCALAPPDATA%\Lichenthrope |
| Linux x86-64 | ./lichenthrope-client | $XDG_DATA_HOME/Lichenthrope, usually ~/.local/share/Lichenthrope |

To change renderers, go to **Settings → Screen → Renderer** and restart.
Choose **Vulkan** for ray tracing and upscaling.

If you can't reach the menu on Windows, try a different renderer in
`%LOCALAPPDATA%\Lichenthrope\Data\config.txt`. For example, change
`renderer: gl` to `renderer: d3d12` or `renderer: d3d11` if the driver
rejects OpenGL 4.6. The Direct3D folder beside that file contains
`startup.txt` and, after a fallback, `startup-dx12.txt`. Include both
if you report a launch problem.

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
- For friends on other computers, choose **Play → Options → Hosting options → Open to online players**. Guests choose **Join** and enter your address or select a saved host. The lobby uses QUIC over UDP. Use matching Lichenthrope builds on every computer. Starting without remote players closes the listener. You can reopen it from **Pause → Open to online players**.
- For a fixed roster with prediction and rollback, enable **Command Link** in Hosting options, then choose **Invite players**. Guests use **Join → Command Link**. Agree on the number of seats and use matching game builds, data and gameplay mods.
- Turn on **Settings → Game → Performance HUD** for FPS, TPS, frame time and average network traffic. **TPS** counts simulation steps per real second. **Net avg** shows total traffic on this computer with incoming and outgoing rates in kbit/s.

### Playing with friends

**Ready check** in **Hosting options** gives each computer with active players one vote. The local leader readies the whole party. Anyone can withdraw their vote during the five-second countdown. One party can start right away.

When **Allow latecomers** is on, set **Late arrivals** to join now, join next round or spectate. Spectators can switch between fighters with **Q / E** or **LB / RB**. The host can admit them from **Pause → Players**.

For **Teammate revival**, choose the mode default, **Manual** (crouch and hold Grab to drag an ally for three seconds), **Auto after combat** (six seconds out of combat) or **Off**. Lives and round limits still apply.

After a match, open **Last match** to check scores. **Queue rematch** restores the map and rules for the current party. If you recorded the match, **Watch replay** selects that recording for playback.

### Generated maps

Under **Map**, choose **Generated arena** for a new field between matches. Rounds within a match keep the same field. In Survival, PvP and Freeplay, choose **Abandoned field** for a compact fight or **Generated landscape** for a larger map. The lower row lets you choose one of nine landforms or shuffle them with **Any landscape**.

The host selects a seed when the match starts. Each computer uses its own Overgrowth installation to build the same map. The level name in a save or replay identifies that exact layout. You can clear the generated cache between sessions without losing the map.

### PvP objectives

The PvP and PvP Weapons variants use the same base and zone locations on built-in maps. Saved builds inherit those placements and check them against the edited terrain and obstacles. On generated landscapes the game picks dry ground near the route. In Abandoned Field it stays inside the fence. Other maps use navigation and ground checks. Automatic placements avoid deep or lethal water, spikes and active death volumes. Use **Build** to place markers for a jump course, a custom water effect or a specific attack route. Your markers take priority.

### Survival on high ground

Waves keep at least 10 metres clear of the defending team. Raiders can approach from another elevation, including the foot of a spire. If **Move to open ground** appears, the remaining enemies need room to arrive. Move toward a wider path or platform.

### Insane AI

Select **Insane** in the lobby to put Overhaul tactics on top of Expert rules. Tune skill variation, aerial combat, jump kicks, weapon throws and feints under **Insane AI**. A bot can inherit the room difficulty or have its own. Its last two training upgrades are **Insane** for tactics (10,000 XP) and **Scaling** for automatic stat training (15,000 XP).

With AI scaling enabled, the director can improve judgment, feints, jump kicks, aerial combat and throws independently for each enemy. Each skill has five ranks and costs one point per rank. The command host supplies the AI settings. Recordings retain those choices and the seed used for fighter styles.

## Mods

**Mods** groups your local mods, installed Steam Workshop items and any extra folders. Subscribe through Overgrowth's Workshop in Steam. Once Steam finishes downloading, choose **Mods → Sources → Rescan** and enable the mods you want.

To add another source, paste the full path to one mod or a directory of mods in **Sources** and choose **Add folder**. Removing a source leaves its files in place. When copies share an ID, the local copy takes priority, followed by Workshop and then the extra folders. Enable the same gameplay mods on every computer in a session.

## Recording a game

**Settings → Game → Local Replay Checks** controls how often your recording saves a checksum of the simulated world. **Every 8 ticks** is the default. **Every tick** helps diagnose a replay that goes wrong. **Off** still records your inputs, but playback cannot tell you when the simulation drifted. You can still save, rewind and take over.

Command Link keeps its own multiplayer checks. The game checks each recording for file corruption before playing it and compares the world checks that were saved with it.

## Watching together

Select **Play → Game → Replay**. Pick a recording, then choose **Watch**. **Remotes** lets you open the lobby to online viewers and grant playback controls to individual players. Only the host controls the timeline by default. Every viewer can move their own camera. Lobby bots sit out playback.

Each computer needs a matching recording and game data. Copy the `.lct` file into its `Replays` folder, then select **Refresh recordings**. File names can differ. The host sends playback controls and timing updates. Cameras stay local.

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

## Loading a game

Use **Pause → Load game** to resume a save directly with the current party. If seats need to be reassigned or a new ready check is required, the lobby opens first. Loading from the main menu still opens setup for a lobby save.

Keep the save card's JSON and matching `.lct` file together in
`Data/SessionSaves`. Previews live in `Data/Textures/SessionSaves`.
For a standalone level with a recording, the game checks
the recording and installed mods before opening the level. It replays to the
saved moment and gives you control. Save to another slot to keep both outcomes.
The new branch keeps its own progress.

## Trying a different move

When watching alone, pause and step to the moment you want to change. Choose **Take over** or press **T** or **View** to start a new branch. **Load game → Replays** also lets you take over from the end of a recording or host an eligible saved party.

Keep the `.lct` files in `Replays` with your saves. To watch one on another computer, copy the recording to that computer’s Lichenthrope `Replays` folder. Keep the same mods available. The game caches checkpoints every ten seconds of simulation by default and rebuilds them locally when needed. Use the same game and timeline version on every computer. Version 0.1.11 uses timeline revision 45. Keep the original build for older recordings and saves that use different gameplay mods or a different timeline revision. This includes recordings made with Survival 1.7.0.

If Command Link reports a mismatch, the two simulations have diverged. Recording stops at the last confirmed history. Check the game version, mod versions and data on both machines before starting another game.


## Checking a replay with software arithmetic

If the folder includes `lichenthrope-software`, it can independently check a recording made with the normal game. Open a terminal in the game folder and run

```sh
./lichenthrope-software --verify "/path/to/recording.lct" --disable-rendering --step-batch 11
```

Use the same game data and mods as the original session. A successful check reports how many world checks matched. Verification requires at least one recorded check in the selected interval. The software build takes longer because it evaluates game and physics arithmetic with integers. Use `lichenthrope-client` for normal play.
