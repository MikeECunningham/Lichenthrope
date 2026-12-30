# Rendering on Linux

> This page covers the experimental simulation. See [the game client](../README.md) to play the Overgrowth port.

All options here affect only the local window. The simulation, replay hashes, peer compatibility and headless tools have no GPU dependency. The regular client uses raster lighting. For temporal antialiasing on one viewport, set `LICHENTHROPE_TAA=1`.

## GPU ray tracing

With a Vulkan driver exposing the ray-query and binding features required by Bevy Solari, run from the project directory:

```sh
WGPU_BACKEND=vulkan LICHENTHROPE_RT=1 cargo run -p lichenthrope --locked --features raytracing --bin lichenthrope-prototype -- --mode Deathmatch
```

Check for `Solari hardware ray queries enabled` with `RUST_LOG=warn,lichenthrope=info`. The switch is off unless explicitly enabled. Solari uses hardware acceleration structures alongside a rasterized G-buffer and temporal sampling. This path remains experimental. Expect grain, dark interiors, occasional black sky backgrounds and some trailing, particularly after fast movement. Unsupported adapters use raster lighting. Two-player split screen uses raster lighting and disables full-target temporal effects.

## NVIDIA DLSS Super Resolution

Build on Linux x86-64 with libclang, Vulkan headers and your own local [NVIDIA DLSS SDK](https://github.com/NVIDIA/DLSS). No NVIDIA libraries or headers ship in this repository. The [dlss_wgpu integration](https://docs.rs/crate/dlss_wgpu/6.0.1) uses NGX, which may perform runtime update checks. Keep the SDK available while running.

```sh
export DLSS_SDK=/absolute/path/to/DLSS
export VULKAN_SDK=/absolute/path/to/vulkan-sdk/x86_64
export RUST_LOG=warn,lichenthrope=info
./tools/linux-dlss.sh --mode Deathmatch
LICHENTHROPE_RT=1 LICHENTHROPE_DLSS=balanced ./tools/linux-dlss.sh --mode Deathmatch
```

The helper looks for the Linux DLSS SDK in [Lichenthrope's local SDK cache](../DEVELOPMENT.md#local-dlss-builds) and Vulkan headers in `/usr/include/vulkan`. Only export the paths above if you installed them elsewhere. The prototype needs those headers. The standard game client builds without them.

The helper accepts a DLSS SDK with `include/nvsdk_ngx.h`, `lib/Linux_x86_64/libnvsdk_ngx.a` and the versioned DLSS shared library in `lib/Linux_x86_64/rel/`. It also accepts a flat SDK with `lib/libnvsdk_ngx.a` and `runtime/`, creating temporary symlinks for that invocation.

For a standard SDK layout the corresponding Cargo invocation is:

```sh
WGPU_BACKEND=vulkan LICHENTHROPE_DLSS=quality cargo run -p lichenthrope --locked --features dlss --bin lichenthrope-prototype -- --mode Deathmatch
```

Use `quality` (helper default), `balanced`, `performance`, `auto`, `dlaa` or `off`. Check for `DLSS Super Resolution enabled`. When the device reports no SR support the client requests TAA. A missing or incompatible native SDK can fail earlier, during compilation or NGX startup. Use the regular client in that case. Frame generation, Ray Reconstruction and NRD are outside this implementation.

To verify the rendered result, append `--screenshot /tmp/lichenthrope.png` to either command. On Linux with XWayland you can prefix the command with `env WINIT_UNIX_BACKEND=x11 WAYLAND_DISPLAY=`.

## Installed character data

Set `OVERGROWTH_DATA` to the local game's Data directory if automatic Steam detection fails. Character rendering reads stock OBJ faces, PHXBN joint hierarchies and weights, TGA albedo and ANM poses at runtime. Rabbit uses Turner, Mouse uses the rat rig, and Cat, Dog and Wolf use their respective stock rigs. Body vertices are skinned against interpolated rotations on the rendering side. Gameplay teams use eight repeating colors. An equipped profile tint overrides the team dye for that character. The client loads the 19 profile outfits on demand from the installed character definitions. These select their own mesh, skeleton, body morph, coat textures and fur fins. The renderer uses the first authored cloth channel or the stock Turner mask for dye. Outfits without masks use a subtler coat tint. The main menu shows the first player's selection. Changing outfits does not change gameplay collision or movement.

Campaign levels identify actors through their original level-local object numbers. The client resolves them through the chapter's script, reads their installed character definitions and applies the authored palette to the cloth, skin and fur channels. A profile selection takes priority. A changed species discards an incompatible scripted outfit. Palette variants reuse source textures while a model is visible. Scripted materials are released on a chapter change.

The client loads 84 stock clips at startup and reads additional character animations on demand for scripted scenes. Common biped motion is retargeted to the local rig. Patrols can use authored seated, wounded and sleeping poses while waiting at a point. Wolves also use their own walk and run cycles. Walk, crouch and run blends follow speed and the recorded ground distance of each actor. A two-link leg solve and toe rotation adapt standing and moving poses to nearby step and slope heights. Overhanging feet keep their authored pose. The standing grab uses paired clips. Landing during an aerial strike blends the follow-through into a crouch.

The importer converts the first `attackimpact` event and clip end into ticks, rounding up. Synchronized XML groups use the neutral same-name ANM file. These timings enter the match snapshot. Skinning, gait blending, foot placement and facial animation remain local to the renderer.

The material importer converts installed object-space normals into tangent-space textures in the bind pose. It skins the tangent frame alongside each vertex and uses the albedo alpha channel to derive a roughness texture. Outfits that define fur fins use their authored meshes, weighted to their attachment vertices and masked by `Textures/fur_fin.tga`. Where the installed mesh supplies compatible OBJ morph targets, ANM fist weights drive each hand. Blinks and the current speaker's mouth movements are approximate. This covers part of the original animation graph and shader behavior.

## Knockdowns and ragdolls

Level import measures the installed PHXBN skeletons and samples eight starting poses from idle, crouch, jump and running animations. A match stores those integer measurements in its arena. Test arenas and imported maps missing a skeleton can use approximate biped lengths. The renderer still requires the installed art.

A heavy impact can knock a survivor down. The simulation follows 25 body points plus up to seven tail links, with gravity, momentum, weighted joint constraints, knee and hock bend limits, ground friction and collisions against the arena blocks. It records positions, velocities, fractional gravity, sleep and recovery state. Bodies settle to sleep, disappear on respawn or removal, and rewind along with the actors. A survivor's movement footprint follows the pelvis through unobstructed space. Recovery waits for ground contact and selects the stock front or back get-up from the orientation of the chest.

The renderer blends into physics over 14 ticks and reconstructs the skinned pose at the original bone lengths. The death camera and armor follow that pose. This fixed-point solver approximates the original physics. Contacts use the imported collision grid. Overlapping bodies exchange impulses computed from the same pre-step joint positions. Short-lived intersections are possible. The regular character collider still handles movement and combat reach.

Run the solver and installed asset checks from the project directory.

```sh
cargo test -p lichenthrope --locked --lib ragdoll
cargo test -p lichenthrope --locked --test ragdoll -- --include-ignored
cargo test -p lichenthrope --locked --features client --bin lichenthrope-prototype installed_ -- --ignored
```

## Terrain and equipment

The scene reads the sun direction, sky rotation, brightness, tint and fog amount from the level. The skydome fades to the camera fog color near the horizon. In terrain XML the client reads the heightmap, broad color map and up to four detail layers. Detail albedo and normal textures repeat at ten-metre intervals. The dominant RGB weight selects a layer for each cell and the leftover weight selects the fourth. On maps without a weight map the closest texture hue and brightness determine the choice. The renderer adds vertex tint and mipmaps to preserve the map's large-scale coloration. A broad raised floor such as the Stucco Courtyard patio can also use its own tiled material. These approximations can show seams at material transitions. They do not modify collision or spawn geometry.

Active and reserve equipment use the installed item models. Hand and belt transforms follow the animated skeleton. The client reads the original grip and sheath clips, mirrors reserve slots and retargets the primary item track to the equipped model when the animation supplies one. Draw and drop timing comes from the gameplay cooldown. The secondary hand can still slip off a long item in poses without an authored grip.

Progression equips each armor slot individually. Wooden guards use the installed item socket poses. Chitin uses the armored cat prefab with its forearm cuffs moved down from the upper arm. Dog and Therium grey metal use the armored Turner attachments and a fitted helmet. The renderer retargets anchors and mirrored scales to each species. Actors with an aggregate armor rating and no progression build retain their eight-piece fallback. The pieces follow the skeleton during falls and recovery. Clipping is possible in tightly folded poses.
