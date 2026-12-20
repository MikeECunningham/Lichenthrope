# Simulation and replay internals

> This page covers the experimental simulation. See [the game client](../README.md) to play the Overgrowth port.

The goal is one committed game state for a given starting snapshot and ordered stream of human commands. Only the simulation library owns that state. The window, audio mixer and UDP sockets live outside the tick. They can change when the next command arrives. They cannot advance a timer inside a rule or choose a random outcome.

## Tick contract

`State.tick == t` is the state immediately **before** consuming frame `t`. Input `t` produces state `t + 1`. A frame is a map from actor ID to two signed movement components, two signed aim components and one action. Absence means neutral. An entry in a recording's sparse frame table replaces the entire previous frame, including any releases.

One unit is 1/4096 m. Velocities use units per tick and a tick lasts 1/120 s. Motion carries signed remainders for fractional accelerations. The map importer parses decimal and scientific notation with integer arithmetic. The animation reader extracts integer millisecond event times and rounds up to the first eligible tick. The rig importer decodes PHXBN joint lengths and ANM release poses from their IEEE bit patterns with integer arithmetic. The renderer interpolates the detailed visual skeleton independently.

### Read, reduce and commit

The design follows the reducer and accumulator pattern in the reference Bevy project. In [sim.rs](../src/sim.rs) Bevy schedules systems over one immutable world snapshot. Each writes to a different resource.

1. Bot decisions, visibility, trait resolution, contacts and flight of existing projectiles can run together. Bot routing uses a derived grid and records the current route and retry deadline. Large groups split read-only per-actor work across Rayon workers. Ordered collection keeps worker completion order out of state.
2. Command validation depends on the bot decisions. It ignores commands for unknown actors, computes bot commands locally and suppresses invalid actions. Movement, attacks and purchase requests can then run together.
3. One commit system reads the buffers. It uses captured traits for the whole tick, combines contact and movement changes, resolves claims, applies hits, then advances the mode, trait layers and script hooks. Scripts see the same post-mode snapshot. Each stage has an explicit position in this order.

Bevy entity allocation, render order, thread IDs, elapsed wall time and the order of UDP arrivals do not enter the serialized simulation. Stable IDs identify actors and ordered maps store causal dictionaries. The single-threaded executor also disables per-actor parallel splits. The simulation library denies floating point arithmetic through Clippy.

### Geometry and articulated contacts

The block list is shared between unchanged snapshots. A read-only bounding volume hierarchy rejects distant geometry for movement, sight, grip and body contact tests. Its traversal order is irrelevant to extrema and boolean predicates. The ragdoll solver sorts its candidates by their geometry and accumulates impulses from the previous body poses before solving the bodies independently. The tree is derived and stays outside serialized data. Editing geometry detaches the block list and invalidates the tree.

### Simultaneous actions

- Two lethal hits can trade. Contacts use the previous poses and the previous tick's windups. A group's total pressure determines whether a passive guard breaks. Damage and impulses accumulate by victim. Healing clears the oldest matching injury records first.
- Conflicting ordinary pickups fail together. Multiple claims involving the same fighter cannot form a chain of grabs. Objective and powerup claims use distance and a seeded tiebreaker. A contested last companion slot is resolved before charging players.
- An Infection conversion cannot cascade through a second elimination in the same batch. Simultaneous respawns use a seeded order for the reservations they need to make.
- Script effects and memory writes are staged per module. A fault cancels that module's batch across all actors. Faults are causal state, so rollback can erase a speculative failure.

There is no general guarantee that every operation commutes. Purchase quotes use the previous state and are checked again after combat, mode transitions follow purchases, and exclusive placements require a winner. These are explicit gameplay decisions. Most lotteries use `rng(seed, tick, id, purpose)`. The wave planner uses a private stream for one wave. Neither shares a mutable global RNG with another system.

## Timeline layout

`.ltln` files contain an eight-byte versioned magic value, a BLAKE3 payload digest and a MessagePack recording. The format and simulation version must both match. Saves use a temporary file and a rename in the destination folder. The recording contains the following data.

- Resolved rules, compiled script programs and static arena or chapter data, stored once per record. This includes collision, actor templates, attack timing, objective sites and portable visual asset keys.
- The initial state and a checkpoint every 240 ticks. Each holds dynamic state and the expected hash of the expanded world, including the shared data.
- Changes to human command frames, the endpoint and its hash. AI decisions are regenerated. No render assets, wall clock, peer addresses or device settings are required for verification.

A controller change is recorded at the boundary before that tick’s next command. A handoff mask names human-controlled seats, independent of the current machine addresses. More than one change at the same tick is replayed in lobby order. In a story the first assignment to an unused party ID creates a teammate from the leader’s race and facing at a deterministic nearby spawn. Existing characters keep their inventory and wounds. The controller changes, cached bot route and shop readiness are reflected in the checkpoint hash. Seeking, verifying a save and computing a confirmed network prefix all use the same handler. Branching trims future changes.

Display names and the event index are annotations outside the simulation hash. The commit system publishes one marker for each eventful tick. A match ending takes priority over a simultaneous elimination. Branching, correcting a prediction and saving a confirmed prefix also trim the index to the retained history. Recordings without these optional annotations show generic names and an unmarked timeline.

A seek restores the closest usable checkpoint or advances the current state, then replays at most 239 frames. Seeking alone preserves future history. Stepping with new input after seeking truncates the future and creates a branch. During networking, extra in-memory anchors every four ticks cover the 96-tick rollback window. Saving a confirmed prefix discards predicted inputs and recomputes the endpoint hash.

`inspect` checks the file digest, relevant checkpoint and final hash. `verify` starts at zero, independently simulates every command and compares all checkpoints and the end on both executors. The file digest detects accidental damage. It is not a signature. Use trusted recordings and mods.

## Regression checks

Run [tools/check-determinism.sh](../tools/check-determinism.sh) with stock assets installed. It exercises installed content tests, records all mode families and verifies them with a release build. It independently records a scripted map variant with different worker counts and build profiles, compares the complete files and verifies a branch. Set `LICHENTHROPE_CHECK_TICKS=12000` for longer mode runs. A match may finish earlier.

### Cross-architecture check

[tools/check-arm64.sh](../tools/check-arm64.sh) builds a native Linux simulation and a statically linked ARM64 simulation. It runs each with different worker counts and BLAKE3 backends. Each executable independently imports the same Steam level and records the same Capture the Flag and modded Survival scenarios. The script checks the entire files for byte equality and verifies the recordings on the opposite architecture with both simulation executors.

Install the Rust target with `rustup target add aarch64-unknown-linux-musl` and make `qemu-aarch64` available. Alternatively set `QEMU_AARCH64` to the emulator path. Run `tools/check-arm64.sh` from the project root. The first run tested native x86-64 and ARM64 under QEMU on one Linux machine. Real ARM hardware, other operating systems and long-running public matches remain unverified.

### Compatibility

Simulation version 3 adds articulated contacts, patrol and story state, water, new script instructions, progression and package settings. Recording format 2 uses the LICHENT2 header. It rejects old development recordings. The UDP gameplay protocol is version 7. Use matching builds to create and replay timelines. When changing the numerical contract, RNG purpose, ordering, bot decisions, script semantics or mode rules, update the simulation version. Change the format version for incompatible serialization changes. Recheck the UDP protocol version when changing packet fields.
