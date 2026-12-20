# Story campaigns

> This page covers the experimental simulation. See [the game client](../README.md) to play the Overgrowth port.

Choose **Campaign → Tab → Maps**. The first row selects a full story. **Next story** cycles through installed campaigns. Right-click to cycle backward. Selecting an individual map instead launches a single encounter. Save your selection with **F6**. After you start a story from the menu, the client builds chapters in the background. Press **Escape** to cancel. If the player list changes during import, the host must launch again with the updated roster.

Start the first two levels from a local Overgrowth installation with this command.

```sh
export OVERGROWTH_DATA="$HOME/.local/share/Steam/steamapps/common/Overgrowth/Data"
cargo run -p lichenthrope --features client --bin lichenthrope-prototype -- \
  --manifest "$OVERGROWTH_DATA/Mods/wolfire_overgrowth_campaign/mod.xml" \
  --chapter 0 --chapters 2 --save story.ltln
```

The chapter index starts at zero. Omit both chapter flags to import the entire campaign. The importer builds all selected chapters before play, which can take tens of seconds in a debug build. Add `--split` for two local players. Both see a shared camera during scripted scenes. Local and network seats share the campaign party with a maximum of 32 lobby participants. Any human participant can advance a line with **E** or the west face button, or skip a scene with **Left Shift** or the east face button. Lines also advance automatically. Press **F5** to save the current timeline.

## Training

Choose **Training** in the story selector or launch with `--manifest "$OVERGROWTH_DATA/Levels/tutorial.xml"`. The standalone course uses the installed training terrain and the map’s sparring and equipment markers. Its 14 lessons cover movement, climbing, unarmed combat, defense, equipment pickup, throwing and sparring with a rabbit and a wolf. Hints show the local controls. Hold **right mouse** or **LT** for two seconds to skip one lesson. Release before skipping another.

This course condenses the original tutorial to the moves available in Lichenthrope. It does not implement every exercise, including the original fire sequence. Any human can complete a shared lesson. Replay and rewind restore the current lesson, sparring partner, equipment and skip timer together.

## Goals and allies

Campaign XML defines the order of levels. Within each scripted level, the importer follows the numbered goals from the level controller hotspot.

* Follow the checkpoint marker to complete a `reach` objective. Any human player can trigger it. Some goals accept several locations or require staying in a zone for a set time. A `reach_skippable` or `defeat_optional` goal allows a later objective to count first.
* Defeat the named opponents in a `defeat` goal. A `spawn_defeat` opponent enters play when its goal begins. Combat goals can have different delays before the next event.
* Dialogue can activate a fighter, move the cast, change equipment, begin another scene or end the level. Enter a marked exit to trigger a closing conversation. Some chapters consist entirely of dialogue.
* Player allies and civilians share the map with the opponents. Characters with overlapping allegiances remain neutral. Static characters wait for their scripted activation. Guards follow authored patrol links when available. Recruited companions retain their slot, experience, purchased race and armor across levels. Purchased items keep their serials when chapter starting equipment moves them to a belt.
* A completed goal restores health and updates the rally point. Fallen players and companion bots respawn near the authored player marker when their timers expire. The story cast stays separate from the party. The first rally point is the opening spawn. Entering a fatal fall zone triggers the same death and respawn sequence as a combat defeat.

Maps without a goal controller use the earlier encounter rules. Distant groups can become separate fights, and maps without enemies use a checkpoint route or a distant exit.

## Authored level effects

The importer preserves hotspot rotation and scale. Crossing a boundary pushes the character in the direction set by the level designer. Pushes from overlapping boundaries combine. A ledge catch is unavailable while any active `no_grab` box overlaps the character. Wall movement remains available.

An `activate_characters` volume can wake static guards and change the music as soon as a human teammate enters it. It waits for everyone to leave before firing again. The trigger cannot summon a later reinforcement or make neutral civilians hostile.

Lava and generic kill zones inflict lethal blood damage. Generic zones honor the map's separate player and NPC filters. For example, the NPC-only zones on White Flags spare human players. A fall checkpoint instead causes a knockout once its required progress has been reached. The original lava ignition effect and moving spike traps are still missing.

Therium-2 uses `player_jump_height` to set the launch velocity multiplier and sustain fuel throughout a level. Each player gets that adjustment on their own ground jumps. One player jumping leaves a teammate's current jump alone. Empry, for example, uses about 65% of the usual launch speed and 0.1 seconds of sustain.

The timeline includes the compiled effects, occupancy and enabled states. Replaying an earlier recording retains the areas that were present when it was created. Start a new campaign to import newly supported effects.

## Hints and music

Tutorial zones display the local player's controls for movement, climbing, defense, stealth and other actions. Split-screen players see their own hints. A scripted cue can also display a short instruction outside a zone. The four main campaigns in the tested installation contain 29 tutorial hotspots.

The client reads song banks from the installed music XML and mixes the matching tracks as combat, dialogue or the chapter outcome changes. Scripted music overrides take precedence over the automatic combat mix. Stem playback is local to the client. The timeline records cue changes, so seeking restores the selected mix without saving audio samples or exact playback positions.

## Other shipped campaigns

Change the manifest argument to a path in the same installation.

| Manifest | Story |
|---|---|
| `Mods/wolfire_lugaru_campaign/mod.xml` | Lugaru. Speak with villagers or defeat remaining threats. |
| `Mods/wolfire_timbles_therium/mod.xml` | Therium-2. Gates can connect to different chapters according to the route and outcome. |
| `Mods/wolfire_drika/mod.xml` | Drika. An ending can depend on how the fight ended. |

Use **E** near a manual dialogue marker. A named route follows its manifest's `levelnext` table. A branch outside the imported chapter range ends the run. For route conditions, awake opponents count as undisturbed, bone depletion counts as a knockout, and bleed depletion counts as lethal. These are approximations of the original script's knockout states.

## Replay and verification

A save includes the imported collision surfaces, cast, goals, dialogue instructions and shot coordinates. The current line, queued actions, trigger state, onstage poses, rally point and delayed transitions are part of the checkpoint. Loading or seeking reuses those records. Rendering still requires the installed art and animations. Dialogue text from the local install can be present in a saved game.

```sh
cargo run -p lichenthrope --features client --bin lichenthrope-prototype -- --replay story.ltln
cargo test -p lichenthrope --test campaign
cargo test -p lichenthrope --test campaign -- --ignored --nocapture
cargo test -p lichenthrope --features client --bin lichenthrope-prototype story:: -- --include-ignored
```

To generate a playable **White Flags** recording from the installed chapter, run this test. Its player steers around the long-jump bridge and the canyon, fights the guards and reaches the closing scene. It uses ordinary input commands from start to victory. The test compares the serial simulation, parallel timeline and saved recording by final state hash. Omit the environment variable to skip writing the recording.

```sh
LICHENTHROPE_WHITE_FLAGS_REPLAY=white-flags.ltln cargo test -p lichenthrope --test campaign_inputs -- --ignored --nocapture
cargo run -p lichenthrope --features client --bin lichenthrope-prototype -- --replay white-flags.ltln
```

The regular tests include a short campaign written for the test suite. They verify dialogue, a reinforcement, ally activation, timed arrival, fall-zone death, checkpoint respawn, a narrow climbing platform, a 32-seat group respawn, travel across levels and a replay with the source files removed. The optional tests read the local installation. They verify guard activation by a second player on Slaver Path, a fall into lava and rewind on Magma Arena, and the shorter launch on Empry. These counts describe the main campaigns in the tested Steam build.

| Campaign | Levels | Scenes | Spoken lines | Enemies on patrol routes |
|---|---:|---:|---:|---:|
| Overgrowth | 29 | 107 | 596 | 63 |
| Lugaru | 21 | 33 | 219 | 26 |
| Drika | 10 | 55 | 586 | 6 |
| Therium-2 | 47 | 286 | 2,337 | 97 |

The full campaign route tests in `tests/campaign.rs` move players onto trigger sites, supply enemy defeats and advance scripted time. They check the final victories of Overgrowth and Lugaru, both Drika endings and two routes through Therium-2. They do not establish that a human can traverse every route.

## Compatibility

The interpreter implements the campaign goal and dialogue commands in Rust. It follows named transitions or manifest order and uses tiled, quantized collision geometry. A jump, trigger edge or scripted placement can differ from the original game. Dialogue supports authored shots, field of view, poses, captions, speaker colors and voice sound groups. The client reads speaker sound routing from the installed dialogue script and samples from its local audio files. Facial targets, camera depth of field, and arbitrary AngelScript hotspot logic remain outside this interpreter. See [mod scripts](scripts.md) for the separate deterministic session hooks.
