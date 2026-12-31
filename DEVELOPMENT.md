# Lichenthrope technical guide

[Project overview](README.md) · [Play guide](overgrowth/PLAY.md) · [Build from source](#build-from-source) · [Replays and saves](#replays-and-saves) · [Networking](#simulation-and-networking) · [Verification](#verification)

## Play

Install Overgrowth through Steam. Download the archive for your computer from
[Releases](https://github.com/MikeECunningham/Lichenthrope/releases) and extract the entire folder.
On **Windows 10 or 11 x64**, run **lichenthrope-client.exe**. On **Linux x86-64**
(Ubuntu 24.04 or newer), run **./lichenthrope-client**. See the [play guide](overgrowth/PLAY.md)
for alternate Steam libraries, multiplayer and replay controls.

## Build from source

Use **Rust 1.100 or newer**. The Git checkout and the source archive both contain
the client, scripts, mods and map generator. If you downloaded the source archive,
skip the Git commands and open a terminal in the extracted folder. The game reads
the original assets from your Steam installation of Overgrowth.

On Windows x64, install Rustup and
Visual Studio 2022 with **Desktop development with C++** and the Windows SDK.
Run these commands in Developer PowerShell.

~~~powershell
git clone https://github.com/MikeECunningham/Lichenthrope.git
cd Lichenthrope
rustup toolchain install stable-x86_64-pc-windows-msvc
cargo +stable-x86_64-pc-windows-msvc run --release --locked
~~~

MinGW-w64 also works for the standard client. With x64 MinGW-w64 on PATH,
substitute `stable-x86_64-pc-windows-gnu` in both commands. The optional
[DLSS build](#local-dlss-builds) requires MSVC on Windows.

To cross-compile from Linux, install the x64 MinGW-w64 compiler with POSIX
threads. From the same checkout, run

~~~sh
rustup target add x86_64-pc-windows-gnu
cargo build --release --locked --target x86_64-pc-windows-gnu
~~~

For Linux x86-64, use a C/C++ toolchain with C++17, pkg-config and the ALSA
and udev development files. Cargo builds the shader compiler from the locked
dependencies.

On Debian or Ubuntu, install the system packages and use your Rust toolchain of choice.

```sh
sudo apt install build-essential pkg-config libasound2-dev libudev-dev git
git clone https://github.com/MikeECunningham/Lichenthrope.git
cd Lichenthrope
cargo run --release --locked
```

Windows starts with Vulkan. Linux starts with OpenGL. Change **Settings → Screen → Renderer** and restart, or use `cargo run --release --locked -- -c "renderer: vulkan"`. Vulkan needs a compatible graphics driver. Cargo links glslang into the client, so the Vulkan SDK and separate shader compiler libraries are unnecessary.

Use Vulkan for ray tracing and AMD FidelityFX Super Resolution 3.1.4. To enable the optional NRD denoiser on Linux, set `NRD_SDK` to a local NRD installation before building. Legacy VR is disabled.

### Local DLSS builds

For a compatible NVIDIA RTX GPU, read [NVIDIA’s DLSS SDK terms](https://github.com/NVIDIA/DLSS/blob/v310.9.16/LICENSE.txt) before proceeding. The following optional command downloads the pinned SDK directly from NVIDIA, builds a local client and starts it with DLSS Quality. The launcher uses Vulkan on both platforms. Use it only if you agree to NVIDIA’s terms.

**Windows x64** uses the MSVC toolchain above.

~~~powershell
cargo +stable-x86_64-pc-windows-msvc run --locked -p lichenthrope-stage -- --play-dlss
~~~

**Linux x86-64** requires a Vulkan driver.

```sh
cargo run --locked -p lichenthrope-stage -- --play-dlss
```

To select a renderer at launch, add `--renderer` after `--play-dlss`. For example, use `--play-dlss --renderer gl` to try OpenGL. These settings are also available under **Settings → Screen**. Restart when switching renderers.

| Renderer | Systems | DLSS modes |
| --- | --- | --- |
| `vulkan` | Linux and Windows | Super Resolution, DLAA, Ray Reconstruction with ray tracing |
| `gl` | Linux and Windows | Super Resolution and DLAA through GPU texture sharing with Vulkan |

OpenGL shares GPU textures and semaphores with Vulkan on the same device. If a Windows compatibility layer lacks `GL_EXT_memory_object_win32` or `GL_EXT_semaphore_win32`, use Vulkan. If DLSS cannot start, the game falls back to native resolution with temporal anti-aliasing. The screen settings show whether the current build and GPU can run DLSS.

Use `--setup-dlss` in place of `--play-dlss` to download and print the paths without starting the game. To reuse your own [SDK 310.9.16](https://github.com/NVIDIA/DLSS/releases/tag/v310.9.16), set `DLSS_SDK` to its root. The Windows cache is under `%LOCALAPPDATA%\Lichenthrope\SDK`. Linux uses `$XDG_CACHE_HOME/Lichenthrope/SDK`, normally `~/.cache/Lichenthrope/SDK`. Subsequent launches reuse the cache. Append `--` and any game arguments. Supplying `-c` or `--config` replaces the launcher’s graphics overrides. If you supply a custom config, set `renderer` there and omit `--renderer`.

The standard build runs without the SDK. Source exports and staged releases omit NVIDIA DLSS components, even when you have an SDK installed. Keep the enabled executable and runtime libraries local. NVIDIA has separate requirements for distribution. Ray Reconstruction currently produces a Vulkan synchronization diagnostic inside the SDK. See the [graphics test results](overgrowth/VALIDATION.md#graphics-and-performance).

### Make a local copy

Use a new output directory for each export. The first command checks the inputs. The next two create a movable game folder and an independent source workspace.

```sh
cargo run --locked -p lichenthrope-stage -- --check
cargo run --locked -p lichenthrope-stage -- target/Lichenthrope
cargo run --locked -p lichenthrope-stage -- --sources target/Lichenthrope-source
```

On Windows the staging tool uses your Rust toolchain. To cross-compile the
Windows release on Linux, install the MinGW-w64 tools described above and run

~~~sh
cargo run --locked -p lichenthrope-stage -- --windows target/Lichenthrope-Windows
~~~

To package an existing native Windows build, compile it with `LICH_RELOCATABLE=1` and replace `--windows` with `--windows-client path/to/lichenthrope-client.exe`. The packager checks the target architecture and release marker before staging the executable with the same scripts and notices.

Launch `target/Lichenthrope/lichenthrope-client` or run Cargo in the exported workspace. See the [play guide](overgrowth/PLAY.md). Add `--nrd` to the binary export to include a configured NRD runtime and its license.

Both exports use an explicit list of runtime overrides. Steam assets, personal map builds, navigation caches, user profiles and separately installed AI mods stay on your machine. The scaling adapters can use compatible local mods. Editor saves may contain complete maps, so review their contents and rights before sharing.

## Playing

**Play** opens a private lobby for a solo game, local split-screen, bots or a replay. Select **Game → Mode → Options → Map** to set up a match. **Join** opens saved hosts, direct connections and Command Link.

- **Open to online players** below the roster opens the QUIC lobby over UDP. Use matching builds. In a match the connections carry the shared command timeline. With **Allow latecomers** enabled, the listener stays open even when the host starts with only local players and bots. Editing and shared replay playback use their own protocols.
- **Command Link** in **Options → Hosting options** opens a private, deterministic session. Choose **Invite players** when the roster is ready. Guests use **Join → Command Link** and specify how many local players to bring. Each computer simulates the same match, including bots. The roster is fixed during play.

You can try a campaign or custom Play menu with a party even when the
mod has no multiplayer declaration. Selecting a launcher queues it for
**Start Game**. Only the host runs its setup menu. Command Link waits for
that menu to select a level before creating an invitation. Use matching
mods on each computer. A single-player mod may still assume there is one
actor or use local data that other players do not have.

Set `OVERGROWTH_DATA` or pass `--game-data` if Steam is outside the usual location. Lichenthrope keeps its own settings, caches, saves and recordings in `$XDG_DATA_HOME/Lichenthrope`, normally `~/.local/share/Lichenthrope`. Pass `--write-dir` to keep another profile separate.

Open **Settings → Game → Performance HUD** to see FPS, TPS, frame time and average traffic in kbit/s. TPS measures forward simulation steps per real second. It includes catch-up steps and excludes rollback retries and paused UI updates. Traffic combines incoming and outgoing rates across this computer’s connections. All readings update once a second. Command Link counts complete messages including framing. Host and Connect use the transport’s rolling rates.

## Replays and saves

Choose **Play → Game → Replay**. Select the previous game or a save slot, set playback permissions in **Remotes** and choose **Watch**. Use **Open to online players** below the roster for remote viewers. Guests reuse a matching timeline or download the selected game to `Replays`. Select **Refresh replays** to retry.

The host has the only remote at first. Grant one to any human viewer to let them control playback for everyone. Each person has a local camera, including split-screen viewers. Lobby bots stay in their seats without entering the film. The network carries the recording ID, readiness, transport requests and periodic timing corrections. After the selected replay is available, each computer simulates the recorded actors and handles its own cameras.

**Load game → Autosaves** keeps the 12 most recent checkpoints and completed or interrupted games in one list. The live Continue checkpoint stays in the window. **Keep** moves an older entry into a free manual slot or copies the live checkpoint. The game verifies the new recording before removing its automatic copy. Only local automatic saves rotate. Manual slots and downloaded recordings stay available. Honour games skip recording.

**Load game → Replays** also offers solo playback, **Take over** from the last tick and **Host** for eligible multiplayer saves. To change the outcome of a fight, watch alone, pause, seek and press **T** or the controller’s **View** button. The client keeps the original and writes your game to a new branch.

The replay library combines full games in `Replays` and the playable timelines in `Data/SessionSaves`. A manual save ends at the saved tick. The full game continues to grow until you leave. Changing levels, retrying or starting another match archives the previous game. To record multiple consecutive campaign levels in one file from the command line, add `--follow-levels` to `--campaign` and `--record`.

A `.lct` recording stores the setup, human commands for every tick and optional world checksums. New local recordings include the party’s starting upgrade pool and the public outfit and weapon skin choices needed to reproduce each character. Personal profiles stay on the original computer. By default the client caches a local checkpoint every 1,200 simulation ticks (10 seconds at normal speed). Only the current timeline format is accepted. Losing that cache means more simulation work on the next seek. Keep the matching scripts, mods and game data available when moving a recording to another computer.

**Settings → Game → Local Replay Checks** controls which world states a new local recording includes for comparison. The default samples the first tick and every eighth tick (15 Hz). A fixed-length run also samples its final tick. Choose **Every tick** to find the earliest divergence, or **Off** to keep the inputs without those samples. The command-line override `--checksum-every N` accepts any positive interval in ticks or `0` for Off. Changing it during a game affects future recorded ticks only.

Multiplayer checks the first tick, every 120 ticks and the end of a fixed-length session. Peers record those same checks regardless of their local settings. Playback and loading compare the checks the timeline contains. `--verify` stops at the first differing sample and reports an error if the interval contains no world checks. A difference that resolves between samples can go undetected. To investigate one, reproduce it with `--checksum-every 1`. Adding `--trace FILE` collects diagnostics every tick, even on a sparse replay.

The complete file, gameplay environment and checkpoint data are checked independently. Changing the sampling interval leaves input timing, prediction, checkpoint frequency, seeking and camera updates alone.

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

For example, record 30 seconds of Survival, verify it at a different render cadence, then take over 10 seconds in.

```sh
client=target/release/lichenthrope-client
"$client" --level Data/Levels/Project60/4_red_hills.xml --match survival \
  --bots 1 --seed 157 --record first.lct --ticks 3600
"$client" --verify first.lct --step-batch 9
"$client" --resume first.lct --seek 1200 --record second.lct
```

### Declaring fixed scenery

Lichenthrope can rebuild fixed props from the selected map or generated
recipe when loading a replay. This keeps their placements out of the local
checkpoint file, including the first checkpoint. Maps and mods can leave
everything unmarked and the engine will continue tracking it normally.

To opt in one unparented environment object, put this in its `<parameters>`
at authoring time.

```xml
<parameter name="Replay Static" type="int" val="1" />
```

For a level whose authored scenery stays fixed, use this in
`<LevelScriptParameters>`.

```xml
<parameter name="Replay Static Scenery" type="int" val="1" />
```

An object's own setting wins. Give a moving bridge, destructible wall or
animated prop `Replay Static` with `val="0"` to opt it out. Only integer
`1` opts in. The game reads the declarations once after loading each map.
Actors, script-spawned objects and triggers stay live. Grouped objects
use the full placement check.

The declaration only describes placement and collision. Gameplay, visual
effects and scheduled world checks still run. If an opted-in prop changes, the
recorder keeps the changed page for the rest of the chapter. Earlier
checkpoints can still load the original placement. Use
`LICH_CHECK_PLACEMENTS=1` during development to compare the cached and
fully captured state.

To check what your map actually reuses, set `LICH_TRACE_CHECKPOINT_TIME=1`
and record a game. The `Mounted scenery` line lists the placement and
collider pages available at load. In each `Checkpoint capture` line,
`mounted` counts pages still supplied by that map and `ranges` counts
the contiguous groups of those pages. If a bush moves and settles, its
page can leave the map group and later reuse the saved, settled state.
Keep the original map and mod versions available for recordings made
before you changed the map.

### Replaying a mod level

Some levels use `GetSavedLevel(level_name)` during startup to decide what to
generate. A local recording can contain that level's starting record, including
strings a mod wrote there. Review what a mod stores before sharing a recording.
The recorder accepts one matching record up to 128 KiB. A first visit plays
back as a first visit even on a computer with later progress. Command Link
starts this record empty on both machines. Campaign history and versioned
session data have their own contracts.

If a map also reads a setting shared with another map, its author can
[declare additional strings](overgrowth/PORT.md#saved-inputs-for-a-generator).
The declaration and recording are both local. A recording used for shared
viewing can carry those strings, so choose them with care.

Use [the mod replay check](overgrowth/workshop_replay.py) with trusted mods.
It needs an Overdone checkout with `Tools/mod_audit.py`, a built client and
the corresponding game data. This example uses an installed Workshop item.

```sh
steam="$HOME/.local/share/Steam/steamapps"
python3 overgrowth/workshop_replay.py --reference ../overgrowth-online \
  --game-data "$steam/common/Overgrowth" \
  --workshop "$steam/workshop/content/25000/1241215386" \
  --level Data/Levels/t2/vs/ghostvscat.xml
```

Repeat `--workshop` or `--mod` for dependencies. Use `--save` with a copy of
`savefile.sav3` to test a returning player. The check starts three clients
in turn with private write directories. It records the level, replays with
rollback and a different worker count, then requires a seek from a real
checkpoint. It checks the requested mod IDs and versions in each run.
`--viewer-save` supplies separate progress on the playback machine. The test
checks that both playback passes leave that file unchanged. Without a viewer
save, neither pass may create one.

Add `--report-inputs` to see the names and types of unscoped saved fields
the game actually reads while recording. The report marks fields in the
map's own record as `level`, strings selected by the map as `declared`,
and other reads as `external`. It never prints field values or adds fields
to a recording. External reads are leads to investigate. Some follow a write
in the same run, or affect only a menu. Try different starting saves to tell
which ones change the simulation. See [declaring a saved input](overgrowth/PORT.md#saved-inputs-for-a-generator).

This trace covers the string, integer and array accessors on unscoped
`SavedLevel` records. It does not cover campaign data, the contents of
external files, or branches the test skipped. It reports up to 256 distinct
names and types per level. A mod can use a player name as a key, so review
the output before sharing it.
`--output` keeps logs and private test data in a new directory. Repeat
`--expect` to require messages from the mod in every pass. Choose events
that happen after the seek point, about one third of the way through.
Try commands that exercise the mod and allow enough ticks to reach the
relevant event. Check graphics, menu transitions and multiplayer separately.

The [trigger test](overgrowth/tests/trigger_checkpoint/mod.xml) uses a stock
map. It duplicates a trigger, moves both volumes, creates a character, disables both boxes
and deletes the character during the rollback window. With 240 ticks the
first checkpoint lands at tick 80 while both boxes are disabled.

```sh
python3 overgrowth/workshop_replay.py --reference ../overgrowth-online \
  --game-data "$steam/common/Overgrowth" \
  --mod overgrowth/tests/trigger_checkpoint \
  --level Data/Levels/fight_test.xml --ticks 240 --expect "Trigger contacts verified"
```

For mods that support ordinary multiplayer, [the shared replay test](overgrowth/replay_lobby.py)
also accepts repeated `--workshop` and `--mod` arguments. It records a Freeplay
match, checks automatic transfer and reuse under a different filename, tries playback with
and without guest controls, and starts a live game after both viewers leave.
Run it from the development checkout in a private network namespace with
only loopback enabled. On Linux with unprivileged user namespaces available,
use the following command.

```sh
unshare -Urn sh -ec 'ip link set lo up
  exec python3 overgrowth/replay_lobby.py --workshop "$1"' \
  sh "$steam/workshop/content/25000/1936037827"
```

## Simulation and networking

Bevy schedules the live 120 Hz game loop and supplies the worker pool. The client uses Rust implementations of engine systems, the Bullet 2.89 paths used by the game, and the [AngelScript compiler and virtual machine](overgrowth/language/README.md). A Bevy render app extracts the views and prepares visible geometry for the OpenGL and Vulkan backends. The render graph uses their existing shader and presentation paths. Rendering and audio are presentation, outside the command stream.

Play and Join use an ordered bidirectional stream per party on the existing QUIC connection. Direct Command Link invitations use authenticated TCP. Both use six ticks of input delay by default (50 ms at 120 Hz). The lobby allows eight ticks of prediction and the command line defaults to six. A late input never authorizes a client to send a position, hit, bot decision or score.

When a local host opens an active game online, the engine checks the initial rules and reserves the port before leaving the map. It reloads the confirmed timeline in a private lobby and admits connections once the original party has been verified. A failed port reservation leaves the local game running.

For a late arrival the host takes a confirmed prefix and keeps streaming inputs while the newcomer catches up. A guest with an earlier copy can send its length and digest. The host checks the prefix before sending only the missing commands. The guest restores the newest compatible local checkpoint on that history or starts at tick zero. Live input starts after a matching heartbeat. The join itself is a host command, so a replay can cross the change in roster in either direction. The native checkpoint cache includes local engine and script state and never goes over the network. The [portable checkpoint proposal](docs/portable-checkpoints.md) describes a possible faster path for a new installation.

Set `LICHENTHROPE_DESYNC` to `warn` (default HUD and log), `log` or `crash`. Compare `logfile.txt` in each write directory. The command-line interface also supports `--command-host`, `--command-join`, `--command-delay` and `--prediction`. A non-loopback CLI session needs a common `LICHENTHROPE_LINK_KEY` of at least 16 bytes on every computer.

The game uses hardware single and double precision for script arithmetic with explicit conversions, a controlled floating-point environment and pinned simulation math. The renderer and mixer can use native math independently. Determinism is tested on Linux x86-64. Treat a new platform, gameplay mod or engine revision as a new compatibility target.

See [engine and game code](overgrowth/PORT.md), [physics coverage](overgrowth/BULLET-STATUS.md) and [the optional arithmetic verifier](overgrowth/verification/README.md) for details. The separate native comparison tools still require the reference source and toolchain.

### AngelScript calls and execution

For frequent cross-character messages, use `ReceiveActorEvent` with a text
fallback. For a named action with up to two integers, use `TryActorAction`.
The [Overdone actor API](https://github.com/MikeECunningham/Overdone/blob/main/Docs/Markdown/Actor%20events.md)
describes both interfaces, controller opt-in and network ownership.

On x86-64 the client compiles frequently executed stretches of bytecode to
native code. To isolate a script issue, launch the same save or replay with
`LICH_AS_NATIVE=off`, then with `LICH_AS_NATIVE=eager`. The default is
`auto`. See the [execution and testing guide](overgrowth/language/README.md#native-execution-on-x86-64)
for the cache, debugger and fallback behavior.

Peers can choose different execution policies. They still need matching
gameplay data. Keep the controller scripts that went with a recording if you
plan to play it again. Changing the execution policy leaves the replay
fingerprint alone, but replacing those scripts changes it.

### Director hooks, wallets and stats

Lichenthrope uses the same AngelScript interface as Overdone. See
[Director and session economy](https://github.com/MikeECunningham/Overdone/blob/main/Docs/Markdown/Director%20and%20session%20economy.md)
in the matching Overdone checkout. The Rust shop is available to every
level. A level hook can edit a budget or replace a complete formation, and
a host script can call `DirectorRefit` to change a group of living enemies.
Traditional Survival uses the battery, wave and seed. With Scaling,
**Budget growth** controls income. **Purchase costs** independently
sets how fast prices rise for AI, stats, armor, weapons, extra fighters and
species. Call `DirectorWaveQuote` to inspect a plan's budget and price
settings, then `DirectorPlanWave` to spend that quote.

Use session wallets for pending and spendable balances. Stat modifiers
belong to lobby slots and can be removed independently of purchases.
Wallets and modifiers participate in the session snapshot, rollback and
gameplay checksum. Keep the same mod code mounted for playback. Use the
request seed and stable shared IDs to make decisions. A speculative tick
can be rolled back and simulated again, so avoid external side effects.

### Preparing assets for later spawns

In a level script or level hook, declare likely actors and weapons during
`Init`. Use the same paths that you will pass to `CreateObject`.

```angelscript
void Init(string level_name) {
    PreloadActorAssets("Data/Objects/characters/rats/rat_actor.xml");
    PreloadItemAssets("Data/Items/flint_knife.xml");
}
```

The loader resolves the paths with the current mods mounted. It can prepare
body meshes, expressions, fur, item samples and controller bytecode while
the loading screen is visible. An actor's script globals initialize at
spawn. The game rechecks the selected controller and its source then.
Later hints spread mesh and item work over ticks. Newly discovered scripts
may still compile on first use. Each queue holds up to 12 distinct pending
paths. The load phase considers up to four different controllers.

These hints are local. Run them on each peer. They provide no object ID or
completion event. Keep spawning at the same simulation tick regardless of
worker progress. A miss uses the ordinary loader. Timeline checkpoints
store the orders and live actors independently of these caches.

Survival 1.8 plans each team's next wave at the start of its current one
and prepares units and weapons during the countdown. Deployment chooses
positions using the live battlefield. Recordings that list Survival 1.7
require that version of the mod, even for a different game mode.

### Checking Director hooks

In a development checkout with isolated loopback networking, run
`python3 overgrowth/match_replay.py director` to record a third-party
hook, roll back across a purchase and seek to both sides of it. The
[fixture](overgrowth/tests/director_hook.as) uses the same API as a mod.
`python3 overgrowth/multiplayer.py --suite director-authored` tests a
standalone level hook against the wolf on Ice Cliff. Its
`local_roster.com-wolfire-overgrowth-campaign` session rule keeps a local
slot in solo Play with no network worker.
`python3 overgrowth/multiplayer.py --suite director-network` checks
host authority and restores enemy orders on two peers.
The `director-rates` suite checks that changing income leaves prices intact
and changing prices leaves income intact. The `party-launcher` suite starts
a custom campaign with local players, a bot and a remote guest.

## Verification

Run `cargo run --locked -p lichenthrope-stage -- --languages` to count the code in a source export, both with and without the Overdone content overrides. Downloaded crates and original assets are excluded. The development checkout also has `python3 -B overgrowth/port_inventory.py --languages` to inspect the Overdone source manifest and the executable’s direct dynamic dependencies.

See [Port checks](overgrowth/VALIDATION.md) for the tested maps, multiplayer scenarios, comparisons with the original game and known differences.

On Windows, run the client, physics, networking, storage, platform and packaging
tests from the development checkout or the standalone source archive.

~~~powershell
cargo +stable-x86_64-pc-windows-gnu test --release --locked -p overgrowth-port -p lichenthrope-physics -p lichenthrope-transport -p lichenthrope-storage -p lichenthrope-platform -p lichenthrope-stage
cargo +stable-x86_64-pc-windows-gnu test --release --locked -p lichenthrope-language --test native-windows
~~~

Two optional Windows tests scan installed maps and compare Ogg playback with FFmpeg. Put FFmpeg on PATH, set `LICH_TEST_GAME` to the Overgrowth installation folder, then run

~~~powershell
cargo +stable-x86_64-pc-windows-gnu test --release --locked -p overgrowth-port -- --ignored
~~~

The Windows client links the game and AngelScript libraries together with their
host functions. Standalone tests for those two libraries currently require
Linux because MinGW retains references to the missing host functions. On
Linux, run the full workspace suite with

```sh
cargo test --release --locked --workspace
```

### Development checks

The Python scenarios use the test driver in an Overdone checkout. Set `OVERDONE_SOURCE` to that checkout so Python can find `Tools/ogmp`. The timeline tests run the Lichenthrope client with its own scripts, separate temporary profiles and a private loopback network. They require a graphical session, Steam data, Overdone’s test dependencies and the `ip` command from iproute2. Building and playing Lichenthrope requires no Overdone checkout.

The development checkout includes comparison tools, game scenarios and an early standalone prototype documented in `docs/PROTOTYPE.md`. The export omits them.

```sh
python3 -B overgrowth/port_inventory.py
unshare -Urn -- bash -ec '
  ip link set lo up
  python3 -B overgrowth/replay.py
  python3 -B overgrowth/replay_lobby.py
  python3 -B overgrowth/lobby_timeline.py
  python3 -B overgrowth/lobby_timeline.py --mode deathmatch --cached
  python3 -B overgrowth/lobby_timeline.py --diverge
  python3 -B overgrowth/lobby_timeline.py --together
  python3 -B overgrowth/lobby_timeline.py --open-during
  python3 -B overgrowth/lobby_timeline.py --split
  python3 -B overgrowth/lobby_timeline.py --mode deathmatch --spectate
  python3 -B overgrowth/campaign_link.py --arrive first
  python3 -B overgrowth/campaign_link.py --arrive second
  python3 -B overgrowth/party_load.py
  python3 -B overgrowth/multiplayer.py --suite lugaru-retry
  python3 -B overgrowth/campaign_replay.py
  python3 -B overgrowth/command_menu.py --controls
'
```

See [verification on Linux](overgrowth/PORT.md#verification-on-linux) for the native comparisons.
