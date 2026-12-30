# Installed packages

> This page covers the experimental simulation. See [the game client](../README.md) to play the Overgrowth port.

Run `target/debug/lichenthrope mods` to inspect discovered manifests. Append a directory to limit the scan. The standard roots include the installed game's Mods folder, the Steam Workshop directory for app 25000 and a sibling Overdone checkout named `overgrowth-online`. Add other directories with `LICHENTHROPE_MODS`, using the platform's search-path separator. Discovery reads metadata. It never starts native code.

Use **Setup → Mods** for package selection, `--manifest` for a story campaign, `--map` for an XML level and `--rules` for a session manifest or JSON bundle. A map under a package's Data directory can resolve local objects and textures before falling back to the retail installation. A recording refers to that map by package ID. Keep a local copy to render it. A headless verifier only needs the recording.

## Session bundles

The [Overdone example](../examples/overdone.json) loads Progression, Scaling and Survival. Package entries are either IDs or paths to manifests below the bundle's directory. Duplicate IDs and ambiguous lookups are errors. The settings table uses zero-based XML choice indices. An unsupported explicit setting stops setup. The prototype reads the rules listed below and stores its own recordings. The game client handles Overdone session saves and level choices.

| Package | Network and save schema | Behavior |
| --- | --- | --- |
| og-online-progression | 26 / 11 or 28 / 12 | Enables [progression](progression.md), including XML prices for supported items, stat costs, healing, bounties, recruiting, training, loss factors and milestone XP |
| og-online-scaling | 8 / 1 or 9 / 1 | Enables deployment budgets. Uses completion and time coefficients plus win and loss adjustments |
| og-online-survival | 15 / 1 or 17 / 2 | Survival uses the native wave planner and a separate front per team |
| og-online-ctf | 3 / 1 | Native Capture the Flag rules |
| og-online-deathmatch | 4 / 1 | Native Deathmatch rules |

Selecting a mode package does not change the selected game. Scaling and progression apply only to Arena, Campaign and Survival. Scaling buys stats, AI training and equipment during deployment. Survival divides its extra budget between the wave planner and individual upgrades. Existing opponents keep their allocations until reset. Dynamic AI 1.5.1, Overhaul 0.41.36 and Smarter Deaths 1.2.5 have targeted behavior adapters. They implement a subset of each mod's behavior.

## Portable scripts

A mod can supply one or more [deterministic rule scripts](scripts.md) as follows.

```xml
<Mod>
  <Id>local-supplies</Id>
  <Name>Supplies</Name>
  <Version>1</Version>
  <LichenthropeScript path="Data/Scripts/supplies.as"/>
</Mod>
```

```cpp
void OnTick() {
    if (tick == 1) Experience(25);
}
```

The loader also recognizes LevelHookFile entries. Includes must resolve within the package. The compiler checks the portable subset, validates the bytecode and records it with the manifest identity and rules. The interpreter keeps script memory, fault status and timers in the simulation. Rewinding reproduces the effects without reopening script files. Unsupported engine bindings require a port. A mod appearing in the scan does not establish that its scripts can run.
