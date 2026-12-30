# The game crate

This crate contains the translated game systems used by [the client](../src/main.rs). The executable owns Bevy, simulation policy, deterministic physics and timeline transport. This crate owns game objects, content, game modes, presentation and engine dispatch. Both run in the same process. Building the crate alone exercises Rust code that can run without a complete game host.

## Finding an implementation

Use [the runtime index](../PORT.md#runtime-ownership) to follow a game feature. [The game loop](../src/engine/ticks.rs) captures immutable inputs and orders callbacks. [The scene](src/main/scenegraph.rs) owns its live objects. [The Bevy renderer](../src/frame/renderer.rs) takes exclusive control of the frame while drawing. A [snapshot buffer](src/snapshot/buffer.rs) owns the history for each remote actor. Reading a display pose preserves the simulation sample and leaves the history intact.

## Ownership and layout

- Use ordinary Rust calls within the game. Keep platform and external API boundaries small. When editing a translated module, replace untyped handle operations with checked views and move isolated work to safe functions.
- The game still contains low-level code. The X86-64 layouts of some scene, script and asset records matter. [Storage](src/storage.rs) constructs values at stable addresses. A value with internal pointers cannot be byte-copied, moved while borrowed or dropped twice.
- Borrowed scene data expires across callbacks that can replace or delete objects. Hold an ID over a call and look up the live object again afterwards. Pass owned data to detached tasks. For borrowed inputs, use a [joined job](../src/jobs.rs), establish disjoint output ranges before dispatch and merge in input order where order affects the simulation.
- The [platform](../platform/src/lib.rs), [interface](../interface/src/lib.rs) and [transport](../transport/src/lib.rs) crates own their respective handles and resources. Never put a graphics or VM handle into a worker resource.

## Testing a layout change

Use `cargo test --locked --release -p lichenthrope-game` and rebuild the client. Test both a cold load and restoration from a checkpoint. The development checkout’s native comparisons in `checks/` also exercise selected operations against the original game headers. Build them separately with the reference toolchain. Use the isolated fixture configuration for test-only exports. The normal Linux client should have no C++-mangled definitions in its symbol table. Verify this with `python3 -B overgrowth/port_inventory.py --languages` after a release build.

A fixed attachment follows a [simulation pose](src/objects/riggedobject/mounts.rs). The [render scope](src/main/scenegraph/placements/mounts.rs) temporarily replaces the transform and culling bounds for drawing and restores the world in reverse order. This lets split-screen cameras interpolate a prop without changing physics or script queries after the frame.

## Compatibility and licensing

The generated names, converted implementations and hand-maintained adapters derive from Wolfire Games LLC’s Overgrowth, Overgrowth Online and Overdone. Those sources retain their license notices. The project’s [Apache license](../../LICENSE), [Bullet license](../BULLET-LICENSE.txt), [Recast and Detour license](RECAST-LICENSE.txt), [TinyXML license](../TINYXML-LICENSE.txt) and [AngelScript license](../src/script_vm/LICENSE) apply to the corresponding code. Installed content is separate. See [the engine notes](../PORT.md) for tests and platform limits.
