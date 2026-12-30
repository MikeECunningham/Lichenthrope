"""Compare release clients on the same scene, paused and running.

The two clients run in reverse order on the second pass. Each uses its usual
replay behavior. Validation, VSync and ray tracing are off. Each result
includes the renderer's own timings and an independent elapsed time per frame.
Keep the GPU idle during the measurement.
"""
import argparse
import json
import os
from pathlib import Path
import re
import shlex
import socket
from statistics import mean
import tempfile
import time

from render import instance, renderer_at_startup, render_suite, scenarios
from replay import CLIENT, FORK, PROJECT
from ogmp.mode_settings_suite import ARENA_MAP, _code, _main_play, _probe, _ready, _rows


def deathmatch(context, name, settings, width, height, bots):
    game = context.instance(name, width=width, height=height,
                            keys=dict(settings, limit_fps_in_game="false", vsync="0"))
    _main_play(game)
    _code(game, f'LobbySetSelection("deathmatch","","{ARENA_MAP}",false);'
                'LobbySetModeSetting("og-online-deathmatch.ffa",1);'
                'LobbySetModeSetting("og-online-deathmatch.limit",0);'
                'LobbySetModeSetting("og-online-deathmatch.lives",0);'
                + 'LobbyAddBot();' * bots)
    if len(_rows(game)) != bots + 1:
        raise RuntimeError("The requested roster did not fit in the lobby")
    _code(game, "LobbyStart();")
    _ready(game, ARENA_MAP)
    # A loaded world can still have all seats on a single staging point.
    # Wait for both clients to assign starts before freezing the view.
    game.bridge.call("view", clear=True)

    def started():
        status = game.bridge.status()
        score = status["match_score"]
        return (status["game_time"] >= 1 and score.get("live")
                and len(score.get("rows", ())) == bots + 1)

    game.bridge.wait(started, 30, step=.02, what="fighters deployed")
    return game


GENERATED = re.compile(r"Data/Levels/_gen/v1_(?:[af][2-8][0234][01]|l[0-8])_[0-9a-f]{16}_[0-9a-f]{16}\.xml")


def generated_map(context, name, settings, width, height, path, survival, wave_seed):
    game = context.instance(name, width=width, height=height,
                            keys=dict(settings, limit_fps_in_game="false", vsync="0"))
    _main_play(game)
    arena = path == "@generate:arena" or path.startswith("Data/Levels/_gen/v1_a")
    mode, campaign = ("com-wolfire-arena", "com-wolfire-arena") if arena else ("freeplay", "")
    if survival is not None:
        mode, campaign = "survival", ""
    _code(game, f'LobbySetSelection("{mode}","{campaign}","{path}",false);')
    if survival is not None:
        _code(game, f'LobbySetModeSetting("survival_seed",{wave_seed});' + 'LobbyAddBot();' * survival)
        if _probe(game, 'LobbyGetModeSetting("survival_seed")') != str(wave_seed):
            raise RuntimeError("The lobby did not apply the requested Survival seed")
    # Measure lobby launch separately from the warm, fixed-camera samples.
    # Procedural generation, physics construction and navigation all happen
    # before the first playable frame.
    start = time.perf_counter()
    _code(game, "LobbyStart();")
    _ready(game, "Data/Levels/_gen/")
    elapsed = time.perf_counter() - start
    status = game.bridge.status()
    actual = status["level"]
    if not GENERATED.fullmatch(actual) or (not path.startswith("@") and actual != path):
        raise RuntimeError(f"Expected {path}, loaded {actual}")
    if survival is not None and len(status["online"]["players"]) != survival + 1:
        raise RuntimeError("Survival started with a different roster")
    return game, actual, elapsed


def require_rendered_scene(game):
    # The swap chain continues to present even when required programs are
    # missing. Counting those frames would reward rendering an empty scene.
    failures = ("no SPIR-V build of ", "SPIR-V program ", "Vulkan device lost",
                "the GPU stopped taking work")
    with (Path(game.dir) / "console.log").open(errors="replace") as log:
        for line in log:
            if any(reason in line for reason in failures):
                raise RuntimeError(f"Incomplete render in {game.dir}: {line.strip()}")


def sample(bridge, game, camera, paused, windows, renderer="vulkan"):
    bridge.call("view", **camera, pause=paused)
    counter = "vk_frames" if renderer == "vulkan" else "dx_frames"
    start_frame = bridge.status()[counter]
    bridge.wait(lambda: bridge.status()[counter] >= start_frame + 250, 120,
                what="scene and shader warmup")
    # Leave at least two complete timer windows after a change of pause state.
    time.sleep(2.25)
    require_rendered_scene(game)
    start = bridge.status()
    t0 = time.perf_counter()
    metrics = render_suite._sample(game, windows)
    end = bridge.status()
    elapsed = time.perf_counter() - t0
    require_rendered_scene(game)
    frames = end[counter] - start[counter]
    if end["renderer"] != renderer:
        raise RuntimeError("Renderer changed during the sample")
    if renderer != "vulkan" and end["dx_problems"]:
        raise RuntimeError(f"DirectX reported {end['dx_problems']} problems during launch or playback")
    simulated = end["game_time"] - start["game_time"]
    if start["paused"] != paused or end["paused"] != paused:
        raise RuntimeError("The pause state changed during the sample")
    if paused and simulated != 0:
        raise RuntimeError(f"World advanced by {simulated}s in a paused view")
    if not paused and not .90 < simulated / elapsed < 1.10:
        raise RuntimeError(f"Expected real time, simulated {simulated}s in {elapsed}s")
    if frames <= 0 or not metrics["frame_ms"]:
        raise RuntimeError("Frame counters or renderer timestamps unavailable")
    return dict(metrics, frames=frames, elapsed=elapsed, simulated=simulated,
                elapsed_ms_per_frame=1000 * elapsed / frames)


def compare(out, level, windows, width, height, bots, baseline=None, renderer="vulkan",
            survival=None, seed=None, wave_seed=157):
    instance.RUN_DIR = str(out)
    reference = baseline.resolve() if baseline else (
        Path(os.getenv("OVERDONE_BUILD", FORK / "Build")) / "OvergrowthOnline.bin.x86_64"
    )
    reference_name = "Baseline" if baseline else "Overdone"
    if not reference.is_file() or not CLIENT.is_file():
        raise FileNotFoundError(f"Build both {reference} and {CLIENT} first")
    if reference.samefile(CLIENT):
        raise ValueError("Choose two distinct executable files to compare")
    if seed is not None:
        # A generated map filename fixes terrain and placements only. Gameplay
        # and the Survival director have their own random streams.
        extra = os.environ.get("OGMP_EXTRA", "")
        if "--seed" in shlex.split(extra):
            raise ValueError("Specify --seed in only one place")
        os.environ["OGMP_EXTRA"] = f"{extra} --seed {seed}".strip()
    settings = dict(renderer=renderer, vk_validation="0", test_start_paused="1",
                    jobs="3", frame_timers="1", multisample="1", rt_gi="0",
                    rt_ao="0", rt_shadows="0", rt_reflections="0", rt_rr="0")
    generated = level.startswith(("@generate:", "Data/Levels/_gen/"))
    if bots or generated:
        # A kill on the idle camera owner triggers a 0.7 second slow motion
        # cut. Keep the observer alive while the actual fighters take damage.
        settings["player_invincible"] = "true"
    camera = None
    results = []
    loads = []
    # Each engine owns an isolated window. Only Overdone needs the SDL shim.
    os.environ["LICH_TEST_HIDE_WINDOW"] = "1"
    os.environ.pop("LICH_CHECK_CULLING", None)
    os.environ.pop("LICH_CHECK_PLACEMENTS", None)
    for run, binary in enumerate((reference, CLIENT, CLIENT, reference)):
        original = binary == reference
        name = reference_name if original else "Lichenthrope"
        needs_sdl = original and baseline is None
        os.environ.update(OGMP_EXE=str(binary), OGMP_WINDOW_ISOLATION="1" if needs_sdl else "0")
        context = scenarios.Context(str(out))
        try:
            label = f"{run}-{name}"
            if bots:
                game = deathmatch(context, label, settings, width, height, bots)
            elif generated:
                # A generator card rolls a new seed. Replay the first recipe
                # by its complete filename for every subsequent run.
                game, level, elapsed = generated_map(
                    context, label, settings, width, height, level, survival, wave_seed)
                loads.append(dict(client=name, seconds=elapsed))
                print(name, level, f"ready in {elapsed:.3f} s", flush=True)
            else:
                game = render_suite._scene_instance(context, label, level, settings,
                                                     width=width, height=height)
            if renderer_at_startup(game) != renderer:
                raise RuntimeError(f"{name} fell back to a different renderer")
            if seed is not None:
                log = (Path(game.dir) / "console.log").read_text(errors="replace")
                actual = re.findall(r"Timeline [^\n]+ seed (\d+)", log)
                if not actual or int(actual[-1]) != seed:
                    raise RuntimeError(f"Expected gameplay seed {seed}, got {actual[-1:]}")
            if camera is None:
                if bots:
                    positions = [c["pos"] for c in game.bridge.state()]
                    x, y, z = map(mean, zip(*positions))
                    radius = max(5, max(((i-x)**2 + (k-z)**2)**.5 for i, _, k in positions))
                    camera = dict(pos=[x, y + 1.5 * radius, z + radius],
                                  target=[x, y + 1, z], fov=70)
                elif generated:
                    x, y, z = game.bridge.me()["pos"]
                    target = [x*.8, y+1, z*.8] if abs(x)+abs(z) > 10 else [x, y+1, z-8]
                    camera = dict(pos=[x+1, y+3, z+2], target=target, fov=70)
                else:
                    x, y, z = game.bridge.me()["pos"]
                    camera = dict(pos=[x + 5, y + 2.5, z + 5], target=[x, y + 1, z], fov=70)
            for phase in ("paused", "active"):
                values = sample(game.bridge, game, camera, phase == "paused", windows, renderer)
                if bots:
                    values["score"] = game.bridge.status()["match_score"]
                    if not values["score"]["live"] or len(values["score"]["rows"]) != bots + 1:
                        raise RuntimeError("Deathmatch stopped during timing")
                results.append(dict(client=name, phase=phase, **values))
                print(name, phase, values["frames"], "frames,", values["frame_ms"], "ms",
                      f"({values['elapsed_ms_per_frame']:.3f} ms from wall clock)", flush=True)
        finally:
            context.close()
    report = dict(level=level, bots=bots, survival=survival, camera=camera, size=[width, height],
                  seed=seed, survival_seed=wave_seed if survival is not None else None,
                  executables={reference_name: str(reference), "Lichenthrope": str(CLIENT)},
                  settings=settings, runs=results)
    if loads:
        report["loads"] = loads
    (out / "timing.json").write_text(json.dumps(report, indent=2))
    for phase in ("paused", "active"):
        for name in (reference_name, "Lichenthrope"):
            runs = [r for r in results if r["client"] == name and r["phase"] == phase]
            print(phase, name, f"{mean(r['elapsed_ms_per_frame'] for r in runs):.3f} ms/frame")


if __name__ == "__main__":
    scenes = dict(render_suite.RENDER_SCENES)
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--baseline", type=Path, metavar="CLIENT",
                        help="Compare an earlier Lichenthrope executable against the current client")
    selection = parser.add_mutually_exclusive_group()
    selection.add_argument("--scene", choices=scenes, default="slaver_landing")
    selection.add_argument("--deathmatch", type=int, metavar="BOTS",
                           help="Run a local free-for-all on Magma Arena with this many bots")
    selection.add_argument("--generated", metavar="MAP",
                           help="arena, field, land, land0 through land8 or a generated level path")
    parser.add_argument("--renderer", default="vulkan", choices=("vulkan", "d3d11", "d3d12"))
    parser.add_argument("--survival", type=int, metavar="BOTS",
                        help="Play Survival on --generated with this many allied bots")
    parser.add_argument("--seed", type=int, help="Fix the gameplay seed for two Lichenthrope builds")
    parser.add_argument("--survival-seed", type=int, default=157, help="Survival director seed (default 157)")
    parser.add_argument("--windows", type=int, default=6, help="one-second samples per view")
    parser.add_argument("--width", type=int, default=1920)
    parser.add_argument("--height", type=int, default=1080)
    args = parser.parse_args()
    if {name for _, name in socket.if_nameindex()} != {"lo"}:
        parser.error("Run with only the loopback interface visible")
    if min(args.windows, args.width, args.height) < 1:
        parser.error("Expected a positive sample count and dimensions")
    if args.seed is not None and (not args.baseline or not 0 <= args.seed <= 0xffff_ffff):
        parser.error("--seed requires --baseline and an unsigned 32-bit gameplay seed")
    if not 1 <= args.survival_seed <= 0x7fff_ffff:
        parser.error("Survival seed must be in 1..2147483647")
    if args.deathmatch is not None and args.deathmatch < 1:
        parser.error("Deathmatch needs at least one opponent")
    if args.renderer != "vulkan" and not args.baseline:
        parser.error("Use --baseline and LICH_TEST_CLIENT to select two Windows clients")
    if args.survival is not None and (not args.generated or not 0 <= args.survival <= 31):
        parser.error("Use --survival with --generated and 0 to 31 bots")
    root = Path(os.environ.get("LICH_TEST_RUN_DIR", PROJECT / "target"))
    root.mkdir(parents=True, exist_ok=True)
    directory = Path(tempfile.mkdtemp(dir=root, prefix="comparison-"))
    print("Comparing clients in", directory, flush=True)
    level = ARENA_MAP if args.deathmatch else scenes[args.scene]
    if args.generated is not None:
        if re.fullmatch(r"arena|field|land[0-8]?", args.generated):
            level = "@generate:" + args.generated
        elif GENERATED.fullmatch(args.generated):
            level = args.generated
        else:
            parser.error("Expected arena, field, land, land0 through land8 or a generated level path")
    compare(directory, level, args.windows, args.width, args.height, args.deathmatch or 0,
            args.baseline, args.renderer, args.survival, args.seed, args.survival_seed)
