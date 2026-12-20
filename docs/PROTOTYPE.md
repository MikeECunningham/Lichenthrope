# Lichenthrope simulation prototype

> This page covers the experimental simulation. See [the game client](../README.md) to play the Overgrowth port.

This experiment runs a fixed-point simulation at 120 ticks per second. It records human commands, runs the bots locally, and can rewind a match to correct a late input or show a replay.

**Status · playable development build.** The client reads characters, animation clips, attack descriptors, maps, scenery, equipment, sounds and fonts from your Overgrowth installation. Gameplay and rendering still differ from Overdone. [Port status](PORTING.md) lists the gaps.

Overdone builds on [crxhvrd’s Overgrowth Online](https://github.com/crxhvrd/overgrowth-online) and [Wolfire’s Overgrowth](https://github.com/WolfireGames/overgrowth). This project uses their game concepts, file formats and gameplay reference code. The port is a separate application. It leaves your Steam install, Overdone saves and mods alone.

## Play on Linux

Install Rust with Cargo and the Linux development packages for Bevy’s display, audio and controller backends. On this machine the project was built with Rust 1.99.0 and the checked-in dependency lockfile.

```sh
cd ~/projects/Lichenthrope
cargo run -p lichenthrope --release --locked --features client --bin lichenthrope-prototype
```

The optimized executable is `target/release/lichenthrope-prototype`. For faster incremental builds, use `cargo build -p lichenthrope --locked --features client` to create the two debug executables used in the examples below. The client searches common Steam locations and Steam’s registered library folders. For another library, set `OVERGROWTH_DATA` to the folder that contains `Characters/turner.xml`, then launch again.

```sh
export OVERGROWTH_DATA="$HOME/.local/share/Steam/steamapps/common/Overgrowth/Data"
target/debug/lichenthrope-prototype --mode Survival --rules examples/boosts.json --save run.ltln
```

Select a mode with the mouse or keyboard. **Tab** opens setup for maps, players, options and profiles. **P** toggles a second local player with a gamepad. During local play this hands over a bot or brings a partner into a solo story. **Enter** starts the game. The [client guide](CLIENT.md) covers controls and settings. [Rendering](RENDERING.md) covers optional GPU ray tracing and DLSS Super Resolution.

### Game modes

| Family | How to play |
|---|---|
| [Campaign](campaign.md) | Choose Training or one of four installed stories. Follow dialogue, patrols and objectives across 107 campaign maps. |
| Arena | Fight through elimination rounds. |
| Survival | Survive timed waves. Teams share battery breaks. Use the [progression shop](progression.md) or add [rule scripts](scripts.md). |
| Sandbox | Explore a map. Press **F4** to place scenery and markers, then save a [map variant](variants.md). |
| Deathmatch, Capture the Flag, Heavenly Blade | Score eliminations, bring flags home, or keep possession of the blade. |
| King of the Hill, Territories, Assault | Control the active hill, claim multiple zones, or plant and defend a timed objective. |
| Big Bad Wolf, Infection, VIP | Fight for the wolf role, convert opponents, or protect a designated teammate. |

The nine PvP families include [40 built-in variants](versus.md) adapted from Overdone’s Halo-inspired rules. Some individual settings and bot tactics differ. [Movement](movement.md) and [player traits](traits.md) describe the current mechanics.

### Saves and replays

**F5** writes a timeline. **F2** opens the save browser. **R** enters replay. Drag the time bar or use the arrow keys to seek. **Shift + arrow** steps one tick. Use **[** and **]** to jump between events or **Up** and **Down** to change playback speed. **Enter** takes control of an eligible local recording on a new branch. The old file remains intact.

```sh
target/debug/lichenthrope-prototype --replay run.ltln
target/debug/lichenthrope-prototype --resume run.ltln
target/debug/lichenthrope-prototype --mode Sandbox --map examples/courtyard.variant.json
```

After building the command-line tools below, try the included Courtyard Crossing scenario. This example pauses just before the first fight. Press **Enter** to take over the blue team’s first fighter.

```sh
target/debug/lichenthrope record crossing.ltln --mode Ctf --map examples/courtyard.variant.json --inputs examples/courtyard.inputs.json --ticks 7200
target/debug/lichenthrope-prototype --replay crossing.ltln --at 129
```

With the Overgrowth campaign installed, you can also generate a complete White Flags playthrough from ordinary player commands. The test checks victory and compares single-threaded execution with the parallel simulation.

```sh
LICHENTHROPE_WHITE_FLAGS_REPLAY="$PWD/white-flags.ltln" cargo test -p lichenthrope --locked --test campaign_inputs -- --ignored
target/debug/lichenthrope-prototype --replay white-flags.ltln
```

### Multiplayer

Press **F3** to host, join, browse saved hosts or rehost a multiplayer save. Assign players and bots to seats before launch. The host can press **F10** to reopen the lobby at the last confirmed tick, reassign a player, or let a friend take over an existing bot. Run one process per machine on a trusted network. The [network guide](network.md) includes a two-machine shortcut, a three-machine split-screen example, input delay, desync reporting and resuming a multiplayer save. All endpoints need compatible builds and the same resolved setup.

### Mods and profiles

Open Setup to edit profiles, choose character looks, save a rules variant or adjust progression. The Mods tab checks compatibility and shows conflicts before launch. The [package guide](packages.md) describes Workshop maps, portable scripts, supported Overdone packages and their limits. Saved sessions embed resolved gameplay data. Changing a local profile or editing a script leaves recorded matches unchanged.

## Inspect the simulation

The command-line tools run without a display. Creating a stock match needs the game files. Verifying, inspecting and branching a recording need only its timeline and a compatible executable.

```sh
cargo build -p lichenthrope --locked --bin lichenthrope
target/debug/lichenthrope record sample.ltln --mode Deathmatch --rules examples/tide.json --inputs examples/run.json --ticks 3600
target/debug/lichenthrope events sample.ltln
target/debug/lichenthrope inspect sample.ltln 900
target/debug/lichenthrope verify sample.ltln
target/debug/lichenthrope branch sample.ltln 900 alternate.ltln --ticks 600
```

[Simulation and replay internals](DETERMINISM.md) explains tick ordering, simultaneous actions, mod boundaries, rollback and file compatibility.

```sh
cargo test -p lichenthrope --locked
cargo test -p lichenthrope --locked --features client
# Include the installed assets and cross-build recording checks
./tools/check-determinism.sh
```

## Source and assets

The source is under [Apache 2.0](../LICENSE). The Overgrowth game data and NVIDIA SDK are separate. Neither is included in this project.
