# Comparing simulation arithmetic

Two builds can agree on an instruction and still share a numerical bug. This tool builds a second client to run a recording with software arithmetic. Use the regular release for play.

The comparison client always runs AngelScript through the interpreter.
Its software replacements can only cover code that passes through LLVM.
Even `LICH_AS_NATIVE=eager` cannot enable runtime-generated code in this build.

## Run a comparison

Build the [regular client](../../README.md) and record a game first. On Linux x86-64, from the workspace root, run

```sh
cargo run --locked -p lichenthrope-verify -- -j 4
```

The last line prints the executable under `target/software`. To work from the Cargo cache, add `--offline` both before and after the separator. Keep the same game data, scripts and mods. Replace the two example paths below.

```sh
reference=target/software/BUILD_ID/release/lichenthrope-client
"$reference" --verify first.lct --disable-rendering --step-batch 11
```

For a movable installation, run the verifier build with `LICH_RELOCATABLE=1` and give the resulting path to `cargo run --locked -p lichenthrope-stage -- --verifier "$reference" NEW_DIRECTORY`. The programs share the installed data and shader libraries. The [physics suite](../BULLET-STATUS.md) also accepts `--software` to compare the same Bullet traces with the native control. That optional comparison needs the Overdone test fixtures.

## What is checked

In normal play both AngelScript and the Rust engine use hardware floating point. The simulation fixes the rounding environment, handles exceptional script values explicitly and pins the transcendental math implementation. The renderer has its own timing and can use platform math.

[The Cargo tool](src/build.rs) builds the reference client under a separate target directory. It needs a Rust installation with its matching shared LLVM library, `cc` and GNU `ar`. LLVM is used only at build time. Changing the tool, integer implementation or compiler selects another output directory.

[The driver](src/driver.rs) requests compiler bitcode for the game, physics, language, client and `libm` crates. [The conversion pass](lower.rs) replaces scalar and vector arithmetic, comparisons, square roots, extrema, rounding and numeric casts with calls to [integer routines](ops.rs). Vector lanes are handled separately. Values retain the original representation and calling conventions.

Each selected crate writes a JSON report under `tools`. Counts are static instruction sites after optimization, with vector lanes counted separately. The report also lists other floating-point intrinsics and any binary16 pack or unpack conversions. The Vulkan pixel codec uses these for image data. The verifier covers binary32 and binary64 arithmetic. Sign operations are bitwise. Normal math calls, including sine and powers, follow the client's [math policy](../game/src/math/precision.rs). Constants folded before the pass, external drivers and other dependencies fall outside this check. Matching replays establish agreement on the exercised paths and data.
