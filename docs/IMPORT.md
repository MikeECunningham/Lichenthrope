# Import an Overgrowth map

> This page covers the experimental simulation. See [the game client](../README.md) to play the Overgrowth port.

Use the **Data** directory from a local Overgrowth installation. In the project root, run the following on Linux.

```sh
export OVERGROWTH_DATA="$HOME/.local/share/Steam/steamapps/common/Overgrowth/Data"
cargo run -p lichenthrope --locked --features client --bin lichenthrope-prototype -- \
  --mode Sandbox --map "$OVERGROWTH_DATA/Levels/starters/scrubby_hills_fall.xml"
```

For an arena try `--mode Deathmatch --map "$OVERGROWTH_DATA/Levels/arenas/Magma_Arena.xml"`. For a build saved under another Data tree, point `--map` at the saved XML. The importer searches that Data tree first and falls back to `OVERGROWTH_DATA`. Missing optional object models are skipped. Missing declared heightmaps stop the import.

## Geometry and placement

The importer translates XML and OBJ decimals directly to fixed point. It applies the source mesh center, scale and rotation, and prefers an adjacent collision OBJ where available. It rasterizes triangle projections and samples native square, 16-bit grayscale PNG heightmaps with the original vertical offset. The native loader flips the source image before sampling, then reverses its sampled rows again. On a 1024-pixel map, world (x, z) therefore reads column 512 + x and row 512 + z. The renderer uses the same height calculation. Albedo and weight maps have a separate, reversed V coordinate. All collision data goes into the initial game state, so replay does not require re-importing assets. Players joining a network game need matching imported geometry.

A 48 × 48 cell window covers 48 or 96 metres near the authored starts. Scripted campaigns join multiple 96 metre tiles across a level, up to 24 tiles per route. The bounds include a margin of up to 24 metres per side for crossings and run-ups beyond checkpoint centers. Where a checkpoint is narrow, the importer divides its tile into four 48 metre sections at one metre spacing to catch small platforms. Fallback encounters can select a fresh window around another location. Sampled surfaces become quarter-metre terraces. Each placed mesh contributes its own vertical span at each sample. A floor and a separate bridge or roof with at least two metres of clear space between them can both be traversed. Narrower gaps are filled. Adjacent samples with matching tops and undersides merge into collision boxes. The client independently reads local environment meshes, textures and terrain. Visual geometry can extend beyond the collision window.

Actor locations, arena spawn placeholders, CTF bases and zone markers guide placement. Missing opposing starts and objectives use nearby surfaces with a preference for level footing and short, traversable jumps. Spawn and goal searches distinguish layers when estimating reachable surfaces. Common item pickups snap to the nearest floor in height.

## Fidelity limits

Expect a playable approximation. Large maps are cropped. The importer treats the space between the lowest and highest intersections of one object as solid. A tunnel cut into a single mesh may be blocked, and narrow walls, complex jumps and small props may play differently. A usable spawn does not guarantee every objective is reachable. Importing a map alone does not run legacy scripts, cinematics, prefab generators or dialogue. The collision importer skips decorative vegetation and most interactive objects. The client needs the installed game files for rendering even when the collision geometry is already in a replay.

## Tests

```sh
cargo test -p lichenthrope --locked --test import
# Include the local installed-map checks with OVERGROWTH_DATA set
cargo test -p lichenthrope --locked --test import -- --include-ignored
```
