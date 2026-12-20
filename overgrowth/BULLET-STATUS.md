# Bullet in the playable client

The Linux build links **zero native Bullet library members**. Rust implements the rigid-body API used by the client and the regression scenes. [The physics crate](physics/Cargo.toml) builds with Cargo. The reference libraries are still used by the comparison tools.

| Reference library | Rust translation units |
| --- | ---: |
| BulletCollision | 77 |
| BulletDynamics | 12 |
| LinearMath | 7 |

These 96 units include collision and dynamics worlds, the parallel solver pool, joints, shapes, contact caches, GImpact, memory allocation and scheduling. A unit here is an upstream source file. One Rust module can implement several units. Unused parts of the upstream SDK, including the separate multibody and vehicle solvers, are outside this inventory.

The client uses [Bevy tasks](src/bullet_jobs.rs). Standalone clients of the physics API can also use [Rust workers](src/bullet_default.rs) or supply a scheduler. Continuous sweeps run in body order through the last object capable of a sweep. Independent integrations can run concurrently. Worker completion order cannot change reduction order or assign a solver's previous shuffle state to another island.

[The ABI](src/bullet_abi.rs) targets the game's single-precision x86-64 Linux layout. Existing C++ callers can still inline code from Bullet headers. They supply the level geometry, game-specific callbacks and handles. Removing the native libraries does not make the rest of the engine independent of those headers.

## Verification

Run from the project root with the matching reference build.

```sh
cargo build --release --locked -p overgrowth-port
python3 -B overgrowth/native/bullet_inventory.py --verbose
python3 -B overgrowth/physics.py --verify overgrowth/tests/bullet-traces.json --second-cxx clang++ --software
python3 -B overgrowth/native/impulse_regression.py
```

For the playable game, run the recorded fall (`impact_replay.py`) and the solver comparison (`tests/solver_check.py`) in an [isolated network namespace](VALIDATION.md#repeating-the-checks). A temporary test executable constructs the original solver in place of the Rust solver. It must report both flight and contact work and produce the same complete body traces. This test uses a full Overdone checkout for the reference source.

The inventory (`native/bullet_inventory.py`) rejects any native archive member present in ELF file records and checks strong API definitions against the reviewed units. The driver (`tests/bullet_trace.cpp`) constructs the same inputs for the original and Rust backends. It tests both the original math and solver policy and the reproducible policy used in game. The second compiler rebuilds the C++ caller to catch ABI and input construction differences. The solver tests include eight workers, reversed dispatch and allocator perturbation.

With `--software`, the same driver also runs the [integer arithmetic build](verification/README.md). The driver supplies the same input to both solvers. The reference library and input data stay unchanged. Without this flag, no LLVM development tool is required beyond a normal Rust installation.

The Linux x86-64 run matched all 29 stored trace hashes (`tests/bullet-traces.json`). It compared 21,352,967 values against the references, 46,660,306 across scheduling and code generation settings, 10,678,504 with the integer build and 10,677,964 with a separately compiled caller. Counts include repeated scenarios. These checks cover the tested inputs and platform. Other architectures need separate verification.
