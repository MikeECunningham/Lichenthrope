# Lichenthrope game client

The default Cargo member builds `lichenthrope-client`. The [host crate](src/main.rs) runs the Bevy application. The [game crate](game/README.md) implements engine methods, content and gameplay systems. They share a process, an active scene and the existing script interface. The original executable is used by optional reference tests.

## Runtime ownership

| Area | Entry points |
| --- | --- |
| Game clock | [Main frame](src/frame.rs), [fixed schedule](src/engine/ticks.rs), [engine dispatch](game/src/main/steps.rs), [clocks](game/src/internal/timer.rs) |
| Scene | [Scene update](game/src/main/scenegraph/tick.rs), [job services](game/src/job.rs), [level and collision events](game/src/game/level.rs), [campaign dispatch](game/src/game/scriptablecampaign/lifecycle.rs), [translated scene graph](game/src/main/scenegraph.rs) |
| Actors | [Input](game/src/user_input/input.rs), [avatar assignments](game/src/game/avatar_control_manager.rs), [movement and IK](src/movement.rs), [strides](game/src/traversal/stride.rs), [jumps and rolls](game/src/traversal.rs), [inventory](src/inventory.rs) |
| Animation | [Clips](game/src/blend/clip_file.rs), [playback](game/src/blend/sampling.rs), [root motion](game/src/graphics/animationclient/layers.rs), [synchronization](game/src/pose.rs), [retargeting](game/src/blend/retarget.rs), [rig](game/src/rig.rs) |
| Physics | [Contacts](src/contacts.rs), [slide and sweep callbacks](game/src/physics/bulletcollision/solve.rs), [landings](game/src/traversal/flight.rs), [rigid bodies](src/body.rs), [ragdolls](game/src/ragdoll.rs), [Bullet inventory](BULLET-STATUS.md) |
| AI | [Navigation](src/navigation.rs), [Detour search](src/navigation_detour.rs), [sight](game/src/physics/bulletworld/sight.rs), [observations](src/engine/perception.rs), [tactics](game/src/tactics.rs), [simultaneous gear claims](game/src/main/scenegraph/scavenge.rs) |
| Content | [Script execution](src/script_vm/mod.rs), [script bindings](game/src/scripting/angelscript/), [source compatibility](src/scripts.rs), [session mods](game/src/online/session_mods.rs) |
| Presentation | [Graphics](game/src/graphics/graphics.rs), [Vulkan](game/src/graphics/vulkan/), [camera](src/camera.rs), [temporal history](game/src/graphics/temporal.rs), [music](src/soundtrack.rs) |
| Multiplayer | [Command peers](src/chronicle/link.rs), [lobby services](game/src/online/lobby.rs), [ordinary transport](transport/src/session.rs), [persistent slots](game/src/roster/slots.rs) |
| Matches | [Rulesets](game/src/online/lobby_variants.rs), [trait resolution](game/src/online/pvp_rules/runtime.rs), [spawn search](game/src/spawn.rs), [objectives](game/src/objectives.rs), [progression](game/src/online/friendly_progression.rs) |

## Fixed simulation

The engine schedules a 120 Hz tick. The main thread owns graphics and the mutable scene. Bevy processes input, captures actor observations, runs the scene and scripts, retires deletions, observes the resulting world and commits it. The [fixed schedule](src/engine/ticks.rs) runs on the scene thread. It reuses a thread-bound [work list](game/src/main/scenegraph/tick.rs) and Bevy resources for [actor observations](game/src/main/perception.rs), [sight reports](game/src/main/reports.rs) and [injuries](game/src/combat/injuries.rs). Scripts can still remove an actor mid-update, so an actor ID must resolve again after a callback.

The [range scheduler](src/jobs.rs) partitions animation and physics jobs across Bevy workers and joins each submission before the next phase reads the results. [Local recording](src/chronicle/reduce/recording.rs) hands off a completed sample. [Scenery checks](src/chronicle/scenery.rs) reuse clean subtrees and divide large dirty spans among the submitting thread and up to three helpers on the same compute pool. The final merge follows the tree order.

At level entry the engine resolves queued character resets, initial contacts and attached props before the first playable frame. This uses neutral controls and an independent random stream. The level starts at tick zero even when paused.

Actor decisions read captured posture and motion where a previous actor’s update could otherwise change what a later actor observes. [Random streams](game/src/random/draws.rs) separate actor, phase and tick. Contested pickups are selected from all eligible claims. Collision and script events that depend on prior events retain an explicit order. The game does not reduce every callback to a commutative operation. A script can invalidate other entities before the end of a tick.

The [language crate](language/README.md) owns both the AngelScript 2.32 compiler and the [interpreter](src/script_vm/mod.rs). They share type descriptors, opcodes and [numeric literal parsing](language/src/literal.rs). The compiler builds and relocates bytecode, resolves types and overloads, registers host objects and reads and writes module archives. The compiler and bytecode engine share [hardware arithmetic and explicit conversions](language/src/scalar.rs). Exceptional NaNs still use the bitwise reference for stable payloads. The [collector](src/script_vm/gc.rs) orders finalizers by registration sequence. The [checkpoint visitor](src/chronicle/checkpoint/vm.rs) preserves object identities, cycles and finalizer order across restores. Gameplay, campaign, menu and mod scripts still execute. [The native-call adapter](src/script_vm/sysv/dispatch.rs) prepares arguments, dispatches host bindings and handles return values on Linux x86-64. The VM checks use the original interpreter as an independent reference.

The [math boundary](game/src/math/precision.rs) selects pinned routines at simulation call sites. Presentation callbacks on a worker use native math. A script still observes the same numeric types, overloads and casts. Rounding can differ from the previous software implementation. Actor and contact streams are scoped to their own game operations. The executable no longer redirects random or math calls made inside third-party libraries.

## Build boundary

[Cargo](Cargo.toml) builds the game, VM, physics, storage, platform, interface and transport crates. [The Rust build script](build.rs) locates the runtime scripts and assets, generates the checkpoint bindings and configures the simulation math boundary. Optional NRD declarations are [generated in Rust](game/build/nrd.rs). The opt-in [DLSS build](game/build/dlss.rs) reads parameter names from an independently installed SDK. Staging disables DLSS and rejects a development binary supplied as a verifier. The [staging tool](package/src/main.rs) can prepare either a relocatable game folder or a Rust workspace with approved runtime overrides.

The game, physics and script libraries call each other through Rust modules. The C++ layout fixtures and reference headers belong to the comparison harness. It enables selected foreign entry points with `lich_reference_abi` or a separate physics build without the `game` feature. The standalone source package omits those fixtures.

The Linux executable uses ALSA and udev. Some Cargo dependencies compile C, C++ or assembly. The Vulkan renderer links glslang through Cargo on Linux and Windows. Optional graphics SDKs and system drivers have their own native dependencies.

Use `cargo run --locked -p lichenthrope-stage -- --languages` in either workspace to measure the exported source. The development checkout also has `python3 -B overgrowth/port_inventory.py --languages` to inspect the reference inventory and dynamic imports after a release build.

Some internal records retain original Linux x86-64 sizes, alignment, dispatch order and pointer-sensitive storage. Constructors, destructors and method implementations live in Rust. Keep a stable key across a loader or script callback and reacquire any borrowed pointer afterwards. Validate changes with live simulation, checkpoint restoration and layout tests.

The client no longer reserves the shared 150 MiB stack arena at startup. Short-lived transforms, draw lists and decoder scratch space belong to their users. [The old stack and bitmap](src/arena_memory.rs), [block pool](src/block_pool.rs) and [wall-clock interpolation](src/time_interpolator.rs) remain available to comparison tests. The live renderer interpolates from the simulation clock.

The [asset reader](game/src/asset/assetmanagerthreadhandler.rs) uses Bevy’s I/O pool. It reads an owned path and [indexes the preload manifest](game/src/xml/parsers/levelassetspreloadparser.rs) by level. A level load merges its own list with the global list in file order so repeated paths and asset ID assignment stay stable. Mod reloads replace the pending read. Callbacks can finish using the previous snapshot.

## Settings, input, caches and sound

[Settings](game/src/internal/config.rs) parse defaults, shadowed values, presets and saved configuration files. The original stream and public setting maps remain accessible to the original menu scripts. With `--history`, the config comparison produced 1,563 byte-identical outputs using 509 existing configurations plus synthetic cases. [Keyboard commands](src/commands.rs) parse key chords and process the most specific matching group in label order. [The file readers](src/file_hash.rs) compute the original cache sum, file digest and command hashes. An odd trailing byte is deliberately absent from the old 16-bit sum. Large files stream through a fixed-size buffer.

[Device input](game/src/user_input/devices.rs) updates keyboard presses, repeat delay, menu ownership, controller stick thresholds, mouse clicks and the three press histories. The [platform crate](platform/src/lib.rs) supplies winit events, gilrs controller input and cursor capture while preserving the scancode names in existing configs. The event comparison matched 8,192 generated steps, including counter wrap and menu suppression. Invalid device buttons are ignored, and a long stall can consume at most one queue's worth of key repeats.

[Audio filters](src/audio.rs) handle PCM segments, crossfades and the delayed limiter. [Soundtrack processing](src/soundtrack.rs) handles each layer's gain ramp, mixing, the master fader and conversion to 16-bit samples. The two original fades advance in different units. The optional limiter truncates gain before multiplication, as in the original. Its hold counter starts at zero instead of reading uninitialized memory before the first peak. The original and host-math versions matched on 2,408,277 fields. Portable trigonometry changed nine values by one sample unit.

The mixer receives [owned commands](game/src/sound/threaded_sound_wrapper/queue.rs) and publishes [playback and device snapshots](game/src/sound/threaded_sound_wrapper/bridge.rs). The decoder stays on the playback thread.

## Render pipeline

The [Bevy render app](src/frame/renderer.rs) extracts one view entity per screen. [Mesh extraction](src/frame/geometry.rs) applies additions, movement and retirement to a persistent geometry resource. Queueing and culling operate on owned data. The render graph submits ordered views and presents once. The renderer has exclusive access to the graphics context until it hands the runtime back to the app. The OpenGL and Vulkan backends handle draw calls, post-processing, ray tracing and vendor features. There is no extra wgpu swapchain or second scene copy.

[Particle entities](game/src/graphics/particles/cloud.rs) live in a Bevy world owned by their scene. Workers integrate independent motion and project sprites, then the owner applies contacts and script effects in a stable order. A particle’s video uses the [Rust Ogg and Theora reader](game/src/asset/asset/animationeffect/playback.rs). Only a visible frame needs decoded pixels.

[Mesh culling](game/src/main/scenegraph/meshes/visibility.rs) tests groups of bounds on the compute pool. [Vulkan pipeline creation](game/src/graphics/vulkan/vk_draw/bake.rs) uses low-priority Bevy background tasks in menus and scoped compute jobs during level loads. The render thread waits for every active driver call before freeing shader modules, including after a worker panic.

The [sampler cache](game/src/graphics/textures/sampler.rs) owns the context’s sampler names and compares all nine state fields. Scene bias applies only to mipmapped file textures. The [OpenGL buffer registry](game/src/graphics/resources/buffers.rs) tracks live buffer names per context. [Vertex layouts](game/src/graphics/vertex_layout.rs) pair each attribute with its source. Uniform uploads respect the driver’s reflected offsets, block size and alignment. A [driver error](game/src/graphics/driver_debug.rs) during a bind or upload records the buffer, its intended use and the Rust call site, even on a Windows build without symbols.

Each view owns its camera and temporal history. Seeking, changing target and changing the viewport invalidate the affected history. [Clustered lighting](game/src/main/scenegraph/lighting.rs) builds flat lists for the active view. [Probe updates](game/src/graphics/raytrace/probes.rs) submit immutable jobs and discard results that lost a race with an edit. [Terrain weights](game/src/images/colour.rs) use a precomputed palette and independent pixel batches. [CPU texture reads](game/src/images/texture_data/readback.rs) reproduce the legacy DXT palette and alpha rounding while GPU uploads retain the compressed image.

The Vulkan backend runs [FSR 3.1.4](game/src/graphics/vulkan/vk_ffx.rs), [NRD](game/src/graphics/vulkan/vk_nrd.rs) and optional [DLSS](game/src/graphics/vulkan/vk_ngx.rs) on the graphics device. For OpenGL, the optional SDK uses textures shared with Vulkan for Super Resolution and DLAA. The [NGX bindings](game/src/graphics/vulkan/vk_ngx/ngx/mod.rs) live in this repository. See the [validation notes](VALIDATION.md) for an outstanding SDK diagnostic with Ray Reconstruction. The legacy VR backend is disabled.

For a diagnostic build, set `LICH_CHECK_CULLING=1` to compare incremental extraction against full scene extraction. For fixed tick phase times set `LICH_TRACE_TICK_TIME=1`. Neither trace is required in normal play. Frame pacing measures from the start of the last frame and keeps pumping controls and simulation between draws.

The [OpenGL window](platform/src/context.rs) prefers an opaque visual. The GUI blends into the game frame. Its alpha values must never expose the desktop behind the window.

The [mixer](game/src/sound/mixer.rs) advances playback from the CPAL device callback. If device discovery fails, including a failed Windows endpoint query, the game keeps running. Only a client without an active output stream advances sounds from elapsed time. A recoverable buffer underrun leaves the device clock in charge. Linux starts with a 1,024-frame period where supported. Three underruns within three seconds trigger a larger period, up to 4,096 frames. The audio worker stops the old callback before starting its replacement and keeps the queued music and effects.

Vorbis streams use Lewton. A detached camera owns its listener and suppresses wind from the previous pawn. The simulation and presentation use separate timing and random streams.

## Geometry and effects

[Vector and rotation routines](src/engine_math.rs), [matrices](game/src/math/matrix.rs) and [geometric queries](src/geometry_queries.rs) share the engine's original memory layouts. [Mesh processing](game/src/mesh.rs) computes bounds, normals, tangents, edge measures, ray hits and depth ordering. Area-weighted normals are accumulated before normalization. Tangent contributions now reach shared vertices in face order.

[Atlas allocation and display math](src/presentation.rs) implement the native graphics interfaces for atlas nodes, byte colours, the colour wheel, GL state and renderer identifiers. The comparison exercises the same C++ callers against the original objects and Rust exports, with an optional sanitizer run. It covers 13,824 atlas requests, 65,536 colour cases and 4,096 Vulkan names. The Rust renderer dispatches graphics calls through the OpenGL and Vulkan driver interfaces.

[Heightmaps](game/src/graphics/heightmap.rs) read and write v1 caches. Truncated or stale caches fall back to image decoding. [Terrain](game/src/terrain.rs) reconstructs the grid, selects material coordinates, discards doubled triangles and partitions the terrain into interior and fading edge patches. The engine still supplies its mod search paths, PNG decoder, simplifier, texture handles and GPU buffers.

[Item motion](game/src/item_motion.rs) handles free flight, collision sweeps, rebound, attachments, glints and remote interpolation. [Particles](game/src/graphics/particles/model.rs) compute motion, hits, billboard orientation, ribbons and decal geometry. [Surface motion](game/src/graphics/modelsurfacewalker.rs) resolves adjacency across seams and crosses deformed triangles. [Surface effects](game/src/blood.rs) compute trail placement and emissions. The original engine performs the scene queries, sound calls, script callbacks, and GPU submissions.

[Terrain detail](game/src/detail.rs) handles image samples, placement, patch culling and batch geometry for raster and ray-traced views. [Temporal history](game/src/graphics/temporal.rs) selects the current and previous camera states, resets invalid history and configures TAA, DLSS and FSR requests. The 12,000-scene test compares recorded backend calls. It uses simulated GPU capabilities. Use the live driver checks in `render.py` for GPU support and the image comparisons.

## Character animation

[The skeleton importer](game/src/asset/asset/skeletonasset/decoder.rs) reads PHXBN rigs, reorders skin weights and derives bone matrices from joints. Tests compare versions 5 through 11, including 28 files in the installed game data. Two legacy basic rigs fail on both readers.

[Quaternion math](src/quaternions.rs) preserves the engine’s distinct multiplication, normalization and Euler conversion paths. The Rust implementation preserves the original class layout, constructors and calling conventions. Run `python3 -B overgrowth/quaternion_check.py` to compare the compiled adapters against the original math source. All 45 exported symbols matched here. In 647,168 scalar comparisons, native trigonometry had no numerical differences. Portable trigonometry changed 2,722 values by at most 4.77 × 10⁻⁷. Rotating by an invalid all-zero quaternion yielded NaNs on both paths, with 18 NaN sign differences.

The [clip reader and writer](game/src/blend/clip_file.rs) read .anm versions 0 through 11, recover movement from legacy clips, cache inverse transforms and IK membership, and write version 11. [Retargeting](game/src/blend/retarget.rs) fits clips to each skeleton and mirrors poses, IK paths, equipment and joint weights.

The [physical rig](game/src/rig.rs) assembles shapes and joints, redistributes limb mass and filters self-collisions. [IK](game/src/rig/ik.rs) samples these bodies and applies limb corrections. The [pose update](game/src/ragdoll/transition.rs) rechecks the character’s state before committing a sampled frame, preserving a new ragdoll’s first impulse. [Display transforms](game/src/rig/draw.rs) capture attachments after the display script and before bone inflation. [Sparse morphs](game/src/rig/morph.rs) combine body and texture offsets and copy the resulting positions to fur seams.

Run `python3 -B overgrowth/retarget.py` without a display. The 512 seeded retargeting samples matched the original C++ routine byte for byte across 19,968 comparisons. Add `--animations "/path/to/Overgrowth/Data/Animations"` to compare trusted installed clips with the original reader. The test also compares both writers on the same keyframes.

On this installation the readers processed 687 clips, 6,676 frames and 709,676 transforms. Portable trigonometry produced 200 motion or pose fields with different bytes and a maximum absolute error of 1.19209 × 10⁻⁷. Using `--native-math` to isolate the platform math library eliminated those differences. The writers matched byte for byte for all clips.

The game crate owns asset references and model buffers. The game crate retains the original script bindings and engine layouts. AngelScript supplies the state machines and content-specific behavior.

## Bullet 2.89

The [live physics module](src/physics.rs) is also the entry point for the standalone comparison. It targets the scalar, single-precision configuration in this checkout. The link check pins the reference ABI and removes BulletDynamics, BulletCollision and LinearMath from the client. The original libraries remain available as controls. Upstream copyright and license terms are in [BULLET-LICENSE.txt](BULLET-LICENSE.txt).

| Stage | What Rust computes |
| --- | --- |
| Frame | [Substeps, interpolation, sleep and continuous motion](src/bullet_world.rs), [body dynamics and gyroscopic terms](src/dynamics.rs) |
| Candidate pairs | [Dynamic bounding trees, stage changes and ray traversal](src/dbvt.rs), [tree rebuilding](src/dbvt_rebuild.rs), [hashed pair storage and removal rules](src/pair_cache.rs), [dispatch and parallel contact ordering](src/dispatcher.rs) |
| Shape queries | [Support points and bounds](src/shapes.rs), [compound bodies and their contact caches](src/compound.rs), [hull sampling and mesh moments](src/hulls.rs), [plane intersections and hull triangulation](src/geometry.rs), [convex hull construction and shrinking](src/hull_computer.rs), [terrain cells and ray traversal](src/heightfield.rs), [signed distance fields](src/sdf.rs), [mesh buffers and triangle hierarchies](src/mesh_bvh.rs), [internal mesh edges](src/edges.rs) |
| World queries | [Ray and sweep routing, scaled mesh queries and callback contact transforms](src/world_query.rs), [sweeps and time of impact](src/casts.rs) |
| Contacts | [Convex distance search](src/gjk.rs), [penetration depth](src/epa.rs), [convex pair handling and contact perturbation](src/convex_pair.rs), [polyhedron bounds](src/polyhedron.rs), [penetration sampling](src/minkowski.rs), [separating axes and polyhedral clipping](src/clipping.rs), [box, sphere and triangle pairs](src/simple_pairs.rs), [shape contacts, simplex and persistent contact caches](src/manifold.rs) |
| Dynamic meshes | [GImpact shape inertia and triangle enumeration](src/gimpact_shape.rs), [full-precision and quantized trees](src/gimpact_bvh.rs), [triangle clipping](src/gimpact_triangle.rs) and [mesh collision dispatch](src/gimpact.rs) |
| Constraints | [Island grouping and solver order](src/islands.rs), [hinge, point and six-axis joints](src/joints.rs), [cone-twist joints and motors](src/cone_twist.rs), [sequential impulses, warm starting, friction and restitution](src/impulse.rs), [constraint batches](src/impulse_batches.rs), [parallel phase scheduling](src/impulse_mt.rs) |
| Game handoff | [World update, contact effects and one-sided terrain](src/contacts.rs), [ragdoll forces](game/src/ragdoll.rs), [joint frames and limits](src/contacts_joints.rs), [display transforms](src/body.rs) |

Overgrowth passes a time interval of 1, a substep limit of 1 and the actual game timestep as the fixed interval. Bullet removes the full number of requested steps from its accumulator before applying the limit. The port keeps that behavior, including synchronization on frames with no physics step. CCD predicts contacts before solving, then integrates rotation and translation again up to the first hit. Collision effects run on the game thread after workers join and before temporary constraints are removed.

[Collision hull construction](src/game_shapes.rs) copies the vertices in input order and computes the bounds once. Packed mesh vertices use a 12-byte stride. Sampled Bullet vectors use a 16-byte stride. Only the first three coordinates count.

On large scenes the [collision world](src/collision_world.rs) checks the leading run of sleeping static bodies at the start of a step. These bodies stay in the broadphase. The step can skip redundant kinematic, bounds and island work until the first body that needs an update. This check is independent of any replay declaration. A newly sleeping [tree leaf](src/dbvt.rs) can move to the fixed tree with its existing allocation, using the same bounds and insertion order as a fresh leaf.

### Determinism boundary

The input to a physics step includes the body and constraint creation order, transforms, contact caches, callbacks, forces and timestep. With these held fixed, the following rules keep the step reproducible on the tested x86-64 Linux build.

- [Scalar math](src/scalar.rs) uses a pinned Rust `libm` for transcendental operations. The reference harness uses the same functions. On x86-64 the release uses single and double precision with contraction disabled. [Simulation workers](game/src/job/pool.rs) reset rounding and denormal handling at job boundaries. [Command Link](src/portable/contract.rs) checks arithmetic against [integer calculations](src/portable/check.rs) before connecting, including values around rounding boundaries and subnormals. The handshake also compares a sample of math results between computers.
- The [software verification build](verification/README.md) can replay the same tape with integer arithmetic substituted for optimized floating-point instructions in the client, engine, language, physics and math crates. It is slower, especially when generating terrain or navigation data. Foreign libraries and graphics drivers are outside this check. Matching traces provide evidence for the scenarios exercised. A platform or compiler change still requires replay testing.
- The level world uses the same island algorithm with one worker or many. Turning off `physics_jobs` runs those jobs inline. Explicitly serial worlds keep the original serial algorithm. Independent contacts and islands run in parallel, with results ordered by pair index and island order. Partial sums use fixed input ranges. The optional shuffled solver resets its pseudorandom seed for each independent group so pool checkout history cannot affect a solve.
- A continuous collision sweep can read another body’s transform. The [stepper](src/bullet_world.rs) processes through the last possible sweep in body order, then parallelizes the remaining integrations. Time-of-impact dispatch also respects pair order.
- Tree maintenance uses child order. The game delivers [collision events](game/src/game/level.rs) in scene ID order. The slide solver reproduces the reference Linux build’s tie ordering for equal contact depths. Neither allocation addresses nor the host standard library’s sort decide which character gets a callback first.

The [release inventory](BULLET-STATUS.md) describes the 96 Rust replacements, links to the game, and tests. [Game-side body setup](src/game_bodies.rs) selects collision masks and constructs local frames for shapes, hull centers and constraints. The game retains the body and constraint handles. The standalone regression covers the simulation step. The campaign and combat recordings exercise the rest of the game together with the solver.

### How the comparisons work

`physics.py` links one driver to separate backends. The first comparison uses the stock CMake libraries and a test build of Rust with host math and the original solver seed policy. The second uses the shipping physics code and a C++ reference with matching pinned math and pool seeding. Both compare raw bytes and save both traces on a mismatch. This separates algorithm changes from the small rounding differences between math libraries.

The driver records transforms, velocities, callbacks, activation, contacts, impulses, rays, sweeps and mesh queries. Stress cases include 300 bodies, fast sweeps, shuffled constraints, fixed-range reductions and 60 articulated chains. Each runs with varied scheduling, allocator pressure and Rust code generation. The checked build enables integer overflow checks. A reverse scheduler also changes rounding and denormal settings before entering each job.

```sh
python3 -B overgrowth/physics.py --verify overgrowth/tests/bullet-traces.json
python3 -B overgrowth/physics.py --second-cxx clang++ --verify overgrowth/tests/bullet-traces.json
python3 -B overgrowth/native/impulse_regression.py
```

The optional second compiler rebuilds the caller of the Rust physics API. The standalone solver test isolates worker scheduling with up to eight threads. A successful physics run writes a SHA-256 digest for each portable trace to `target/physics-check/traces.json`. Pass that file to `--verify` on another machine to compare runs. Keep the recorded traces unchanged until any difference has been explained.

The dynamic mesh test records both dispatcher tables. In this checkout `btGImpactCollisionAlgorithm::registerAlgorithm` installs simulation handlers only. The direct `contactPairTest` used by the level geometry code looks in the closest-points table. Two intersecting sheets returned zero contacts in that query with the stock registration. The test then registers a closest-points handler in both executables and requires real hits, comparing face identifiers, points and normals. The live client keeps the original registration.

The mixed tree and linear compound test runs only on the port. The native parallel dispatcher can omit the linear fallback’s contacts when it rebuilds its list, then use a stale index when the world is torn down. The port includes those contacts and verifies each slot before removal. The regression checks the index on every frame and requires an empty list after removing all bodies.

## Network

### Command Link

[Entry capture](src/chronicle/entry.rs) records the map, rules, mod state and party used at startup. [The invitation](src/chronicle/invite.rs) admits seats before the first tick. Peers agree on the simulation manifest and exchange authenticated, bounded input frames over TCP. An invite key authenticates the stream. Traffic is not encrypted. Late joins and live roster migration use the ordinary Overdone multiplayer path.

[The transport](src/chronicle/link/transport.rs) keeps socket I/O on workers during play. A guest queues sampled commands independently of inbound reads. A host merges guest inputs in seat order. Bounded queues cover the maximum configured delay and prediction horizon. A saturated or disconnected stream fails the session instead of dropping a command. Pause traffic uses its own channel and a map change restarts the tick count without restarting the authentication sequence.

[Rollback](src/chronicle/rollback.rs) retains the last confirmed state and provisional inputs. A changed prediction restores game and VM data and runs the affected ticks again. Pause, map changes and heartbeats synchronize the computers. The last partial window cannot silently become part of a finished film. [Rejoining a saved party](src/chronicle/resume.rs) checks the initial rules and seats. A guest can reconstruct eligible sessions from [verified input history](src/chronicle/link/transport/history.rs). Save folders, native object memory and script bytecode stay local.

[Shop orders](game/src/online/session_saves/timeline/orders.rs) record a gesture such as a purchase, a weapon drop or a change of assignment. The [tick resolver](src/chronicle/orders.rs) preserves order within a seat. A tie between seats uses the seed, tick and seat number, leaving gameplay random streams unchanged. The simulation checks the seat, shop generation, balance and item ownership again on every pass. The [test bridge](game/src/testing/shop.rs) waits for that decision before checking the resulting wallet or equipment.

### Timeline persistence

[The tape](src/chronicle/tape.rs) records simulation commands and requires a matching simulation revision and environment for playback. The local [checkpoint index](src/chronicle/checkpoint/cache.rs) stores the state at a completed tick, its stream offset and its inputs. By default the game writes a checkpoint every 1,200 ticks. If the index is missing or belongs to another build, the game can rebuild it from the recording.

The [check schedule](src/chronicle/reduce/cadence.rs) separates recording commands from observing the world. An input-only row sets the high bit of its command length and omits the 16-byte observation. A branch can mix cadences. Party history transfer preserves the flag. The complete file digest covers every row including its length. Ordinary playback, verification and takeover read the flags directly.

On a sampled tick, the scene owner reads actors and scripts before the tick closes. For a threaded local recording, the [recorder](src/chronicle/reduce/recording.rs) passes those owned buffers to a Bevy task for sorting and hashing. One job can overlap the next simulation step. Before the next row, a save, a checkpoint offset or a chapter change, the owner collects the result and writes it in order. Replaying, tracing and sending a network heartbeat use the immediate path. Prediction never crosses a heartbeat. Spectator cameras read actor positions on intermediate ticks without inspecting the rest of the world.

The [scenery cache](game/src/main/scenegraph/placements/pages.rs) groups unparented placements in scene ID order, up to 256 per page. It separates [declared fixed props](../DEVELOPMENT.md#declaring-fixed-scenery) from other objects. A prop edit refreshes the affected page. A membership change rebuilds the table. Pages containing triggers are checked at every capture because a script can change their collision state independently. Nested groups and small scenes without declarations get a full layout check and share unchanged 32 KiB blocks.

After loading a chapter, the [mounted scene](src/chronicle/checkpoint/mounted.rs) records the declared pages once in memory. The generator marks fixed placements explicitly and supplies their ID ranges only for a matching recipe. A map variant using the same heightmap has its own declarations. Each anchor represents clean ranges by a fingerprint and page intervals. A changed page leaves that set for the rest of the chapter. The reader can still expand an old interval against the original scene. A different fingerprint prevents restoring the anchor.

New simulation fields for an environment object must participate in the placement capture, restore and checksum. Notify `placements::touched` on edits and `placements::collisions_changed` on collision changes. Keep script state in the script visitor. Treat new generator objects as live unless their placement and collision are fixed by the recipe. Use `Level::fixed_env` to opt in.

The [page directory](src/chronicle/checkpoint/cache/runs.rs) also groups consecutive references to previously stored pages. A range points straight at a contiguous set of literal descriptors. The reader checks its bounds and digest, rejects nested references and validates the compressed pages. An anchor can use pages first written at several ticks without replaying any of those ticks.

Replay seeks and multiplayer prediction share unchanged pages in memory. Each checkpoint references the compressed pages it needs directly, so jumping backward never requires walking a chain of earlier frames. The reader verifies the index and each page even when the page is already in memory. The recording itself still consists of commands, observations and chapter information.

The [physics visitor](src/chronicle/checkpoint/pages.rs) tracks fixed colliders separately from foliage motion. When the fixed bodies occupy a stable prefix of the physics world, the moving collision tree, joints, contacts and clocks can change independently of the fixed tree. If Bullet rebalances the fixed tree while the same bodies remain in order, the visitor writes the new traversal and reuses the body and proxy tables. Future contacts depend on that exact traversal. Edited hierarchies, interleaved bodies and unsupported layouts use a full traversal where needed.

The [tick checksum](src/chronicle/scenery.rs) can reuse the portions of the placement stream between the actors and the rules. The scene journal marks edited 16 KiB ranges. The client checks each cached portion's position in both the scene and the complete byte stream, since changing an actor's inventory may shift the entire scene. It uses the BLAKE3 crate's subtree API to produce the same digest as a single streaming pass. Set `LICH_CHECK_PLACEMENTS=1` to compare the two on sampled ticks and check cached checkpoint data against a fresh capture. Record with `--checksum-every 1` for per-tick coverage.

The [scene visitor](src/chronicle/checkpoint/scene.rs) and [VM visitor](src/chronicle/checkpoint/vm.rs) resolve engine references locally. Some unsupported scene or mod state can require replaying a longer prefix. A command game can only predict across a state it can restore.

Timed slow motion stores the remaining delay and duration of each cue in units of 1/120 millisecond. A simulation step consumes its unscaled duration divided by the current game speed. This lets a tenfold slowdown wear off in real time. A checkpoint carries the remaining intervals and the current speed, so a seek or rollback gives the same combat timing.

The first recorded tick owns the local game rules. Waiting for input on a loading screen no longer gives the director, score or vision an extra update. Local recordings include the [public outfit and skin choices](game/src/profiles/appearance.rs) used to load each rig. Playback ignores the viewer’s wardrobe. Campaign difficulty carries across chapters with exact decimal round trips, while the HUD refresh clock starts over with the scene.

The [viewer](src/chronicle/viewer.rs) keeps speed, pointer capture and the uncommitted mouse preview outside the simulated world. On release, a drag submits one seek. Paused takeover reopens the recording and checks its identity before copying the selected prefix to a new timeline. Its first checkpoint uses the new stream’s byte offset. Replaying a complete recording preserves other valid anchors for the same build and command stream, including a branch point between normal intervals.

The [replay library](src/chronicle/library.rs) owns branching, chapter boundaries and menu return. The room’s initial profile award ID comes from the public connection challenge. A retry derives a fresh ID from the preceding run and simulation seed. Wave selection uses a separate seed. [Profile rewards](game/src/profiles/rewards.rs) follow the recipient’s profile ID at the time of the event. A Command Link host stages awards with the tick and commits them after confirmation. Discarding a prediction discards its receipts. A guest, replay or takeover cannot grant profile rewards.

### Display timing

[Orbit tracking](game/src/graphics/camera/spectator/motion.rs) uses the previous and current simulation position with the viewer’s fractional tick. Using only the latest position made the camera jump ahead of the interpolated rig. The effect was most visible when following the moving pawn at fractional playback speeds. An orbiting camera also needs its own last view matrix for the motion blur pass. Detached views clear the previous pawn’s wind and update the listener at the new eye.

A remote character in an ordinary lobby has a different clock. [Playback](game/src/online/char_snapshot.rs) advances once on the display timeline. Extra views can sample the buffered pose without advancing it. The [skinning pass](game/src/objects/riggedobject/display.rs) measures motion at each displayed bone pivot. The dormant physics proxy can have a wholly different velocity. Teleports, jumps in the sample clock and spectator cuts discard unsuitable history. All these corrections are visual and leave collision and hit tests on the simulation pose.

### Mod input

Use the [registered functions](game/src/scripting/angelscript/lobby_bindings.rs) for a gameplay choice made in a local UI. `SessionSubmitInput("example.rules", localPlayer, code, a, b)` queues a one-tick request. The runtime supplies the global seat. Channel names are dotted ASCII identifiers of 3 to 64 bytes. Each seat can submit at most eight events per tick, including system commands.

In the simulation callback, read `SessionInputCount(channel)` entries with `SessionReadInput(channel, index, seat, code, a, b)`. Check a request against that seat's authority and the current game rules before applying it. Reads are repeatable. Two mods can inspect the same tick. Never rely on packet arrival order. For working fixtures see `input_mod.py` and `replay_mod.py`.

### Deterministic mod state

For a recording, cold replay and checkpoint seek on an installed mod, see
[Replaying a mod level](../DEVELOPMENT.md#replaying-a-mod-level).
The recorder captures the standalone level's exact, unscoped save key before
its startup script runs. The checkpoint also carries the values at the
checkpoint tick. Restoring that record in place keeps a script's existing
`SavedLevel@` valid. Other keys, external files and menu preferences used as
gameplay inputs still need an explicit contract. Use versioned session data
for persistent rules and commands for player choices.

#### Saved inputs for a generator

A map that calls `save_file.GetSavedLevel("world_rules").GetValue("settings")`
can include that string in **local recordings** without changing its script.
For a map named `grove.xml`, place `grove.replay.json` in the same directory
as the loaded XML. The engine checks that specific file, so a lower-priority
package with a different copy of the map cannot add fields.

```json
{
  "strings": [
    { "record": "world_rules", "key": "settings" }
  ]
}
```

Use only settings that are safe to share with anyone who receives a replay.
The whole string travels with the recording. Split private values out before
declaring a field that contains JSON. The player’s other records and other
keys in the same record stay out of this import.

An absent value reads as an empty string. The engine restores the declared
values before level initialization and snapshots them again at checkpoints.
Only unscoped string fields are supported. The current level’s own record
already travels separately. Use up to 32 distinct fields, names of at most
128 UTF-8 bytes, a declaration of at most 8 KiB and at most 64 KiB of
imported values. Run a cold replay with a nondefault setting and verify a
seek after world generation.

Command Link starts without these private imports. To use a shared world
size online, publish a validated setting through the session rules for the
whole room. A map must still define how multiple players enter and resume.

#### Random streams and accumulators

The [match random streams](game/src/random/draws.rs) implement the Linux `rand()` sequence in Rust. Existing AngelScript calls share the simulation streams. A draw from one of those streams is affected by earlier draws from the same stream. The runtime splits presentation, simulation and actor streams to keep rendering independent. It also implements [MT19937](game/src/random/mt.rs) for engine features that use that sequence.

The [script services](game/src/online/session_saves/timeline/accumulators.rs) expose independent random draws and signed totals to every AngelScript module. Use them in fixed simulation callbacks. A minimal example for a level script follows.

```angelscript
void AwardPoint(uint actor) {
    if (!LichInTick()) return;
    const string points = "example.arena/score";
    if (!LichRegisterAccumulator(points, 0)) return;
    int64 before = LichAccumulator(points);
    uint roll = LichRandom("example.arena/bonus", actor, 0);
    int64 delta = (roll & 3) == 0 ? 2 : 1;
    if (!LichAccumulate(points, delta)) Log(error, "Score update rejected");
    // All callers in this tick still see 'before'.
}
```

- `LichInTick()` reports the fixed simulation window. `LichTick()` is the one-based timeline tick there and zero elsewhere.
  Legacy `ImGui_GetTime()` calls inside that window use the same 120 Hz clock as `ui_time`. Menus and draw callbacks keep their presentation clock. Use tick numbers for new gameplay timers so that a rollback rewinds the timer too.
- `LichRandom(key, actor = 0, lane = 0)` returns a repeatable 32-bit word for the match seed, tick, key, actor and lane. Use a stable actor ID. Give different decisions different keys or lanes. Repeating the same arguments within one tick gives the same value, regardless of unrelated draws. It returns zero for invalid keys or outside the simulation window.
- `LichRegisterAccumulator(key, initial = 0)` is idempotent when the initial value agrees. `LichAccumulate(key, signedAmount)` queues a change. A new key defaults to zero unless explicitly registered during that tick. Submissions return false outside simulation. A contradictory declaration of a new key fails the entire tick's accumulator update. Changing the initial value of an existing key is rejected.
- `LichAccumulator(key)` reads the previously committed signed 64-bit value or zero for a missing key, including the tick of first registration. Changes from all scripts add in signed 128-bit precision. The runtime clamps once at commit, after script finalization. Entries are level-scoped, sorted for checksums and stored in rollback snapshots and seek checkpoints.
- Use a mod-specific prefix and 1–96 ASCII letters, digits, underscores, hyphens, dots, slashes or colons per key. The limit is 4,096 totals per level. Keep other script state that needs explicit synchronization in supported `lich_sync_` globals. Continue to use `SessionSubmitInput` for local decisions. Local wall time, render input and camera motion cannot drive synchronized gameplay.

### Shared replay playback

The [Replay lobby](src/chronicle/watch.rs) checks recording IDs on each computer and mounts a separate local match. A guest missing the selected recording [requests it](src/chronicle/watch/transfer.rs) one 128 KiB block at a time. The guest validates the content digest, header and tick stream before publishing a local copy in `Replays`. Maps, mods and checkpoints stay local. Its [transport](game/src/online/screening.rs) keeps the QUIC lobby alive. Only players granted a remote may submit playback commands for their own seats. When multiple controllers are enabled, the host groups competing requests into 34 ms windows. It chooses one seat by recording ID, seat and window sequence, and applies that seat's inputs in order. It broadcasts position, speed and pause state on changes and once a second. Camera transforms and the live replay simulation stay local. The original lobby and its device bindings are restored on exit.

### Ordinary multiplayer

[Connection admission](src/connection.rs) processes pending peers in peer ID order. [Online identity](game/src/online/online_utility.rs) distinguishes the short browser listing from the full compatibility check. [Host migration](game/src/online/lobby_migration.rs) coordinates the handoff, verifies the new server and restores the previous lobby on timeout. The trace comparisons exercise 14 handshakes and 69 migration events. A promoted host preserves the names of remote seats as guests. Private profile bindings stay with the machine that owns them. A failed promotion restores those bindings on the original host.

The [online service](game/src/online/online.rs) checks message permissions. It [groups recipients](game/src/online/batch.rs) by readiness and serializes each message once. Late joiners receive the latest retained avatar and scaling record for each actor. [Wire messages](game/src/online/message/wire.rs) own their output buffers. The [Binn reader](game/src/online/message/wire/document.rs) validates the complete sized packet before handlers borrow its fields. The [message table](game/src/online/message/handler/codec.rs) dispatches to Rust methods. The reference harness declares the corresponding native entry points separately. A placed packet owns its text and arrays until the last handle retires.

[Streaming](game/src/streaming.rs) budgets updates across split-screen views in common character ID order and checks hit timing, reach and ownership handoffs. [Snapshots](game/src/snapshot.rs) decode and relay owner records, keep damage and recovery current during delayed playback and separate received pose history from visual corrections. [Network rigs](game/src/network_rig.rs) reconstruct joint links, display transforms and attachments.

The [QUIC transport](transport/src/session.rs) uses Quinn and rustls. [Reliable control messages](transport/src/session/control.rs) share an ordered stream with an 8 MiB per-peer budget including writes in flight. Batching small messages avoids disconnecting a peer when a map produces thousands of short updates at once. Short-lived updates use datagrams and large snapshots use independent low-priority streams. Both ends require Lichenthrope. Ordinary multiplayer sends owner state. Only Command Link re-simulates the complete match on every peer.

The combat message check compares constructors, serialization and dispatch with C++. The snapshot check covers pose, recovery and interpolation. Network comparisons use the separate reference build. The old transport adapter belongs to those tests.

[The lobby](game/src/roster.rs) separates live seats from persistent slots. It plans the whole joining party before committing seat assignments and handles authority, slot restoration, team changes and avatar selection. [Host profiles](game/src/profiles/mod.rs) manage names, primary selection, per-mod layers, rewards and cosmetic choices. The guest-facing record excludes private profile data. The game crate supplies the mod catalog, controllers and scene handles. Each [weapon catalog](game/src/online/weapon_categories/storage.rs) publishes its cosmetic choices and item lookups together when a mod changes. Both ordinary XML entities and levels may omit the XML declaration. Overgrowth’s extended format requires an explicit 2.0 declaration.

[Session selection](game/src/online/session_storage.rs) happens when the host starts play. A pending remote party needs seats before launch. With no remote peers, Play closes its listener and keeps local seats for split-screen, bots and modes that need player slots. A solo campaign can run with just the selected local profile. Explicit servers can start empty to allow late joins. Command Link and shared replay rooms manage their own connections.

## Saves, rules and progression

The render graph captures the world before drawing overlays. [Save capture](game/src/online/session_saves/capture.rs) encodes one preview for the frame on a Bevy worker while the scene thread builds the manifest. During [world export](game/src/online/session_saves/world.rs), writes to live script parameter tables use [private copies](game/src/scripting/scriptparams/export.rs). A save hook can store spawn metadata on an actor for the card. That change stays visible through capture and disappears before the next simulation tick. This isolation covers parameter writes. Hooks must still avoid spawning or destroying live actors.

[Equipment restoration](game/src/online/weapon_inventory/equipment.rs) waits for the party's rigs and revives, reserves authored weapon IDs for the whole party and detaches the starting gear before assigning saved items. A connected party can load in place. The lobby handles seats that need reassignment.

The [card store](game/src/online/session_saves.rs) checks host permissions, validates the manifest, migrates old card formats and commits the preview and JSON on disk. The [archive](game/src/online/session_saves/archive.rs) links a card to a verified command prefix when the session supports it. [Restoring a session](game/src/online/session_saves/timeline.rs) reconstructs the recorded roster, mod state and rules. A replay and a Command Link guest have read-only access. A branch may create its own session saves without replacing the player’s campaign story. Older cards without a command prefix still use the snapshot path.

[Mod sessions](src/session_mods.rs) validate each provider, version, update and byte quota before committing a snapshot or delta. Handoff state is separate from public network state. The original JSON representation is preserved so rounding does not change the size of a mod's payload. Providers capture and apply their own live world state.

The [ruleset catalog](game/src/online/lobby_variants.rs) retains built-in and custom names, descriptions, map ancestry and aliases. [PvP settings](game/src/online/pvp_settings.rs) build the menus and translate option indices into values. [Trait resolution](game/src/online/pvp_rules/runtime.rs) applies spawn, role, team conversion, last survivor and powerup overrides to the base value. The host sends durations relative to its current time, with stable seat IDs in save files and common actor IDs on the wire. Malformed updates leave the previous state intact.

[Spawn search](game/src/spawn.rs) rejects contested areas before scoring, then checks the projected candidate again for height, hostile influence and a complete path. [Objective updates](game/src/objectives.rs) handle territorial claims, carried and planted blades, defeat awards and overtime. The [rules engine](game/src/online/pvp_rules/runtime.rs) applies the resulting scene changes.

[The encounter director](game/src/director.rs) computes encounter budgets and equipment plans. [The economy](game/src/economy.rs) handles wallet transactions, gain curves, reward sampling and partial team healing. [Shop decisions](src/shop.rs) cover tier rotation, armor ratings, item assignment and floor-sale shares. The original menus render the offers. The host checks each requested transaction against its roster.

The [formation shop](game/src/director/survival.rs) finds the largest reachable spend and draws among tied compositions in stock order. The budget covers each fighter, equipment, upgrades, the crowding surcharge and escort assignments. Survival supplies the battery, wave and seed. Only the Scaling hook opts into party size and adaptive upgrades. Survival handles timers, staging, deployment, score publication and scene transitions.

Every level can use the shop through `encounter_director.as`. A mod can [adjust a budget, replace a proposal or refit existing enemies](../DEVELOPMENT.md#director-hooks-wallets-and-stats). The host processes [level hooks](game/src/game/level/director.rs) in script path order. Survival stores each deployed order in the wave record. The HUD refresh and simultaneous final-clear patches still require the exact stock Survival script.

Progression uses the [engine wallet](game/src/economy/wallet.rs) and owns the XP award and loss rules. Other mods can use [named currencies](game/src/online/session_mods/registry/wallets.rs) and [per-slot stat modifiers](game/src/online/session_mods/registry/modifiers.rs). The engine records them alongside the mod's script data and derives effective ranks again after a rollback.

## Movement and script compatibility

[Binding translation](src/keymap.rs) uses SDL's names and the original config aliases. [Player decisions](src/player.rs) compute camera-relative movement, analog input limits, ledge release, contextual item actions and stance selection. [Active defense](src/defense.rs) resolves block, cooldown, flinch and dodge timing. The last active frame counts against the block window. Recharge starts on a subsequent frame.

The original character scripts select actions, query input, update the camera and issue animation, sound and gameplay callbacks. The movement adapter binds specific calculations in the stock `aschar.as`, `playercontrol.as`, `enemycontrol.as`, `combat_credit.as`, `aircontrols.as`, `fliproll.as` and `ledgegrab.as` to Rust. It validates the upstream regions at build time. At load time it checks the core game source and substitutes calls in memory before [Rust expands includes, computes the source hash and builds line mappings](src/scripts.rs). AngelScript compiles and executes that source. Each file keeps its line count. A mod override or an unmatched group of edits leaves that file on its script implementation. The checkout, Steam files and mod files are unchanged.

[Ledge movement](src/ledge.rs) selects a wall direction, tests overhead clearance and reach, and updates grip timing, limb offsets, the vertical spring, lateral steering and the climb threshold. Ground beneath the player can provide an impact point while a nearby wall determines the grip direction. The original script still chooses when to probe, samples input between the spring and steering steps, and triggers the climb animation and sounds. World sweeps use the engine's collision interface.

The character still has one position, one velocity and one animation state. Ground steering and friction use the original slope, species, crouch and vegetation factors. In free flight the jump button affects vertical thrust, steering adds acceleration and the flip spring damps angular velocity. Tucking changes the collision volume. Contacts can redirect motion or trigger a ragdoll. The code resolves impacts before the script callbacks and examines the current contacts again for wall runs and landing afterward.

The Red Hills test runs the original and Rust clients in isolated Survival sessions. It records the simulation step inside the character script, independently of rendering. The controlled trials cover a plain jump, a flip, early jump release, steering and chained flips. They compare position, velocity, flip progress, angle, tuck and contact state. A separate descent compares through first contact with the terrain. A normal input trial presses crouch after liftoff and checks for loss of horizontal speed. The windup trial releases forward two ticks after pressing jump, before liftoff. Both clients should launch vertically in this case. The raw samples live in `target/airborne/`.

[Combat](game/src/combat.rs) preserves the original order of injury, shields, knockout, delayed bleeding, regeneration and recovery. During a tick, the [injury accumulator](game/src/combat/injuries.rs) expresses finite single-precision damage in signed integer units of 2⁻¹⁴⁹. Five 64-bit words hold each sum. A script can read a rounded value without losing the low bits of a later sum. An explicit health write, such as healing or reviving, establishes a new baseline. Knockouts are still visible to scripts as they occur. The original `array<ScoreWound>` and surviving wound handles remain valid after partial healing.

[Awareness](src/awareness.rs) ranks remembered threats and focus targets, accumulates guard suspicion, and tracks the escort's current ally, aggressor and combat grace period. An escort's target selection can use shared knowledge while the standing order controls the response.

## Navigation

The [level loader](game/src/xml/level_loader.rs) first tries a compatible authored mesh for the full layout. When auto-generation is enabled and no such mesh is available, it tries a [local cache](game/src/ai/navmesh/cache.rs) in `Cache/Navigation/v2`. The key includes the map version and [collision inputs](game/src/main/scenegraph/navigation.rs), including terrain, static geometry, transforms, hints, regions and links. Terrain-only layouts have their own cache. Bare editing sessions defer generation. Failed reads fall back to a fresh build, which is published only as a complete file.

Keep generated navigation under the user profile. The editor can still save portable navigation for an authored map. [Wolfire’s editor guide](https://wiki.wolfire.com/NPC_Navigation) describes the creation and saving process. Review the rights to the source level before distributing any baked geometry.

The Original and Bare builds come from the game. The enabled PvP mod registers the PvP and PvP Weapons preparations in its manifest. The lobby distinguishes game builds from mod builds by their badges. Changes to non-colliding items alone do not require a new baked mesh.

Agents ask [the path service](src/navigation.rs) for a route, a cast along the mesh or a point on its perimeter. [Rust Detour queries](src/navigation_query.rs) include incremental searches and local movement. [Polygon links](src/navigation_links.rs) and [tile management](src/navigation_tiles.rs) preserve the identifiers and neighbor order used to break ties. The editor and campaign AI use the same mesh.

[The loader](game/src/ai/tilemesh/tiles.rs) checks a complete navigation stream before installing the first tile. Loose files and archives use the same decoder. A round trip through both engines on 372 installed archives produced 414,968,456 matching bytes across 133,218 tiles.

When a camera move reveals new [terrain detail patches](game/src/graphics/detailobjectsurface/scatter.rs), workers read shared triangle and weight data. Each patch uses its original random stream and an independent result buffer. The render thread installs completed patches in the original order. `python3 -B overgrowth/tests/detail_check.py` compares the generated transforms and samples against the C++ implementation.

The level loader borrows [Bevy workers](game/src/job/pool.rs) for independent jobs until its scoped thread exits. Fresh terrain and navigation work consumes no gameplay random sequence. The [terrain reducer](game/src/graphics/models/simplify.rs) computes face normals and edge costs in disjoint batches. It folds plane errors into vertices in input order. When one pass changes several corners of the same triangle, only the affected edges are recalculated at the next barrier. The original ordering of edge collapses breaks ties.

When a level needs a fresh mesh, [the geometry reader](src/nav_input.rs) loads positions and face fans. The [triangle tree](src/nav_chunks.rs) splits along its longest axis. A child splitting on the same axis already has the required order. On an axis change, a stable radix sort preserves the parent order for ties, including positive and negative zero.

[The Rust Recast port](game/src/ai/bake/mod.rs) rasterizes spans, filters floors, finds regions and builds polygon and detail meshes. [The editor](game/src/ai/tilemesh/build.rs) submits independent batches of up to 32 tiles. Workers return owned results. The scene thread [encodes the tiles](src/navigation_builder.rs) and publishes them in coordinate order so the completion sequence cannot change handles.

The terrain comparison checks full-precision vertices, indices and exported OBJ bytes against the original reducer, including reverse worker assignment. The ice campaign test compares regenerated terrain and navigation files in fresh profiles with different worker counts, while testing a fall, checkpoint recovery, replay and rollback.

The comparison against the original Recast library covered 8,192 generated scenes with overlapping floors, checking 262,589,307 values at 14 stages. Regenerating Red Hills produced the same 959,944 bytes of mesh data in the original game and in the serial and parallel Rust bakes. The original libraries are only needed for the comparisons.

[Enemy tactics](game/src/tactics.rs) use the existing random stream and branch order for goal selection, attack timing, dodging, blocking and catching. [Navigation](src/navigation_detour.rs) handles polygon projection, weighted A* searches, portal traversal, straight paths and raycasts. Detour retains tile storage and polygon enumeration. The native comparisons include 9,000 weighted path and ray cases, with partial routes, exhausted searches and off-mesh jumps.

## Verification on Linux

Run `cargo test --release --locked --workspace` in either workspace. The comparison scripts and reference builds below require the development checkout.

The [client build](../DEVELOPMENT.md#build-from-source) uses the bundled scripts. Only the optional reference comparisons need Overdone. Run these from the Cargo workspace. Use a working graphical session. The harness hides the test windows and uses separate profiles under `target/`. The original reference tests additionally need the full sibling CMake build, including Bullet. Run live tests in a private network namespace as shown in the [verification guide](../DEVELOPMENT.md#verification).

| Check | Command or arguments | What it checks |
| --- | --- | --- |
| Math and controls | `python3 -B overgrowth/native/engine_math_check.py` and `python3 -B overgrowth/native/keymap_check.py` | 8,192 ABI cases and 308 keyboard, mouse and controller records |
| Mesh and terrain | `python3 -B overgrowth/native/mesh_check.py` and `python3 -B overgrowth/native/terrain_check.py` | 2,048 model fixtures, 32,768 rays, 128 terrain grids and 16,384 UV lookups |
| Motion | `python3 -B overgrowth/native/surface_check.py` and `python3 -B overgrowth/tests/blood_check.py` | Surface crossings, nearest faces, trails, emissions and decals |
| Effects | `python3 -B overgrowth/tests/particle_check.py` and `python3 -B overgrowth/tests/item_motion_check.py` | Generated item, particle and display states |
| First launch | `python3 -B overgrowth/first_run.py` | Empty XDG data directory, default working directory, discovery of Steam data and creation of settings |
| Campaign | `python3 -B overgrowth/smoke.py target/release/lichenthrope-client` | Main menu, level load, dialogue skip, horizontal motion, jump height, script errors, thread guard and clean exit |
| Script compiler and VM | `python3 -B overgrowth/vm.py` after building the reference SDK | Source tokens, diagnostics, execution, allocation, threading, garbage collection, archives and add-ons |
| Ice Landing | `python3 -B overgrowth/ice_replay.py` | Fatal fall, checkpoint retry and recovery, direct seek and rollback |
| Physics | `python3 -B overgrowth/physics.py` | Native and pinned math, worker scheduling, compiler settings and teardown |
| Health | `python3 -B overgrowth/health.py` | 46 consecutive states with 736 comparisons, including floating-point bit patterns |
| Navigation | `python3 -B overgrowth/native/navigation_regression.py` | Compare Detour searches, projections and local queries on connected and disconnected grids |
| Baking | `python3 -B overgrowth/native/recast_regression.py` | Compare intermediate Recast data, from spans to triangle indices |
| Interface drawing | `python3 -B overgrowth/native/draw_check.py` | Compare draw headers, vertex attributes and index order against Dear ImGui |
| OBJ assets | `python3 -B overgrowth/native/obj_regression.py` | Vertex, normal, texture and face parsing |
| Navigation geometry | `python3 -B overgrowth/native/nav_geometry_check.py` | 48 meshes, 144 triangle trees and 110,592 queries |
| Navigation cache | `python3 -B overgrowth/native/nav_tiles_check.py` | Native and Rust readers and writers on installed map archives |
| Audio | `python3 -B overgrowth/native/audio_check.py` | Soundtrack ramps, mono and stereo mixing, delayed gain, conversion |
| Rendering decisions | `python3 -B overgrowth/tests/temporal_check.py` | Captured temporal resolve requests and history |
| Lobby launch | `--suite lobby-transport` and `--suite survival-lobby` | Local and advertised starts, remote guests and restoration of Survival slots |
| Lobby transfer | `--suite bot-migration` and `--suite lobby-rollback` | Transfer with bots and recovery after a failed handoff |
| Director | `python3 -B overgrowth/director_check.py` | Compare 32,768 enemy plans and 4,096 Survival formations against Overdone |
| Mod replay | `python3 -B overgrowth/match_replay.py director` | Seek and roll back across an enemy refit, a wallet transaction and a stat change |
| Controlled impact | `python3 -B overgrowth/tests/solver_check.py` | Full body traces for a recorded fall using the Rust solver and an isolated build with the original Bullet solver |
| Impact | `python3 -B overgrowth/impact.py` | Red Hills character drop, animated-to-physical handoff and center-of-mass trace against two control runs |
| Traversal | `python3 -B overgrowth/airborne.py` | Red Hills running jumps, takeoff timing, five 96-tick flight traces and landing |
| Story | `python3 -B overgrowth/campaign_matrix.py` | Each installed story level, with recording, direct seek and forced corrections. Accepts individual level IDs and filename stems. |
| Effect clock | `python3 -B overgrowth/layer_replay.py` | Seek to a delayed cue and an active slowdown, then rewind overlapping effects |
| Shop orders | `python3 -B overgrowth/shop_replay.py`, then repeat with `--rewards` | Check permissions, balances, free rolls and seeking inside the shop across worker counts |
| Timeline | `python3 -B overgrowth/replay_chapters.py --branch` | Record two campaign maps, seek into the second one, rewind to the first and replay the transition |
| Shared replay | `python3 -B overgrowth/replay_lobby.py` | Local split-screen, remote playback permissions, camera independence, repeated playback and lobby restoration |
| Branching | `python3 -B overgrowth/replay_library.py --paused` | Watch a local recording, take over, verify the branch and confirm the original recording and save are intact |
| Standalone save | `python3 -B overgrowth/replay_library.py --slot` | Reject a damaged recording. Load a valid card, save again, reload during play and verify the new recording separately. |
| Long Survival | `python3 -B overgrowth/match_replay.py --endurance` | 133,377 ticks, serial playback, a late checkpoint seek and 48 speculative corrections |
| Scrubbing | `python3 -B overgrowth/replay_controls.py --scrub FILE.lct` | Use a recording longer than 1,080 ticks. Exercise the pointer controls, reject a replaced source, take over and verify from tick zero and from the branch checkpoint. |
| Matches | `python3 -B overgrowth/match_replay.py` | Verify all nine PvP modes, Arena, Survival, team changes, AI targeting, escorts and script state. Pass a list of mode keys for a shorter run. |
| Saved party | `python3 -B overgrowth/command_link.py --match infection --ticks 2160 --mod-input --save --jitter` | Record separate players, delayed commands and a local mod. Check that a save hook can read its temporary level and actor parameters without leaking them into gameplay. Use the printed run directory as `RUN` in the next test. |
| Rejoin | `python3 -B overgrowth/resume_link.py RUN --fresh --mod-input --jitter` | Reconstruct the save on a guest without local history, submit a new mod action and play back the result. Omit `--fresh` to compare against an existing guest timeline. |
| Heartbeats | `python3 -B overgrowth/command_link.py --match deathmatch --bots 1 --ticks 780 --fault warn` | Inject a test mismatch and check peer behavior. Also accepts `log` and `crash`. |
| Standalone | `python3 -B overgrowth/tests/stage_check.py target/Lichenthrope` | Check the staged data, record with two local mods and verify after changing installation and mod directory names |
| Command Link | `python3 -B overgrowth/command_menu.py --controls --disconnect` | Lobby start, guest controls, retry, lost connection and offline replay |
| Poses | `python3 -B overgrowth/compare.py --release --seeded --level-clock` | Three camera views at time zero with fixed interpolation, recorded positions and attachment fit |
| Rendering | `python3 -B overgrowth/compare.py --release --seeded` | Starting actors and three camera views against two reference runs |
| Terrain | `python3 -B overgrowth/compare.py --release --seeded --level-clock --terrain` | Compare Red Hills with two reference runs and check for a single map-specific texture initialization |
| Multiplayer | `--suite rulesets` | Rust host and guest applying all nine PvP modes |
| Combat | `--duel` | Attacks by each peer, health observed before regeneration, answers, health agreement and knockout state |
| Checkpoints | `--suite campaign` | Seven cases covering scripted and hazard checkpoints, bots, split screen, remote retry and solo play |
| Survival | `--suite survival` | Two teams, overlapping waves, director pricing, save restoration, breaks and game over |
| Mod-controlled encounters | `--suite director`, `--suite director-authored`, `--suite director-network` | Replace plans, refit the authored wolf on Ice Cliff in solo play and check orders on both peers after a reload |
| Large Survival waves | `--suite survival-formation` | Full director purchase, deployment and save restoration on both peers |
| Survival AI | `--suite survival-orders` and `--suite survival-locator` | Squad deployment, search, replacement leadership, wolf shields and the last defender finding a distant raider |
| Survival shop | `--suite survival-shop` and `--suite survival-rewards` | Independent race purchases, weapon attacks after a rig swap, healing, Luck and victory saves |
| Equipment | `--suite weapon-xp` and `--suite campaign-equipment` | Drop and clear actions, resale, restored gear and older race unlocks |
| Setup | `--suite lobby-defaults` | Card positions, fresh map defaults and explicit choices on both setup screens |
| Survival saves | `--suite survival-checkpoint` | Two mid-battery reloads with a dead ally, fallen raiders and weapons on the floor |
| [Versus inventory](save_inventory.py) | `--suite versus-inventory` | Reload on two connected clients, verify the authored sword and compare all four weapon slots on every seat |
| [Arena saves](save_arena.py) | `--suite arena-saves --legacy-shared` | Live restore, fresh host, score, equipment, shared wallet, version migrations and invalid saves |
| Mod state | `--suite mod-state` | Incompatible schema, late join, guest permissions, replication and cold restore |
| Deathmatch | `--suite deathmatch` | Two peers playing both team and free-for-all rules |
| Traits | `--suite pvp-traits` | Remote and local fighters, equipment and expiring overrides |
| Lobby | `--suite rulesets` and `--suite saved-hosts` | Mod options, saved variants, server discovery and drop-in slots |
| Objectives | `--suite objectives`, `--suite ctf` and `--suite ctf-director` | Mode scoring, flags, status icons and bot assignments |
| Profiles | `--suite profiles`, `--suite profile-victories` and `--suite lobby-bots` | Host-only layers, earned unlocks, human and bot seats, split-screen and escort behavior |
| XP and host migration | `--suite progression --individual-arena` | Shared and individual campaign wallets, guest-operated Arena shop, bleed credit and session transfer |
| Shop | `--suite armor`, `--suite purchases` and `--suite starting-items` | Upgrade routing, equipment and slot compatibility |

Rows beginning with command-line switches use `python3 -B overgrowth/multiplayer.py` followed by the listed arguments. Use `--original` for an all-native control or `--mixed --duel` for a native host and a Rust client. On Linux the harness checks that a live test host owns the bound UDP socket before connecting. `LICH_TEST_PORT` sets the first automation port. Ordinary loopback runs allocate a separate game port, and the named suites retain their own ports. All multiplayer scenarios require an isolated loopback network. On Linux with unprivileged user namespaces enabled, run `unshare -Urn -- sh -c 'ip link set lo up && python3 -B overgrowth/multiplayer.py --duel'`.

In an ordinary QUIC lobby the character’s owner calculates damage and healing. In Command Link every peer runs that calculation. The Rust proxy uses the latest accepted health, knockout, attacker and recovery state at its normal update, even while movement plays from older frames. It measures damage in signed thousandths from the original wire format. Duplicate and older snapshots cannot replay a heal. Run `cargo test -p overgrowth-port snapshot::` to check those transitions.

The original `--combat` scenario also exercises NPC hits, remote sounds, throws and ownership transfer. The Red Hills results menu can steal input after a knockout. The shorter duel checks damage before regeneration and compares all shared actors by their common IDs. The 0.02 tolerance still applies to the first comparison. An update can be in transit when the peers are sampled, and a native receiver also waits for animation playback. On a mismatch, `target/loopback/<attacker>-vitals.json` records the exact comparison and subsequent samples for diagnosis.

The `--level-clock` fixture applies the port’s level-relative clock to a temporary reference build and holds interpolation at half a step. It uses the original image tolerances. For a comparison that includes animation changes caused by time spent loading, use `--fixed-phase` instead. In that case native loading contributes wall time, while the port retains a deterministic starting pose.

The seeded rendering comparison relinks a temporary control under `target/seeded/` to pin the original clock seed. Both test builds commit the requested pause at level load. The test asserts the game clock stays fixed across all three views and uses the fork's image comparison tolerances. Passing establishes agreement on the tested scenes within those tolerances. It does not establish pixel identity, cross-platform determinism, full campaign coverage or support for every third-party mod.

## Deliberate behavioral changes

- The [allocator comparison](src/arena_memory.rs) initializes the stack counters and all bitmap words. Zero-size and oversized requests that cannot fit the pool's 16-bit slot count take the heap path. The stack rejects overflow. Invalid stack frees still trigger diagnostics.
- A key held while the window is stalled has a bounded repeat count. Mouse and controller events with invalid button indices leave input history intact.
- A completed Survival wave counts when the host observes its final knockout in the same poll as team elimination. Living or unspawned opponents prevent this credit.
- Sorting particles for a camera leaves the simulation list intact. Equal-depth mesh faces keep their input order. Rectangular heightmaps use their actual row stride.
- The [PCG stream](src/pcg.rs) matches the Linux release's truncation of its previous state to 32 bits. Only five output bits survive. A bound of zero returns zero. An impossible rejection threshold above 31 takes one draw modulo the bound instead of looping forever. This stream is retained for compatibility with sound selection.

- A world verifies a body's index before destroying its proxy, repairs the moved body's index after removal and rejects duplicate registration. Removing a body from the wrong world leaves its actual proxy intact.
- A cone-twist joint with both a zero swing span and a zero fix threshold treats that axis as locked. The original ellipse calculation can divide by zero in this configuration. The port checks that the resulting transforms and angular velocities stay finite.
- Collision caches initialize unknown part and face IDs to `-1`. The game’s simple triangle-ray callback returns its generic hit code for a primitive without triangle information, even when a farther triangle was tested first.
- Contact removal checks the live list before moving entries. The pair cache skips retired indices, and the compound tree avoids writing to a detached node. Unaccelerated GImpact pairs with different child counts avoid reads beyond the shorter array. Empty dynamic meshes produce an empty tree, and clipped contacts stay within the native 16-point buffer.
- Mesh edge generation reads packed byte indices at their declared width. Empty hulls and custom shapes that exceed the sampling buffer are guarded. With duplicate pruning explicitly disabled, the hull builder rejects a repeated extreme vertex. The native debug build asserts on this input, and the release build can return an open hull. The game uses a pruning tolerance of 0.001.
- A rigid body with empty pose history starts from the current transform. Interpolation uses the newest pose if its offset is too large for the native loop to advance. Primitive contacts skip a triangle test that previously read an uninitialized normal. Invalid triangle indices are checked before reading mesh data.
- A frame counter now starts at its first real sample. Reading uptime as a frame interval could overflow the debug label on entering an online game.
- The host cancels pending checkpoint placements for characters who got up and then suffered a new knockout. A late placement used to revive them and prevent the next party wipe.
- An explicit `--seed` also seeds independent gameplay streams. Profile transactions and host migration keep their own randomness.
- The terrain loader waits for the heightmap and level name before calculating detail textures. This avoids a second calculation and prevents unrelated maps from sharing an unnamed weights image. The soundtrack primes its limiter before queuing its first audio buffer.
- Settings, caches and saves default to a separate Lichenthrope directory. Existing Overdone profiles are left alone.
