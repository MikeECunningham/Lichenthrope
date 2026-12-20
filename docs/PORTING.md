# Port status

> This page covers the experimental simulation. See [the game client](../README.md) to play the Overgrowth port.

Lichenthrope is a separate Rust and Bevy application. Its gameplay reference is Overdone at `40ed9c66`. Use a separate folder for saves. Keep Overdone installed for existing saves, its network servers and legacy mods that depend on engine bindings.

## What runs today

| Area | Implemented | Remaining differences |
| --- | --- | --- |
| Simulation | 120 Hz fixed point, Bevy schedules, simultaneous contacts, rollback, verified command timelines, local bot decisions | Movement, collision, reactions and combat differ from the original solver and scripts. |
| Skeletal physics | Installed PHXBN proportions and ANM release poses, joint constraints, mass-weighted joint impacts from attack and projectile contacts, knockdowns, sleep, recovery and get-ups, all checkpointed | Up to 32 points represent a character. Melee contact uses reach and facing. It maps the authored impact height to body points. Animated limb sweeps, joint friction, active balance and inertia differ from Bullet. |
| Characters | Five species, 19 selectable installed looks, story-specific appearances, authored palettes, facial and hand morphs, leg IK, skinned fur, armor attachments and two-handed grip IK | Secondary grip IK, expression and animation blending, cloth, fur and some equipment fitting remain approximate. |
| Maps | Level XML, heightmaps, collision OBJ meshes, layered surfaces, scenery, water, spawns, objectives, local editing and saved variants | Fixed-resolution collision samples can miss irregular edges, thin ledges, narrow tunnels or moving geometry. Maps use bounded windows or a set of joined campaign tiles. |
| [Campaign](campaign.md) | Four installed campaigns, 14 Training lessons, authored objectives, checkpoints, cast, patrol routes, dialogue, cameras, sound groups, triggers and named branches | White Flags completes through player commands. Other automated routes supply trigger entry and defeats. They do not prove a full human playthrough. Training condenses the tutorial and skips the fire sequence. Moving hazards, some cinematic commands and script-controlled mechanics still differ. |
| Match rules | Campaign, Arena, Sandbox, Survival and nine PvP families, [40 adapted presets](versus.md), inheritance, camouflage, signed scores, succession, objectives and respawns | The options layout, role timing, equipment classes, some score modifiers, bot tactics and map triggers differ from Overdone. |
| [Progression](progression.md) | Team and individual XP, shared purchases, handicaps, healing, loot, companions, armor, equipment assignment, weighted free choices, persistent unlocks and deployment budgets | Four equipment classes, simplified armor coverage and a smaller set of AI behaviors. Individual play groups companions with the team leader. |
| Menus | Mode, map and rules setup, local profiles, cosmetic selections, controller navigation, presets, save previews, replay, local drop-in and network lobby | Local build mode, two local seats, different menu layouts and a smaller range of settings. |
| [Multiplayer](network.md) | TCP lobby, saved hosts and status probes, player and bot seats, swaps, split screen, saved-game hosting, confirmed-tick lobby recovery, UDP prediction and rollback, confirmed checksums | Changing guest ownership pauses play and requires reopening the lobby. No seamless live admission, public matchmaking, NAT relay, host migration or automatic reconnect service. Tests use local sockets. |
| [Mods](packages.md) | In-game package browser, Workshop maps, XML package discovery, session schema adapters, bounded fixed-point scripts, verified bytecode, portable hooks and replayable state | Arbitrary AngelScript, legacy native bindings and JIT extensions require individual ports. An installed mod may provide compatible data without compatible gameplay logic. |
| Graphics | Bevy raster client, installed art and audio, optional Solari and NVIDIA DLSS Super Resolution | GPU ray tracing is experimental and single-view. NRD, DLSS Ray Reconstruction and the complete original post-processing stack are absent. |
| Platforms | Linux x86-64, graphical client on an NVIDIA GPU and headless scenarios under ARM64 emulation | Physical ARM machines, other graphics vendors, Windows, macOS, physical controllers and high-latency WAN play still need independent tests. |

## Content boundaries

A match imports attack parameters from `Data/Attacks` and event times from animation clips. The selector covers nineteen ordinary moves across unarmed, dagger, sword, spear and staff categories. Reach, contextual counters and move selection differ from the original character scripts. When an optional descriptor is unavailable the simulation uses fixed category defaults.

The gameplay library contains a small synthetic collision fixture called `Arena::training()` for tests. The graphical client uses installed game art. Headless verification can run without Steam once a match is recorded. Keep private game data and SDK files out of the source distribution.

## Checking fidelity

For a behavior comparison, identify the corresponding Overdone script or engine path, input frame and observable result. Record a regression that covers the timing, including simultaneous requests when applicable. Verify the replay from genesis and from a nearby checkpoint on both executors. Compare movement, timing and appearance against the original application separately. A matching simulation hash only establishes repeatability of the tested run.
