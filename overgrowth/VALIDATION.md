# Port checks

The original port checks used Linux x86-64 and Overdone based on `b7892bb1e8f8`. The Windows tests below ran under Wine. A matching replay tests agreement between Lichenthrope clients. The native comparisons separately test how closely a subsystem follows Overdone. Earlier results retain the conditions of their original runs.

## What was built

The inventory classifies 477 original source entries. Rust implements 416 active entries. Five Rust implementations are test fixtures, 25 entries are inactive and 31 belong to the original reference tests. The normal executable excludes 258 game and 20 script SDK layout checks. No C++ game wrapper definitions remain. The stage tool measured 98.52% Rust by source bytes in the exported workspace and 89.03% with the runtime overrides, including AngelScript and shaders. These percentages exclude dependencies.

The Linux release client imports ALSA, udev, libgcc, libm, libc and the Linux loader. The unstripped ELF contains no C++-mangled definitions. The Windows build uses SPIRV-Cross for Direct3D shader translation. This list excludes code compiled into dependencies and libraries loaded at runtime. Some dependencies use C or assembly. Graphics drivers, glslang and optional vendor runtimes are separate. Many translated scene and scripting routines still rely on unsafe Rust and fixed layouts. See the [build boundary](PORT.md#build-boundary) and [physics inventory](BULLET-STATUS.md).

Compared with 0.1.1, the Rust sources under `overgrowth/` went from 155 mutable static declarations to zero and from 21 explicit unsafe trait implementations to six. This count excludes the `native` and `tests` directories. It measures two kinds of unsafe state and sharing. Raw pointers and unsafe functions still need review individually.

## Ownership and scheduling checks

The checkout passed 1,947 standard tests. All 26 optional tests passed separately, including the installed assets, audio sink, director, terrain and navigation checks. The separate physics build without default features passed 237. An offline run of the standalone workspace passed 1,769 tests with the Overdone source and build paths unset. These suites overlap. Standard test counts exclude nested test processes and optional tests.

In a shader compatibility check, Naga 30.0.1 produced HLSL for 40 of 214 distinct cached SPIR-V modules with its default reader and shader model 5.0. Sampled buffers, point size and matrix inversion were among the failures. This measures translation on one installation. It does not establish rendering equivalence.

The Linux release recorded a 48 versus 48 fight on Red Hills. Linux replayed it with workers disabled and with four workers. The Windows release under Wine matched the Linux recording through all 1,440 ticks and 181 world checks. This exercises the simulation and script VM. It does not measure Windows graphics performance.

In a separate Survival run, a host-only autosave used to leave spawn metadata on live enemies. The regression test exercises a save hook that writes actor and level parameters. The host and guest agreed on all 2,700 observed ticks under jitter and prediction, including the save and 140 guest corrections. A separate mid-battery save restored a dead ally, four raiders and nine floor items on two successive loads.

A guest joined a saved scripted match at tick 492, recovered all four mod commands and submitted a new one. The resulting replay verified through tick 850. The navigation check matched 372 archive rewrites. The live loader accepted 371 and requested a rebuild for Sky Ark because that archive has overlapping polygon IDs.

The standalone source export also passed an offline check for the Windows GNU target. Use `port_inventory.py --client` on an unstripped Linux binary to check both imported libraries and local symbols. Stripped binaries can only be checked for imports. The [message comparison](tests/messages_check.py) builds its reference bindings separately from the client.

### Release simulation costs

The same two recordings ran on the Linux client before and after the ownership and scheduling changes. Each build ran four times in alternating order on a Ryzen 9 9950X3D with six logical CPUs available and four Bevy workers. Both builds verified every tick. Samples exclude rendering, local checkpoint writes and the first 200 ticks. Values are the means of the four per-run measurements in milliseconds.

| Recording | Mean before | Mean after | 95th percentile before | 95th percentile after |
| --- | ---: | ---: | ---: | ---: |
| Red Hills, 48 vs 48, 1,440 ticks | 6.952 | 6.541 | 11.469 | 10.950 |
| Survival, two humans and two bots, 2,700 ticks | 0.471 | 0.462 | 0.901 | 0.876 |

At 120 ticks per second a tick has 8.33 ms. The crowded scene still exceeds that budget on slow ticks. A separate Survival run with checkpoints every 1,200 ticks reopened the second checkpoint, advanced to tick 2,513 and verified the rest of the recording.

Checkpoint costs varied with cadence. In Survival, the mean of the per-run median capture times after the first checkpoint rose from 0.450 to 0.500 ms at 120-tick intervals. A stress run with 360 captures per build at 30-tick intervals measured 0.379 and 0.375 ms. Average time per tick including checkpoints decreased in both tests. In the 96-fighter recording, the two captures at 600-tick intervals still took 13.0 and 12.3 ms each.

### Release frame times

On a GeForce RTX 4070 running Linux Vulkan at 1920 × 1080, active Slaver Landing frames averaged 1.289 ms before and 1.286 ms after. A generated Survival map with two allies averaged 2.322 and 2.319 ms. Paused averages changed from 0.981 to 0.995 ms and from 2.072 to 2.073 ms respectively. These small differences are within run-to-run variation. Measurements used elapsed time per frame with VSync and ray tracing off.

For generated Survival comparisons, fix the terrain recipe, gameplay seed and director seed independently. Without those controls, different fights can affect the result more than the change under test. In the isolated test environment with only loopback available, set `LICH_TEST_CLIENT` to the new executable and run

```sh
python3 -B overgrowth/frame_comparison.py --baseline /path/to/old-client \
  --generated Data/Levels/_gen/v1_l2_912c03d7b45154dc_cf4aa4a7b7c4317c.xml \
  --survival 2 --seed 1823364623 --survival-seed 275334952 --windows 4
```

## Previous test results

| Area | Reference run |
| --- | --- |
| Rust | The workspace passed 1,713 standard tests and 23 optional checks with installed assets and an isolated audio sink. Nested subprocesses count only once. The physics configuration without default features passed 233 tests. These suites overlap. |
| Source package | The exported workspace passed 1,538 standard tests and all five installed-content and audio checks with the external checkout unset. It includes the runtime overrides and omits the native comparison tools. |
| Survival | The endurance scenario recorded 133,377 ticks with two workers and verified all observations with workers disabled and with four workers. The release client sought from tick 129,600 to 129,790 with one worker and recovered from 48 corrections of 12 speculative ticks each with three workers. The software arithmetic verifier matched the same recording both from the start and after reopening its checkpoint cache. |
| Replay controls | The viewer test paused, stepped in both directions, skipped five seconds, rewound and measured the sky at the original playhead. Relative mouse input crossed the dead zone and entered orbit. Returning to the same target restored the original cropped scene with zero mean pixel error. The test also exercised free flight, clickable buttons and scrub preview. |
| Progression | The two-team Survival scenario checked three out-of-order waves, a shared reward hand, the exact cost of three heals and refusal of duplicate purchases. The shop checks also exercised partial healing, a downed host, right-click drops, resale and race changes while carrying a spear. |
| Profiles | A mod with two valid item skins and four incompatible alternatives exercised catalog publication, spawning an item without an XML declaration, completing a sale, restoring ownership after a cold load and scrolling both shop columns independently. The profile and playback tests ran together 100 times with 16 test threads. |
| Multiplayer | Private loopback sessions exercised authority, migration, rollback, saves, local profiles, shared editing, level handoff, mod state, CTF, Deathmatch and Survival. Two replay lobbies exercised host-only and delegated control with four local seats in total. |
| Networking | The packet comparison matched 10,395 bytes of constructor, serialization and dispatch output. The policy test matched all 64 message types and delivery options. A reliable-stream burst test delivered 8,192 small messages in order. |
| Mixed arithmetic | A hardware host and software verifier guest ran Infection with two bots, mod inputs and jitter. The peers wrote identical 2,160-tick command histories and agreed on 19 heartbeats. The host save and offline replay matched. |
| Data | Native comparisons included 372 navigation archives with 133,218 tiles, 126 texture chains with 3,976,656 decoded bytes and 128 terrain meshes. |
| Physics | The standalone matrix matched 21,352,967 reference values, 39,994,548 scheduling and code generation comparisons and 10,677,964 comparisons with a second C++ compiler. |

The Survival check uses a new recording of about 18 minutes 31 seconds on Red Hills with one invincible player, three bots and seed 157. It exercises the current recording format. The original reported recording is unavailable, so these checks cannot identify its first divergent tick or certify that file.

On the second seek, both builds restored tick 129,600 and advanced 190 ticks to the requested view. Verification then continued to the end of the recording. The software verifier took 2,447 seconds for the cold run and 120 seconds for the cached run including the remaining gameplay. These are end-to-end verification times. Interactive playback only needs to reach the requested view.

The Overdone regression suite passed 161 unit tests. In a two-client test with 249 ms measured round-trip time, the host and guest positions for a running player differed by a median of 1.52 m. The separate stationary camera check measured a maximum jump of 0 m. The moving pose tests checked that intervening display samples advance without consuming simulation history and that a camera tracking a runner at the same speed sees zero relative motion.

Loading Red Hills in the Overdone navigation test took 15.81 seconds on a cold load and 3.23 seconds on a repeat load. The game regenerated a deliberately truncated cache and reproduced the original tile data. The timings include loading other assets. Lichenthrope's serial and parallel navigation jobs produced byte-identical data, and the replay check detected a deliberately changed polygon.

## Menu audio and window opacity

The release client played the menu for one minute at 3840 × 2024 with a private 48 kHz PipeWire sink and a 1,024-frame server quantum. The capture matched the playback rate of the installed menu track within 0.01% with no underruns. A separate 44.1 kHz Vulkan run also had no underruns. Changing the server quantum to 4,096 during playback triggered buffer growth. After the interruption the recording tracked the song at normal speed.

Four fresh loads of Lugaru’s Raider Camp generated navigation from scratch. One reported an underrun during generation. The three repeat loads reported none. In live play, simulation time at normal speed tracked elapsed time to within a tick.

To check opacity, freeze the client on a stable menu frame in an isolated desktop. Switch the wallpaper between magenta and green and compare the game rectangle in two compositor screenshots. An in-game screenshot misses desktop blending. On a 960 × 540 OpenGL window under XWayland, changing the wallpaper affected 1,334 pixels in the old menu and zero in the opaque window.

## Windows graphics and audio checks

The Windows GNU client, physics, transport, storage, platform and staging suites passed 518 standard tests and two installed-content checks. The level scan resolved all 512 installed XML maps, including names built with Windows path separators. Five Ogg tracks matched FFmpeg for 2,892,790 PCM bytes, five rewinds and 20 seeks.

Both the 0.1.1 and updated Windows x64 executables rendered 9,006 Red Hills Survival input ticks under Wine on an RTX 4070. Neither produced the reported OpenGL buffer error. This exercises draw submission and object lifetimes. The installed Steam branch had a different gameplay manifest, so the run cannot establish a matching simulation for the original recording. Recording verification continues to require matching content.

The first MSVC Vulkan test under Wine exercised fallback because the Windows NGX driver was missing. Subsequent GPU runs used the driver’s Wine components and the local Windows SDK. With the Windows audio enumerator unavailable, both the MSVC and GNU clients continued on the silent clock. CPAL can still print a panic diagnostic for the failed query.

## Graphics and performance

With matched mounts, both the Linux and Windows clients verified two recordings from Linux 0.1.1. Survival matched over 7,200 ticks and 86 forced rollbacks. Deathmatch matched over 4,000 ticks with 24 seats. Linux also verified 9,006 ticks from a fresh Windows recording.

Two Command Link peers with jitter and a six-tick prediction window produced identical 2,000-tick Survival histories. They agreed on 18 heartbeats. The host saved at tick 557 and both the save and the full offline replay verified.

An OpenGL smoke test emitted three bursts of 1,250 particles, checked the clean driver counters, then injected two invalid calls. The counters reported two occurrences of one error. The separate particle fixture matched 741,368 native arithmetic comparisons exactly. The maximum absolute error with portable math was 4.77 × 10⁻⁷.

On an RTX 4070 with driver 620.73.04, the GPU tests exercised the built-in filter, GPU NRD, FSR 3.1.4, DLSS Super Resolution, DLSS Ray Reconstruction, probe updates, timers and resizing. The two renderer comparison scenes each ran for 760 ticks. The NRD case issued 24 compute dispatches. The probe test used 26 samples, 90 tetrahedra and a 75 × 38 × 51 grid.

On Linux, OpenGL and Vulkan reached gameplay with DLSS on the RTX 4070. The OpenGL test checked rendered pixels with Quality, DLAA and Performance, including a resolution change and a fresh session.

The x64 MSVC builds of both games reached Wolfire Survivors on Red Hills under Wine with DLSS enabled on Direct3D 11, Direct3D 12 and Vulkan, including Vulkan Ray Reconstruction. The Direct3D pixel tests also passed on both APIs. Under Wine 10, OpenGL lacked `glImportMemoryWin32HandleEXT` and both clients continued with full-resolution temporal AA. Proton 11 exposed the Win32 memory and semaphore extensions. The Windows OpenGL test passed its pixel checks there. Both games also saved a 256 × 144 gameplay thumbnail on the first autosave with DLSS active and no OpenGL driver errors, on Linux and under Proton 11. Native Windows still needs a separate hardware run. The shared graphics tests are described in [Overdone’s build guide](https://github.com/MikeECunningham/Overdone/blob/main/COMPILING.md#checking-the-upscalers).

The local opt-in test used [DLSS SDK 310.9.16](https://github.com/NVIDIA/DLSS/releases/tag/v310.9.16). Ray Reconstruction produced two synchronization diagnostics in each enabled test, at native resolution and at Quality. Validation identified a write-after-write hazard on an internal `nv.ngx.dlssd.resource` clear inside a single evaluation. [The Vulkan callback](game/src/graphics/vulkan/vk_backend/validation.rs) reports these separately. No application-side validation errors were observed in this run. The normal release omits the DLSS SDK and its libraries.

On the same machine, a paused 960 × 540 Slaver Landing scene with the Vulkan shader cache warm measured about 0.184 ms of CPU time preparing lights and decals before the new view tables and 0.049 ms afterwards. Reported frame time fell from about 1.17 ms to 1.01 ms. This compares two Lichenthrope revisions in one scene. It does not predict the gain in an active match.

To compare an earlier Lichenthrope client, supply its executable to the frame comparison tool with `--baseline`. The tool alternates which build runs first and writes per-run measurements to `timing.json`. Keep the GPU idle and use the same display, map, scripts and renderer for both builds. Check that both clients have the [shader compiler libraries](../DEVELOPMENT.md). The benchmark rejects missing shader programs even if the swap chain is still presenting frames.

### Generated maps and simulation costs

Run these inside the same loopback-only test environment. Both clients must understand the recording format and have the same game data mounted.

```sh
python3 -B overgrowth/frame_comparison.py --baseline /path/to/old-client --generated land2
LICH_TEST_CLIENT=/path/to/current-windows-launcher python3 -B overgrowth/frame_comparison.py --baseline /path/to/old-windows-launcher --generated land6 --survival 2 --renderer d3d12 --width 1920 --height 1001
python3 -B overgrowth/tick_comparison.py --baseline /path/to/old-client /path/to/match.lct
python3 -B overgrowth/tick_comparison.py --baseline /path/to/old-client --no-checkpoints /path/to/match.lct
python3 -B overgrowth/tick_comparison.py --baseline /path/to/old-client --checkpoint-every 120 --seek 1407 /path/to/match.lct
python3 -B overgrowth/match_replay.py --scenery
python3 -B overgrowth/match_replay.py --script-tiers --pvp-sites
python3 -B overgrowth/match_replay.py --script-tiers --crowd "/path/to/Overgrowth/Data/Levels/Project60/4_red_hills.xml"
# Set RUN to the test directory printed by the crowd recording.
python3 -B overgrowth/tick_comparison.py --baseline /path/to/old-client --mod "$RUN/crowd" --workers 4 --passes 4 --warmup 200 --no-checkpoints "$RUN/crowd.lct"
python3 -B overgrowth/match_replay.py wave-queue
python3 -B overgrowth/spawn_comparison.py --render --passes 2
python3 -B overgrowth/spawn_comparison.py --passes 2
python3 -B overgrowth/match_replay.py --declarations "/path/to/Overgrowth/Data/Levels/fight_test.xml"
python3 -B overgrowth/command_link.py --match deathmatch --level Data/Levels/_gen/v1_l2_6d1ab810007ca7d1_0caec69531721352.xml --bots 6 --ticks 2220 --delay 5 --prediction 0 8 --mod-input --save --jitter --rollback-check 403:8:219 --watchdog 2
```

`--generated` accepts `arena`, `field`, `land`, or `land0` through `land8`. The first run prints the full level path with the seed and map fingerprint. The other runs use that same recipe and camera. Pass the full path to repeat a particular map.

For generated maps, `timing.json` also lists the seconds from lobby start to level readiness under `loads`. Measure this separately from frame time. Map generation, collision setup and navigation can be expensive even on a map that renders quickly. The frame samples start after the shader warmup and use the same fixed view for every launch.

Use `--survival N` to add N allied bots on a generated landscape. The DirectX test takes two launchers that run the Windows clients from their own package directories and translate Linux paths to the Windows test prefix. Use `--renderer d3d11` for DirectX 11. The comparison rejects renderer fallback, reported DirectX errors and runs that fall behind real time. Measurements under Proton include translation overhead and do not predict native Windows frame rates.

The tick comparison runs without rendering and verifies every recorded tick, including warmup. It reports mean and percentile costs in microseconds for the whole tick and each stage in `timing.json`. Supply several recordings to compare different modes. Leave the CPU idle during measurements.

Run `python3 -B overgrowth/replay_checks.py` in the private loopback namespace to compare serial and threaded recordings, the local settings, command-line overrides, corrupt files, mixed-cadence branches and full per-tick traces. The test requires the installed game data. Use `--checksum-every 1` when recording a diagnostic run that must check every tick.

The default tick comparison includes the client's usual checkpoint work, every 1,200 ticks in current builds. Use `--no-checkpoints` to isolate simulation. This moves the first checkpoint beyond the recording and rejects any run with a capture or a published index.

For a recording longer than 1,407 ticks, the `--checkpoint-every 120 --seek 1407` comparison measures one checkpoint per second. It reports first and subsequent capture costs separately, measures the finished on-disk index, then opens it in a fresh process. It requires a restore at tick 1,320 and verifies playback to the end.

The scenery regression runs a test mod on Rolling Woods. It moves and animates props the generator marked as fixed, changes collision membership, checks two restores against fresh captures and rolls back across the edits. For an authoring check, `LICH_TRACE_CHECKPOINT_TIME=1` reports how many placement and collider pages the map supplied at load time.

The declaration test builds temporary variants from the installed test level. It checks individual overrides, missing and malformed declarations, and a fully declared scene with and without a trigger. Each variant must restore from disk in another process with a different worker count.

The command link test uses the same terrain with six bots and two local processes. The guest can predict up to eight ticks under simulated jitter. The test checks the confirmed command histories byte for byte, replays the host save and verifies the complete recording with forced corrections. Replace the level path with another generated recipe to test that map.

For separate correctness checks, set `LICH_CHECK_PLACEMENTS=1` during playback to compare incremental scenery and cached physics against a full capture and verify the full tick checksum, or `LICH_CHECK_CULLING=1` during rendering to compare visibility with the scalar path. The comparison tools turn these extra checks off while timing. In the checkpoint measurements, `stationary_hits` counts full fixed-tree reuse and `tree_updates` counts captures that rewrote the tree while reusing the fixed body and proxy tables.

### Spawn and draw diagnostics

The crowd test makes a temporary level from the installed Red Hills player
template. Two teams of 48 fighters meet in front of a neutral player. The
test checks that damage actually occurs, then verifies the 1,440-tick
recording with forced rollbacks and a seek from tick 1,200. Use
`--script-tiers` to exercise the interpreter, native code and automatic
tiering in separate processes. The PvP sites test covers Scrubby Hills CTF
and Territories on a generated landscape.

The wave queue test orders 12 fighters with weapons, loads a mod controller
and creates three unannounced wolves in one tick. It checks the order count,
spacing, initialization and the contents of regenerated body caches after
deliberate damage in a private test directory. Replay repeats the fight from
different checkpoints and worker counts.

The spawn comparison records this scenario once and verifies the tape in
opposite orders with four combinations of preparation options. With
`--render` each displayed frame advances one simulation tick. The headless
run lets simulation outrun the preparation workers. Both report whole-tick
costs in microseconds, including any synchronous fallback. `loading_us`
measures just the loading-screen preparation stage. Compare that cost
separately from the countdown and deployment peaks. Set
`LICH_TRACE_SPAWN=1` to inspect cache hits in a normal game.

Set `LICH_TRACE_BATCHES=60` to sample mesh submissions every 60 frames
across all local views. Each pass reports groups, draws, instances,
single-instance draws, largest batch and total indices. The `reused`
field counts visible props whose color pass reused the depth pass list.
The `packed` field counts props that also reused the uploaded transforms,
tints and detail scales. The streams are valid for one camera in one frame.
A different shader layout or batch limit can force a fresh upload.
Count each pass separately. A depth draw and a color draw can refer to
the same prop.

`LICH_CHECK_CULLING=1` compares each prepared list and material boundary
with a fresh scalar traversal and verifies reused uploads against a fresh
packing of the same objects. Set `LICH_DISABLE_INSTANCE_REUSE=1` to measure
the extra copy while keeping the visibility cache enabled. Overdone uses
the same switches with the `OGMP_` prefix.
Leave checks and tracing off when measuring frame time.

### Comparing the safety and Bevy changes with 0.1.1

These are mean wall-clock milliseconds per frame on an RTX 4070. The camera stayed fixed in each scene. Both clients used Vulkan at 1920 × 1080 with three workers, an uncapped frame rate and ray tracing off. Each build ran twice, once first and once second. Warm-up frames were excluded.

| Scene | Running, 0.1.1 | Running, current | Paused, 0.1.1 | Paused, current |
| --- | ---: | ---: | ---: | ---: |
| Slaver Landing | 1.603 | 1.598 | 1.003 | 0.988 |
| Magma Arena, 11 bots | 1.548 | 1.549 | 1.402 | 1.403 |
| Raider Camp | 0.554 | 0.555 | 0.534 | 0.536 |

The differences were small. For example, individual active Magma Arena runs on the current build measured 1.513 and 1.585 ms per frame. That variation exceeds the difference between the two builds’ averages.

For a separate simulation measurement, both clients verified the same two recordings three times with `LICH_TRACE_TICK_TIME=1`. All 12 runs matched. The table shows microseconds per tick after skipping the first 100 ticks. Each column gives the median of three runs for that statistic. The 95th percentile measures the slower end of the distribution.

| Recording | Median, 0.1.1 | Median, current | 95th, 0.1.1 | 95th, current |
| --- | ---: | ---: | ---: | ---: |
| Survival, 7,200 ticks | 324 | 314 | 569 | 564 |
| Deathmatch, 24 seats, 4,000 ticks | 1,974 | 1,972 | 3,074 | 3,120 |

### Comparing the release clients

These are mean wall-clock milliseconds per rendered frame on the same RTX 4070. Lower is faster. Each client ran first once and second once. Both used a fixed camera, Vulkan at 1920 × 1080, three workers, frame timers and their normal replay behavior. VSync, the frame cap, Vulkan validation and ray tracing were off. Each pass sampled six 1.1-second windows for each campaign scene and ten for Deathmatch after warm-up. The test rejected any paused view in which game time advanced and checked that the live simulation kept up with wall time.

| Scene | Simulation | Overdone | Lichenthrope | Change in frame time |
| --- | --- | ---: | ---: | ---: |
| Slaver Landing | Paused | 1.102 ms | 1.017 ms | −7.7% |
| Slaver Landing | Running | 1.688 ms | 1.617 ms | −4.2% |
| Lugaru Raider Camp | Paused | 0.642 ms | 0.546 ms | −15.1% |
| Lugaru Raider Camp | Running | 0.668 ms | 0.569 ms | −14.9% |
| Magma Arena, 11 bots | Paused | 1.511 ms | 1.433 ms | −5.2% |
| Magma Arena, 11 bots | Running | 1.702 ms | 1.607 ms | −5.5% |

The arena test started local free-for-all Deathmatch from Play. It waited for all twelve seats to enter the round before taking a fixed overhead view. The idle human had invincibility enabled to avoid triggering the slow-motion death camera. Overdone averaged 1.698 and 1.705 ms per frame with two and four kills. Lichenthrope averaged 1.660 and 1.555 ms with four and two kills. These were independent fights with different visibility and animation loads. Online play and split screen may give different results.

For the running Slaver Landing scene, CPU time in `PrepareLightsAndDecals` averaged 0.208 ms on Overdone and 0.049 ms on Lichenthrope. For Raider Camp the measurements were 0.096 ms and 0.006 ms. These timings cover a section of the draw path. Some work now runs earlier in the Bevy render schedule. Use whole-frame measurements for comparing the clients.

## Earlier reference runs

These results were recorded on an earlier port based on Overdone `40ed9c665dff`. They document coverage that has not all been repeated with the new platform and rendering code.

| Area | Earlier results |
| --- | --- |
| Combat | All 736 sampled health and damage attribution fields matched. Movement matched over 480 airborne samples including flips, steering, release and chained rolls. |
| Ragdoll | One 576-tick recording passed with the Rust solver and the original Bullet solver. Full traces matched byte for byte through flight, contact and recovery. Restores at ticks 144, 192, 288 and 480 also passed. |
| Campaign | Recorded, replayed, sought and checked prediction recovery on 29 Overgrowth, 47 Therium, 21 Lugaru and 10 Drika maps. These are automated map scenarios. They do not play every story path to completion. |
| Modes | All nine PvP modes passed 1,650-tick replays and seeks from tick 1,440. Arena passed 2,320 ticks. A separate Survival replay matched 24,000 ticks. |
| Multiplayer | Four isolated processes ran a Capture the Flag game with 12 local player seats and two bots. The three guests made 671 corrections in total. All four wrote identical 1,800-tick histories. A separate saved game accepted a guest without a local recording. |
| Desync handling | Both peers detected an injected mismatch at tick 119 under each policy. The log and warning modes continued. The crash policy stopped the run. Previous recordings survived all three cases. |

## Where comparisons differ

The live drop test starts the original game and port independently through the editor. One run measured 9.1 mm maximum separation in flight and 51.3 cm during landing. The two native controls differed by 9.7 mm and 13.7 cm respectively. The skeletons already differed slightly at handoff. The controlled solver test removes that source of variation by giving both solvers the same recorded start. It isolates the solver and leaves the rest of Lichenthrope running.

Across 687 animation clips and 709,676 transforms, the pinned math path differed from native math on 200 fields. The largest absolute difference was 1.19209 × 10⁻⁷. The native math control matched exactly.

A Survival shop automation once timed out waiting for equipment. Repeated runs passed, including a fresh restore. Its cause is unconfirmed. The Arena save fixture uses explicit shared XP to represent a version-one shared wallet. It checks the occupied human IDs in the disk manifest separately from the structural slots available to a cold lobby. The guest-operated Arena shop fixture needs individual XP. The old scaling fixture assumes a previous curve. Use the current test arguments in [the test table](PORT.md#verification-on-linux).

## Repeating the checks

Run `cargo test --release --locked --workspace` in a detached source export. The Python scenarios and reference code below are part of the development checkout.

Start with the [release build](../DEVELOPMENT.md#build-from-source). The full comparison suite needs a matching Overdone source checkout with its test tools, the original game assets and a display. The detached source export omits Python, C++ and the native SDK fixtures. Run comparisons from the development checkout. Set `OVERDONE_SOURCE` if its sibling checkout has a different name. Use a private loopback namespace so tests cannot contact a real lobby.

```sh
cargo run --locked -p lichenthrope-stage -- --languages
python3 -B overgrowth/port_inventory.py --languages
unshare -Urn -- bash -ec '
  ip link set lo up
  cargo test --locked --release --workspace
  cargo test --locked --release -p lichenthrope-physics --no-default-features
  python3 -B overgrowth/tests/messages_check.py
  python3 -B overgrowth/tests/particle_check.py
  python3 -B overgrowth/tests/debug_draw.py
  python3 -B overgrowth/multiplayer.py --suite survival-checkpoint
  python3 -B overgrowth/multiplayer.py --suite versus-inventory
  python3 -B overgrowth/multiplayer.py --suite arena-saves --legacy-shared
  python3 -B overgrowth/match_replay.py --scenery
  python3 -B overgrowth/match_replay.py --script-tiers wave-queue
  python3 -B overgrowth/command_link.py --match survival --bots 2 --ticks 2000 --delay 4 --jitter --prediction 6 6 --rollback-check 161:5:311 --save
  python3 -B overgrowth/frame_comparison.py
  python3 -B overgrowth/frame_comparison.py --scene raider_camp
  python3 -B overgrowth/frame_comparison.py --deathmatch 11 --windows 10
  python3 -B overgrowth/network.py
  python3 -B overgrowth/match_replay.py --endurance
  python3 -B overgrowth/impact_replay.py
  python3 -B overgrowth/tests/solver_check.py
  python3 -B overgrowth/command_link.py --match infection --ticks 2160 --seats 1 1 --bots 2 --delay 5 --prediction 0 8 --mod-input --save --jitter --rollback-check 403:8:219
'
```

The solver test builds a temporary executable and verifies that the original solver handled both an airborne skeleton and active contact points. It does not replace the game binary. The [arithmetic comparison](verification/README.md) explains how to compare a recording against an integer implementation of simulation arithmetic.

To compare arithmetic implementations, add `--guest-client target/Lichenthrope/lichenthrope-software --watchdog 4` to the Command Link test after staging the verifier. The guest runs much more slowly and needs a longer wall-clock allowance. To include the optional sound and installed-data tests, set `LICH_TEST_GAME` to the Steam game directory, set `OVERGROWTH_DATA` to its Data subdirectory, supply a working ALSA device, set `LICH_TEST_AUDIO=1` and append `-- --include-ignored` to the workspace test command.

For wider coverage, run `python3 -B overgrowth/campaign_matrix.py --story overgrowth` inside the namespace and repeat with `therium`, `lugaru` and `drika`. Run `python3 -B overgrowth/match_replay.py` for the PvP and AI scenarios. Keep an eye on free space when retaining maps, diagnostic traces and test profiles.
