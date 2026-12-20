# Lugaru frame times and client audit

The largest repeatable hitch happened when the camera jumped to a new part of the village. Lichenthrope was building newly visible foliage one patch at a time. The updated client distributes independent patches across Bevy workers and installs the results in the original order. The geometry, density, lighting settings and simulation checks stay enabled. Camera culling and transform work now use fewer allocations and copies. Linux mod lookup also avoids repeatedly scanning unchanged directories.

## Four scene comparisons

For the first three rows each cell gives **average FPS / 99th percentile frame time in ms**. A smaller frame time means smoother delivery. Each number averages two runs. About one frame in 100 took longer than the reported p99 in each run.

| Scene | Overdone | Lichenthrope before | Lichenthrope updated |
| --- | ---: | ---: | ---: |
| Level two, 3840×2024 | 279.8 / 6.053 | 282.0 / 5.793 | 281.7 / 5.961 |
| Level two, 1280×720 | 1,271.3 / 1.460 | 1,140.5 / 2.011 | 1,243.9 / 1.808 |
| Five guards, 1280×720 | 1,020.8 / 1.968 | 899.4 / 2.455 | 1,000.8 / 2.370 |

For dialogue camera cuts, a single slow frame is more visible than a change in average FPS. Here each cell gives the **mean of the two longest-frame measurements** in ms.

| Scene | Overdone | Lichenthrope before | Lichenthrope updated |
| --- | ---: | ---: | ---: |
| Village dialogues, 1280×720 | 172.47 | 128.97 | 26.67 |

The camera hitch fell about 79% in Lichenthrope. The standalone package measured 27.1 ms in a follow-up run and 28.7 ms after the final HUD changes. At high resolution all three builds delivered similar averages. At 720p the updated client still trailed Overdone by about 2% on average. The remaining difference was larger during the slowest combat frames. There was also an isolated 34.5 ms frame in one updated stationary run with much less main-thread CPU activity. These results cannot rule out other sources of stutter.

## With each game's saved graphics settings

The same level was measured with each client's own graphics options at 3840×2024. Overdone had simple shadows off and anisotropy set to 8. Lichenthrope had simple shadows on and anisotropy set to 4. The two Lichenthrope builds used the same graphics settings. Each run first stood still for eight seconds, then staged the five-guard encounter for six seconds. Cells show **average FPS / 99th percentile frame time in ms**.

| Scene | Overdone | Lichenthrope before | Lichenthrope updated |
| --- | ---: | ---: | ---: |
| Level two, saved settings | 230.7 / 7.395 | 282.4 / 5.768 | 284.1 / 5.684 |
| Five guards, saved settings | 204.2 / 8.019 | 224.7 / 8.063 | 276.0 / 6.256 |

These figures include the cost of different visual settings. Use the matched tests above to compare engine changes.

## Recording and checkpoints

In a separate 720p test, honour mode averaged 1,280 FPS and normal recording averaged 1,238 FPS over two runs each. This gives a rough indication of the cost of recording. Other differences between these modes may contribute. A further 42-second recording captured eight checkpoints over 52,761 presented frames. The capture times in microseconds were 1073, 1256, 1248, 1198, 1228, 1330, 1315, 1313. Checkpoint capture alone does not explain the long camera-cut stall.

## How the runs were measured

- Linux, Ryzen 9 9950X3D, GeForce RTX 4070. Release builds using OpenGL, warmed assets and identical display settings within each of the first four comparisons. Vsync, FPS limiting, motion blur, CPU zones, stack sampling and frame instrumentation in the engine were off during timed samples. The first four comparisons enabled simple shadows and detail objects, with anisotropy set to 4. The 720p cases used texture reduction 1 and the high-resolution case used 0.
- Each comparison ran first in table order, then in reverse. Timing starts after loading. The stationary level-two tests lasted eight seconds per pass. The dialogue and combat tests lasted six seconds each. The previous Lichenthrope install provided the baseline. The first four comparisons measure the performance changes. The saved-settings runs include an offline cosmetic recording fix and a diagnostic window fix. The final HUD placement and sampling edits came afterward. All these runs had the HUD switched off. One saved-settings pass was interrupted and repeated in full.
- The village test triggered Willow, Rose, April and Stranger dialogue in sequence. The level-two stress test spawned five guards around the player at about 3.8 world units and ordered them to engage. It measures a similar encounter across runs. Movement, hits and slow motion can differ.
- [Per-run CSV](runs.csv) gives measured milliseconds and frame counts. Frame intervals use monotonic time between returns from SDL_GL_SwapWindow. Main CPU measures the main thread between swaps, pre-swap measures elapsed time for that interval, and swap measures time inside the call. FPS is 1,000 divided by the mean frame interval in milliseconds. These are local measurements with short sample windows. Vulkan, ray tracing and other hardware can behave differently.

## Language and link audit

By source bytes, Rust makes up 88.58% of the client, 82.47% with game scripts and shaders, and 50.12% with the full build SDK. The client has 9.41% C++ and one 149-byte C file that checks the zstd version. The full SDK export contains 13.12% C++, 8.48% C, and 19.20% shared headers. Most of the client's C++ is in the game and scripting ABI directories. The native static libraries include GameNetworkingSockets, FreeType, ImGui, crnlib, glad and zstd. Runtime dependencies include SDL, OpenAL and the C++ standard library. The link audit found no original game, Bullet or AngelScript implementation archives.

[Source bytes by scope](source-bytes.json) use the exported file inventory and file extensions. Unclassified .h files are counted separately. Build products, Steam assets and downloaded Cargo dependencies are excluded. GitHub Linguist applies different rules to generated code and vendored dependencies. Run `python3 -B overgrowth/port_inventory.py --sources --languages` from the Lichenthrope root to recount. After building the client, omit `--sources` to include the [link audit](link-audit.txt).

## Gameplay checks

The level-two retry test is registered as `lugaru-retry` in the Lichenthrope multiplayer harness. It verifies both attack to retry and unattended recovery. The installed client restarted level two once after 5.15 seconds with the performance display on. Separate isolated two-player checks verified that a survivor keeps playing and a full wipe restarts the level. The single Performance HUD option controls all three lines, with traffic in decimal kbit/s across the local machine's game connections. The first frame starts the measurement window. The HUD displays the average FPS and the mean, shortest and longest frame times over actual elapsed intervals. It refreshes about once a second. Traffic uses the transport's rolling connection rates and, in Lichenthrope, the measured bytes in complete Command Link frames. These are game rates. They exclude other applications and link-layer overhead.

The host and guest used separate processes on one machine with private loopback. Each drew its own inbound and outbound rates, and switching off the setting removed the three lines together. A split-screen guest on Command Link had the same total traffic as the host in a two-process Deathmatch. In Survival the performance panel uses the space below the wave readout. In Arena it can move beside the roster or beneath the play area when optional character stats occupy the left side.

New Lugaru recordings were checked on fresh profiles and with different worker counts. Earlier recordings that already failed verification may still diverge. A 24,000-tick Survival test matched every sample after rollback. A separate 960-tick recording verified in the packaged, software and development clients with four, three and one worker respectively. Checksum verification stayed enabled.
