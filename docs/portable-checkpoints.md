# A portable checkpoint for Lichenthrope

**Design proposal for the game client.** The goal is to let someone on Windows join a match hosted on Linux at minute 40, restore a recent tick and play the next second exactly as the host does. The same checkpoint should work for watching the match, resuming a save and taking over a replay.

## What happens today

An [input recording](../overgrowth/src/chronicle/tape.rs) carries match setup, commands and optional checksums. The [local index](../overgrowth/src/chronicle/checkpoint/cache.rs) accelerates seeking. Its key depends on the installation, executable and recording. Replacing a binary can invalidate that index. A compatible recording still plays by executing its commands.

A late arrival can reuse a matching command prefix and a compatible local checkpoint. A new installation usually has neither. The host streams confirmed commands while the guest catches up. Initial load and catch-up can be long, and a guest that cannot simulate faster than real time may never close the gap.

A three-client Red Shards test in the development checkout (`overgrowth/lobby_timeline.py`) illustrates the tradeoff. Two seats joined Survival from one split-screen client at tick 2,399. The host's manual save at tick 2,561 had a 16,024-byte command file and a 370,770-byte local index with two checkpoints. The newer checkpoint at tick 2,400 would leave only 161 ticks to simulate. This was a short Linux test. A portable snapshot would have its own encoding and size.

Several parts of the native cache are useful foundations. The [script visitor](../overgrowth/src/chronicle/checkpoint/vm.rs) assigns graph IDs to objects to handle aliases and cycles. The [scene visitor](../overgrowth/src/chronicle/checkpoint/scene.rs) knows the fields of the current executable. It uses offsets, element strides and some native regions. Changing just the cache key would leave those layout assumptions in place.

## Where Linux and Windows agree

A [body observation](../overgrowth/game/src/main/engine/observe.rs) uses the same 21 words on both targets. Three identify the physics world, body and activation state. The other 18 contain position, a 3×3 rotation basis, linear velocity and angular velocity. The solver stores angular velocity. Momentum also depends on inertia. Resuming contact needs more than the pose and speeds. The [physics checkpoint](../overgrowth/src/physics_checkpoint.rs) also preserves constraints, accumulated impulses and solver order.

A Linux x86-64 release recorded a 3,000-tick fight on `fight_test` with seed 157, two workers and six ticks per batch. A Windows x86-64 release under Wine on the same CPU replayed that input with four workers and eleven ticks per batch. Every tick checksum matched. So did all 270,840 body observations, compared as bits, including 228,001 with nonzero angular velocity. Each build created its own index with a test interval of 300 ticks. Seeking to tick 1,812 restored 1,800 on each and reproduced the rest. The normal interval is 1,200 ticks at 120 Hz.

Each of the ten pairs of decoded checkpoints had identical external pages. The remaining unequal bytes in this fight belonged to screen tints and the rendered rig’s previous root transform, time and scalar speed. The [rig speed](../overgrowth/game/src/objects/riggedobject.rs) uses time between drawings. It is separate from the body's simulation velocity. An AI lifetime marker that previously came from the performance counter now comes from a deterministic actor draw.

In a live Survival test, a Linux host and a Windows guest under Wine recorded identical 2,440-tick command streams despite simulated jitter. All 22 heartbeat checks matched, as did playback of the host save and the full match. In a separate three-client test the Windows guest joined with two seats at tick 1,559. All three histories matched, including the join.

These tests used one CPU and locally built caches. They do not establish native Windows or different-CPU equivalence for every map and mod. The current [field table](../overgrowth/src/chronicle/checkpoint/views.def) describes local implementation details. Some sections depend on the local script runtime and object layout. Accepting that file from another player would skip a necessary validation boundary. A portable checkpoint needs explicit data types and must reconstruct local references.

## Proposed contract

Keep one timeline per match. Add an optional, independently verifiable checkpoint index alongside its commands. Every checkpoint describes the instant **after tick T has committed and before T + 1 starts**. Capture only a confirmed tick. During prediction the host can pin the latest confirmed state or build it from the last confirmed snapshot. A speculative frame must never become a join point.

Use a versioned directory of typed sections. Each entry records the provider, schema version, byte length, content digest and whether it can affect the next tick. Use fixed-width little-endian values, explicit lengths, stable enum tags and sorted keys. Preserve simulation floats exactly as their IEEE bits, including signed zero. Reject impossible values at the field boundary. Keep integer units where the simulation already uses them. A JSON diagnostic export can be helpful, but avoid a decimal round trip during restore.

| Section | What must survive | What the new machine builds |
| --- | --- | --- |
| Identity | Rules revision, ordered mod and gameplay resource hashes, map variant edits, generation inputs, command prefix digest and tick | Validated mounts, immutable geometry and non-gameplay assets |
| Entities | Stable ID and generation, parent links, component values, removals, next IDs, allocator ordering where observable | Bevy entities, native handles and a new ID lookup |
| Physics | Body pose and velocities, shape and scale, sleep and activation, constraints, joint motors, cached contact impulses, contact lifetimes, solver and island ordering where observable | Collision shapes, acceleration structures and lookup tables whose reconstruction passes continuation tests |
| Fighters | Bones and transition clocks, ragdoll blend, strikes in flight, weapon hand and belt slots, grabs and paired actions, damage and recovery | Skinned meshes, local animation caches, graphics buffers and effects |
| AI and map | Awareness, assignment, target and route, pending path requests, navigation changes, decision timers, spawn queues and RNG stream positions | Immutable nav data and worker jobs with a specified commit tick |
| Rules | Team and seat history, control changes, delayed inputs, ordered events, director spend, reward receipts, wallet balances and split remainders, pending levels and visible offers | Local input bindings and UI for the current viewer |
| Scripts and mods | Named typed globals, objects and aliases, provider data, event subscriptions and scheduled callbacks | A fresh local VM, registered host bindings and object handles |

A revision promises the same simulation behavior on specific platforms. A portable layout alone cannot promise that a later combat patch will give identical results. Keep compatibility for changed schemas separate from compatibility for changed gameplay. Require the same rules and simulation assets for live joins.

## Worked example

At tick 288,000 a bot lies dead, a spear is moving after a throw, and a level-up hand is visible. A guest requests the match at tick 288,360. Suppose the host still has that checkpoint. The guest loads the base variant once, applies its changes, restores the bot as a corpse and restores the spear's position, velocities, last owner, held state and exact expiry tick. The hand retains its rolled cards, recipient and ticket. Queued levels stay unrolled.

The guest then runs commands 288,001 through 288,360 and the trailing commands received during loading. At 120 Hz the original gap is three seconds of simulation. It must skip one-time initialization rewards, avoid playing the earlier death sound and avoid charging the earlier purchase twice. A verified join command assigns the new seats on a future confirmed boundary. Before that tick the newcomer is an observer.

## Storage and transfer

1. Identify the base variant by the gameplay bytes used to create it. A generated map additionally needs a versioned generator, seed, options and a digest of its result. Keep modified objects and tombstones. If the generator is not reproducible, include semantic placements or fall back to the timeline.
2. Group components by type and stable ID ranges, then store only changed pages. Reuse unchanged page digests across checkpoints. A checkpoint directory points to the pages it needs directly. No per-object history lookup or unbounded chain of deltas is needed. Changes to one crate should not rewrite every tree.
3. Pin the directory and its pages while a guest receives them. Send missing pages and a continuously buffered command tail. Retain the command prefix for full replay. A guest may fetch it in the background. Do not label a recording complete until its prefix and final digest verify.
4. Bound decompressed bytes, counts, nesting, graph depth, reference targets and per-mod allocations before constructing a staged world. Reject duplicate IDs, dangling references, unknown required providers and unexpected files. Never accept native memory, bytecode, file paths, executable callbacks or local credentials as state.
5. Resolve references after allocating all objects. Restore the RNG and pending queues without running normal spawn actions. Compute the canonical state digest, then verify again after advancing to a common tick. Compare section digests on failure. A digest detects inconsistencies, it cannot prove a host is honest.
6. Complete the handoff only after verification. On failure discard the staged world and try a compatible earlier point or replay commands. Keep the existing session running. Tell the user what failed, how far behind they are and whether the fallback is catching up.

## Which point should a guest use?

Offer the matching local checkpoint, recent portable checkpoints and the command stream from the beginning. Choose the earliest expected time to live play. A slightly older checkpoint whose pages are already present can beat a newer one that needs a large download.

For each candidate, estimate how long it will take to transfer missing data and restore, allowing for overlap with loading the map. Add the ticks the host will advance during that time to the initial backlog. Divide this backlog by the guest's measured catch-up rate **minus** the host's live tick rate. Add the result to the transfer and restore time. Re-evaluate as download and simulation rates become known.

For example, a guest running 360 ticks per second against a 120 Hz host closes a gap of 600 ticks in 2.5 seconds. At 120 ticks per second they never close it. Offer a more recent point or a host-approved catch-up pause in that case. Cap retries so that a slow guest can never hold the lobby indefinitely.

## Script support

Use reflection by default for plain AngelScript values, strings, arrays, dictionaries and graphs, including shared handles. Identify schemas by qualified type, field tag and version. Preserve iteration order where scripts observe it. Export a native handle as a stable reference through a registered codec. Permit checkpoints only between calls, after end-of-tick events and script cleanup. A suspended coroutine must have a documented resumable state or veto that checkpoint.

Let a mod register a provider with four operations. Capture its logical data at a tick, validate it without side effects, restore it against a resolver and contribute its state to the digest. Require explicit opt-in to exclude a cosmetic or immutable value. Unrecognized state disables portable checkpoints for that session with a reason naming the mod and type. A normal command recording can still work if the mod itself replays deterministically. Unrecorded wall-clock or external input also needs fixing for that fallback to work.

## Rollout and decisions

Start with a shadow export and an offline continuation test. Restore into a fresh process, compare the first differing section, then run several thousand recorded ticks. Exercise a throw in contact, a dead ally with loose weapons, a shop purchase during combat, a pending wave, mod-generated terrain and a late join. Repeat Linux to Windows and Windows to Linux with one and several simulation workers. Include interrupted downloads, a branch, a corrupt page and missing mods. Measure capture stalls, compressed bytes and time to first live input.

Only then use the format for joins. Keep the private index for rapid local rollback until the portable reader matches its latency. Try a five-second portable checkpoint interval for live games. At 120 Hz that leaves up to 599 historical ticks before transfer delay. Choose the final interval from measured join latency and frame-time impact.

Two useful choices for the first release are how to handle a guest whose catch-up rate is too low, and whether to support saves across gameplay revisions. My starting policy would offer a host-approved pause after a stalled catch-up and require matching rules for shared play. Explicit offline save migrations can follow once continuation tests can distinguish a layout change from a gameplay change.
