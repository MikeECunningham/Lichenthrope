# Map variants

> This page covers the experimental simulation. See [the game client](../README.md) to play the Overgrowth port.

A `.variant.json` file stores an XML parent reference and a set of edits.
The original level, heightmap and meshes stay in the local Overgrowth
installation. Start a new game with the same variant file and parent assets
on each machine. Checkpointed timelines contain the expanded collision
blocks, placements, starts, objectives and pickups. Replay verification
remains possible after removing the variant and the parent. Rendering
the original scenery still needs the local visual assets.

## Build in Sandbox

Open a local Sandbox session on an installed level and press **F4**.
Look around to aim. The draft pauses play. **Enter** saves a numbered copy in
`variants/` and starts a fresh timeline on the edited map. **Esc** discards
the draft.

| Input | Edit |
| --- | --- |
| Q / E | Cycle scenery, spawn, objective and pickup entries |
| Left click | Place the selected entry |
| Wheel | Change distance |
| W / S | Raise or lower by a quarter metre |
| R | Turn a quarter circle around the vertical axis |
| A / D | Change scale |
| Z or right click | Undo the most recent placement in this draft |
| T | Cycle pickup presets |

## Resume editing a save

After loading a local Sandbox timeline, **F4** opens the map recorded in
that save. A variant selected in the menu is reused only if rebuilding it
produces the same arena. This preserves its original IDs, map seed and
pickup preset when available.

If the variant file moved, disappeared or changed, the editor rebuilds the
draft from the saved placements, starts, goals and pickup locations. It
compares the resolved layout against the installed parent to avoid adding
inherited pickups twice. The timeline stores the resolved map, so the
original marker IDs, unsnapped heights and independent map seed may be lost.
The editor recovers Sparse if the match seed reproduces the saved pattern.
Otherwise it keeps any pickups it cannot reproduce as explicit entries.
**T** still changes the preset, leaving explicit pickups in place.

Saving the copy requires the parent level and placed object assets. Picking
up or dropping items during play never changes the map's pickup layout.

## Edit a file

Save this example as `variants/high_court.variant.json`. It uses the
installed Stucco Courtyard map, one barrel and a single hill objective.

```json
{
  "version": 1,
  "parent": "Data/Levels/arenas/stucco_courtyard_arena.xml",
  "name": "High Court",
  "preset": "sparse",
  "seed": 834,
  "objects": {
    "1": {
      "asset": "Data/Objects/therium/barrel.xml",
      "pos": {"x": -190464, "y": -33792, "z": -75776},
      "basis": [[4096, 0, 0], [0, 4096, 0], [0, 0, 4096]]
    }
  },
  "spawns": {
    "2": {"x": -190464, "y": -35840, "z": -59392},
    "3": {"x": -256000, "y": -35840, "z": -116736}
  },
  "goals": {
    "4": {"x": -223232, "y": -35840, "z": -88064}
  },
  "pickups": {
    "5": [{"x": -202752, "y": -35840, "z": -59392}, "Staff"]
  }
}
```

Run the match headlessly from the project directory and verify its recorded
commands on both executors.

```sh
cargo run -p lichenthrope --locked -- record /tmp/court.ltln --mode Hill --map variants/high_court.variant.json --ticks 300 --bots
cargo run -p lichenthrope --locked -- verify /tmp/court.ltln
```

The client also accepts `--map variants/high_court.variant.json`. See
[map import](IMPORT.md) for installation and collision details.

* All positions are signed integers in units of 1/4096 metre. The Y axis
  points up. The basis matrix is row-major, combining rotation and scale.
  A diagonal of 4096 gives unit scale.
* Each table uses stable positive numeric IDs. Adding a different ID places a
  new entry. Editing an existing ID moves or replaces it. Deleting the key
  removes that edit. File ordering does not change the map.
* An empty or omitted spawn or goal table inherits the parent's behavior.
  A populated table replaces that group in ascending ID order. The lowest
  spawn ID is team one's start. A single authored start gets an automatic
  opposing start. Explicit markers keep their X and Z and snap to the nearest floor
  within six vertical metres with two metres of standing clearance. This
  allows separate markers on a bridge and below it. A marker over a void fails the build.
* `original` retains recognized parent pickups. `clear` removes them.
  `sparse` replaces them with up to five seeded pickups, favoring height
  for the premium item and leaving at least five metres between generated
  items. Explicit pickups are added under every preset. The map seed works
  independently of the match seed.
* `parent` and `asset` reference installed XML using forward slashes.
  The importer checks a containing or adjacent Data tree first, then
  `OVERGROWTH_DATA` and the discovered installation. Absolute paths and
  parent directory traversal are rejected.

Edits use the parent's collision window and the same mesh rasterizer as
the original import. Small details may be visible without changing the
walkable surface. The editor adds scenery and markers. It does not edit
heightmaps or remove the parent's authored scenery. Parent scripts and
level transfer triggers are not executed by this importer.

The format allows 4096 object placements, 64 starts, 128 objectives and
1024 explicit pickups per file, up to 4 MiB. For Rust callers,
`variant::Variant::read`, `write` and `build` handle persistence and
compilation. `import::load` accepts either XML or a variant file.
