"""Exercise the renderer with the Overdone GPU validation scenes.

Use a private network namespace and the matching local Steam data. Each case
has its own temporary write directory. No reference assets are overwritten.
"""
import argparse
import json
import re
from pathlib import Path
import os
import socket
import shlex
import tempfile

from replay import motion_commands, drive, PROJECT, FORK, instance, scenarios, pin_client
from ogmp import render_suite


def validations(build):
    # The Linux dependency bundle keeps the validation layer in a sysroot.
    prefix = build / "Dependencies/gpu/sysroot/usr"
    layer = prefix / "share/vulkan/explicit_layer.d"
    if (layer / "VkLayer_khronos_validation.json").is_file():
        os.environ.setdefault("VK_LAYER_PATH", str(layer))
        lib = str(prefix / "lib/x86_64-linux-gnu")
        os.environ["LD_LIBRARY_PATH"] = os.pathsep.join(filter(None, (lib, os.getenv("LD_LIBRARY_PATH"))))


def renderer_at_startup(game):
    # The bridge accepts TCP connections before loading the map and
    # compiling cold validation pipelines. Allow the same startup budget
    # as Instance.start(), then keep normal per-frame request deadlines.
    return game.bridge.call("status", timeout=150)["renderer"]


def check_vulkan_log(game):
    log = (Path(game.dir) / "console.log").read_text(errors="replace")
    assert "validation layer with synchronization checks" in log
    errors = [line for line in log.splitlines() if any(s in line for s in
              ("Vulkan warning", "Vulkan error", "Vulkan device lost", "the GPU stopped taking work"))]
    assert not errors, errors[:5]
    return log


def warm_level(name, tape):
    """Start directly into an existing campaign recording to hit load-time precreation."""
    game = instance.Instance(name, index=74,
                             extra_args=shlex.join(["--verify", str(tape), "--step-batch", "11"]))
    directory = Path(game.dir)
    (directory / "console.log").replace(directory / "menu.log")
    try:
        game.start(reuse_profile=True)
        assert renderer_at_startup(game) == "vulkan"
        assert game.process.wait(timeout=210) == 0
        assert not scenarios.script_errors(game)
    finally:
        game.stop()
    log = check_vulkan_log(game)
    assert "Replayed 760 ticks with matching observations" in log
    made = re.search(r"Vulkan: (\d+) of (\d+) recorded pipelines made ahead", log)
    assert made, "no precreation report"
    ready, count = map(int, made.groups())
    assert ready == count and ready > 0, made.groups()
    return {"precreated": ready}


def warm_cache(name):
    """Reopen a populated test profile. Check menu workers and joined shutdown."""
    menu = instance.Instance(name, index=73)
    directory = Path(menu.dir)
    records = Path(menu.writedir) / "Data/VulkanShaders/pipelines.txt"
    assert records.stat().st_size > 0
    (directory / "console.log").replace(directory / "cold.log")
    try:
        menu.start(reuse_profile=True)
        assert renderer_at_startup(menu) == "vulkan"
        menu.bridge.wait(lambda: menu.bridge.status()["vk_menu_warmed"], 120,
                         what="Vulkan menu pipeline warm-up")
    finally:
        menu.stop()
    assert menu.process.returncode == 0, menu.process.returncode
    assert not (Path(menu.writedir) / "vulkan_starting.txt").exists()
    log = check_vulkan_log(menu)
    matched = re.search(r"Vulkan: warming up (\d+) recorded pipelines on (\d+) threads", log)
    assert matched and "pipeline warm-up done" in log
    count, workers = map(int, matched.groups())
    assert count > 0 and 1 <= workers <= 3
    return {"warmed": count, "workers": workers}


def validate_scenes(out):
    """A hidden process for each size. No window-manager or display changes.

    Produce the film with Vulkan validation, read it back in OpenGL with a
    different job count, resolution, and frame cadence. Check through shutdown.
    """
    results = {}
    os.environ["LICH_VALIDATE_READBACK"] = "1"
    commands = out / "input.json"
    commands.write_text(json.dumps(motion_commands()))
    for name, level in render_suite.RENDER_SCENES:
        if name not in ("slaver_landing", "raider_camp"):
            continue
        size = (960, 540) if name == "slaver_landing" else (805, 483)
        tape = out / f"{name}.lct"
        args = ["--commands", commands, "--seed", 157, "--record", tape,
                "--ticks", 760, "--step-batch", 7]
        game = instance.Instance(name, index=65, width=size[0], height=size[1],
                                 keys={"renderer": "vulkan", "vk_validation": "2", "jobs": "3"},
                                 level=level, extra_args=shlex.join(map(str, args)))
        try:
            game.start()
            assert renderer_at_startup(game) == "vulkan"
            assert game.process.wait(timeout=210) == 0
            assert not scenarios.script_errors(game)
        finally:
            game.stop()
        log = check_vulkan_log(game)
        assert "Validated array, volume and BC3 texture readback" in log
        if name == "slaver_landing":
            # Exercise AngelScript string + vec3 through the real generic
            # callback. A broken stream may silently drop colors without
            # raising a script exception or changing a position checksum.
            assert "Color: vec3(0.35, 0.8, 0.35)" in log
            assert "Color: vec3(0.1, 0.8, 0.8)" in log
        assert "Recorded 760 ticks" in log
        check = drive(f"verify-{name}", ["--verify", tape, "--step-batch", 13], 1)
        assert "Replayed 760 ticks with matching observations" in check
        assert "OpenGL renderer:" in check
        results[name] = {"size": size, "cross_renderer_ticks": 760, "validation_problems": 0}
    results["slaver_landing"].update(warm_cache("slaver_landing"))
    results["slaver_landing"].update(warm_level("slaver_landing", out / "slaver_landing.lct"))
    return {"passed": len(results) == 2, "metrics": results}


def timing_window():
    """Measure actual GPU and CPU scopes, including nested draw calls."""
    name, level = next((n, level) for n, level in render_suite.RENDER_SCENES
                       if n == "slaver_landing")
    game = instance.Instance("timers_" + name, index=72, level=level,
                             keys={"renderer": "vulkan", "vk_validation": "2", "jobs": "3",
                                   "frame_timers": "1", "frame_timers_cpu": "1", "gl_debug_groups": "1"},
                             extra_args="--seed 157")
    try:
        game.start()
        bridge = game.bridge
        assert renderer_at_startup(game) == "vulkan"
        bridge.wait(lambda: bridge.status()["level_loaded"], 120, what="profiler scene")
        def sample():
            result = bridge.call("perf", enable=True, cpu_zones=True)
            if not (result["on"] and result["window_s"] >= 1 and result["frames"]):
                return None
            active = [z for z in result["zones"] if z["calls"] > 0]
            gpu = [z for z in active if not z["cpu_only"]]
            cpu = [z for z in active if z["cpu_only"]]
            if not cpu or not any(z["depth"] > 0 and z["gpu_ms"] > 0 for z in gpu):
                return None
            assert not result["job_violations"]
            return {"cpu_zones": len(cpu), "gpu_zones": len(gpu), "frames": result["frames"]}
        metrics = bridge.wait(sample, 60, what="one full window with nested GPU and CPU timings")
        assert not bridge.call("perf", enable=False)["on"]
        assert not scenarios.script_errors(game)
    finally:
        game.stop()
    check_vulkan_log(game)
    return {"passed": True, "metrics": metrics}


def check_bloom(image):
    """These lit views should have neither fully black tiles nor blank frames."""
    # A negative RCAS lobe used to reach a fractional power in tone mapping.
    # The invalid result contaminated a whole tile when bloom was enabled,
    # while Vulkan synchronization validation reported no errors.
    channels = image.convert("RGB")
    black = channels.convert("L").histogram()[0]
    pixels = image.width * image.height
    assert black < pixels // 50, f"Black bloom region ({black}/{pixels} pixels)"
    return channels


def temporal_images(ctx, backend):
    """Exercise a fixed camera, a hard cut and a return to the first view."""
    from PIL import Image, ImageChops, ImageStat

    scene = dict(render_suite.RENDER_SCENES)["slaver_landing"]
    size = (805, 483)
    diagnostics = {}

    def capture(upscaler, quality, sharpness):
        label = f"{backend}_{upscaler}_{quality}"
        keys = {"renderer": "vulkan", "vk_validation": "2", "test_start_paused": "1",
                "multisample": "1", "upscaler": str(upscaler), "upscaler_quality": str(quality),
                "temporal_aa": "1", "fsr_sharpness": str(sharpness), "jobs": "3",
                "rt_shadows": "0", "rt_gi": "0", "rt_ao": "0", "rt_reflections": "0"}
        if backend == "rr":
            keys.update(dict(rt_shadows="1", rt_gi="1", rt_ao="1", rt_reflections="1",
                             rt_light_shadows="1", rt_denoise="1", rt_nrd="0", rt_rr=str(upscaler)))
        game = render_suite._scene_instance(ctx, label, scene, keys, width=size[0], height=size[1])
        bridge = game.bridge
        assert renderer_at_startup(game) == "vulkan"
        x, y, z = bridge.me()["pos"]
        shots = []
        try:
            for i, delta in enumerate((5, -6, 5)):
                bridge.call("view", pos=[x + delta, y + 2.5, z + 5], target=[x, y + 1, z], fov=70)
                goal = bridge.status()["vk_frames"] + 48
                bridge.wait(lambda: bridge.status()["vk_frames"] >= goal, 60, what="temporal history settles")
                path = Path(ctx.out_dir) / f"{label}_{i}.png"
                render_suite._shot(game, str(path))
                with Image.open(path) as image:
                    assert image.size == size
                    small = check_bloom(image).resize((64, 40), Image.Resampling.BOX)
                    assert min(ImageStat.Stat(small).stddev) > 5, "flat output"
                    shots.append(small)
            if backend == "rr" and upscaler:
                # Replacing a feature must keep its old resources alive while the GPU drains.
                for enabled in (0, 1):
                    bridge.call("exec", target="level", code=f'SetConfigValueInt("rt_rr",{enabled});')
                    goal = bridge.status()["vk_frames"] + 12
                    bridge.wait(lambda: bridge.status()["vk_frames"] >= goal, 60, what="RR toggle")
        finally:
            game.stop()
        log = check_vulkan_log(game)
        sdk = re.findall(r"Vulkan SDK diagnostics: (\d+) NVIDIA Ray Reconstruction internal clear hazards", log)
        if sdk:
            assert backend == "rr" and upscaler
            diagnostics[label] = sum(map(int, sdk))
        if upscaler == 2:
            passes = 8 if sharpness else 7
            assert f"FSR 3.1.4 active, {passes} Vulkan compute passes" in log, "FSR did not dispatch"
            assert "FSR resolve failed" not in log
        elif upscaler == 1:
            modes = re.findall(r"DLSS active, .*ray reconstruction (true|false)", log)
            assert "DLSS resolve failed" not in log
            assert modes == (["true", "false", "true"] if backend == "rr" else ["false"]), modes
        assert "Program terminated successfully" in log, "Vulkan shutdown failed"
        return shots

    def difference(a, b):
        return round(sum(ImageStat.Stat(ImageChops.difference(a, b)).mean) / 3, 3)

    upscaler = 2 if backend == "fsr" else 1
    scaled = capture(upscaler, 1, 0.4)
    native = capture(upscaler, 0, 0.0)
    reference = capture(0, 0, 0.0)
    metrics = {}
    for name, series in (("quality", scaled), ("native", native)):
        change = difference(series[0], series[1])
        repeat = difference(series[0], series[2])
        error = max(difference(a, b) for a, b in zip(series, reference))
        metrics[name] = {"camera_cut": change, "return_error": repeat, "vs_taa": error}
        assert change > 5 and repeat < 3 and error < 5, metrics[name]
    return {"passed": True, "image_differences": metrics, "renderer_validation_problems": 0,
            "sdk_internal_clear_hazards": diagnostics}


def resize(ctx):
    """Resize only our own hidden winit surface using the in-game settings API."""
    from PIL import Image

    scene = dict(render_suite.RENDER_SCENES)["slaver_landing"]
    keys = {"renderer": "vulkan", "vk_validation": "2", "test_start_paused": "1",
            "multisample": "1", "upscaler": "2", "upscaler_quality": "1", "jobs": "3",
            "rt_shadows": "0", "rt_gi": "0", "rt_ao": "0", "rt_reflections": "0"}
    game = render_suite._scene_instance(ctx, "resize_client", scene, keys, width=935, height=561)
    bridge = game.bridge
    sizes = []
    try:
        assert renderer_at_startup(game) == "vulkan"
        for width, height, vsync in [(805, 483, 1), (1024, 600, 0), (935, 561, 0)]:
            bridge.call("exec", target="level", code=(
                f'SetConfigValueInt("screenwidth",{width});SetConfigValueInt("screenheight",{height});'
                f'SetConfigValueInt("vsync",{vsync});ReloadStaticValues();'))
            goal = bridge.status()["vk_frames"] + 18
            bridge.wait(lambda: bridge.status()["vk_frames"] >= goal, 90, what="resize settles")
            path = Path(ctx.out_dir) / f"resize_{width}.png"
            render_suite._shot(game, str(path))
            with Image.open(path) as image:
                sizes.append(image.size)
                assert image.size == (width, height), sizes
                check_bloom(image)
    finally:
        game.stop()
    log = check_vulkan_log(game)
    assert "Program terminated successfully" in log
    assert "FSR 3.1.4 active" in log and "FSR resolve failed" not in log
    chains = re.findall(r"Vulkan swapchain: (\d+x\d+), .*?format \d+, (\w+)", log)
    assert len(chains) >= 4 and any(mode.startswith("FIFO") for _, mode in chains), chains
    return {"passed": True, "sizes": sizes, "swapchains": chains, "validation_problems": 0}


def light_probes(ctx):
    """Exercise the shared raster and ray-query light field with stock coefficients."""
    from PIL import Image
    keys = {"renderer": "vulkan", "vk_validation": "2", "test_start_paused": "1",
            "multisample": "1", "tet_mesh_lighting": "1", "rt_gi": "1",
            "rt_shadows": "1", "rt_ao": "1", "rt_grass": "1", "rt_denoise": "1",
            "rt_nrd": "0", "rt_rr": "0"}
    game = render_suite._scene_instance(ctx, "probe_grid", "Data/Levels/fight_test.xml",
                                        keys, width=800, height=480)
    bridge = game.bridge
    try:
        assert renderer_at_startup(game) == "vulkan"
        bridge.wait(lambda: "GI's light probe grid" in game.log(), 90, what="probe grid publication")
        bridge.wait(lambda: bridge.status()["vk_last_trace_gi"], 60, what="traced GI")
        status = bridge.status()
        assert status["vk_problems"] == 0
        path = Path(ctx.out_dir) / "grid.png"
        render_suite._shot(game, str(path))
        with Image.open(path) as image:
            assert image.size == (800, 480)
            assert max(hi - lo for lo, hi in image.convert("RGB").getextrema()) > 40
    finally:
        game.stop()
    log = check_vulkan_log(game)
    match = re.search(r"Light probes: (\d+) samples, (\d+) tetrahedra", log)
    grid = re.search(r"GI's light probe grid (\d+)x(\d+)x(\d+) \((\d+) probes\)", log)
    assert match and grid and grid[4] == match[1]
    samples, tetrahedra = map(int, match.groups())
    assert samples > 4 and tetrahedra > 0
    return {"passed": True, "samples": samples, "tetrahedra": tetrahedra,
            "dimensions": list(map(int, grid.groups()[:3])), "validation_problems": 0}


def generated_field(ctx):
    """Confirm both gameplay and the Escape menu replace the loading image."""
    from PIL import Image, ImageChops, ImageStat
    from ogmp.party_suite import _code, _main_play, _ready

    level = "Data/Levels/_gen/v1_f200_d171dc2139beaebf_b27175ad44c41a25.xml"
    game = ctx.instance("field", width=960, height=540, keys={
        "renderer": "opengl", "player_invincible": "true", "gl_debug": "true",
    })
    bridge = game.bridge

    def center(name):
        path = Path(ctx.out_dir) / (name + ".png")
        assert game.capture(str(path)), path
        with Image.open(path) as image:
            # Exclude corner timers, loading tips and performance counters.
            w, h = image.size
            return image.convert("RGB").crop((w // 4, h // 4, w * 3 // 4, h * 3 // 4))

    def in_lobby():
        status = bridge.status()
        return status["online"]["lobby_waiting"] and not status["level_loaded"]

    def menu_contrast(image):
        # Black buttons cover the middle of the field. Compare with both sides
        # so a black frame can't pass, regardless of the font or cursor position.
        gray = image.convert("L")
        width, height = gray.size
        middle = gray.crop((width // 4, 0, 3 * width // 4, height))
        buttons = sum(middle.histogram()[:24])
        sides = sum(gray.histogram()[:24]) - buttons
        return (buttons - sides) / (middle.width * height)

    changes = []
    menu_changes = []
    try:
        _main_play(game)
        for attempt in ("cold", "reload"):
            start = len(game.log())
            _code(game, f'LobbySetSelection("survival","","{level}",false);StartSelectedLobbyMap();')
            _ready(game, level)
            bridge.wait(lambda: "accepted first frame after loading overlay" in game.log()[start:],
                        90, what="first unobscured frame")
            before = center(attempt + "-spawn")
            at = bridge.status()["game_time"]
            bridge.hold(steps=220, up=1.0)
            bridge.wait(lambda: bridge.status()["game_time"] >= at + 1.3, 90, what="walk forward")
            bridge.release_all()
            walking = center(attempt + "-walk")
            change = ImageStat.Stat(ImageChops.difference(before, walking)).mean
            changes.append(round(sum(change) / 3, 2))
            assert changes[-1] > 5, f"stale gameplay image on {attempt}: {changes}"

            bridge.call("key", key="Escape")
            bridge.wait(lambda: 0 in bridge.status()["open_menu_players"], 20, what="pause menu")
            background = menu_contrast(walking)

            def menu_visible():
                delta = menu_contrast(center(attempt + "-pause")) - background
                return delta if delta > 0.3 else None

            visible = bridge.wait(menu_visible, 15, step=0.2, what="pause buttons visible over the field")
            menu_changes.append(round(visible, 3))
            bridge.call("key", key="Escape")
            bridge.wait(lambda: not bridge.status()["open_menu_players"], 20, what="resume")
            bridge.wait(lambda: menu_contrast(center(attempt + "-resume")) < background + 0.15,
                        15, step=0.2, what="field visible after resume")
            log = game.log()[start:]
            assert log.count("Natural sky baked on ") == 1, "expected one sky bake per load"
            assert not re.search(r"should be preloaded.*#FLOWER_", log), "late terrain shader"
            assert "presentation failed" not in log and "OpenGL Error:" not in log
            if attempt == "cold":
                _code(game, "LobbyEndGame();", "level")
                bridge.wait(in_lobby, 60, what="return to lobby")
    finally:
        game.stop()
    return {"passed": True, "image_differences": changes, "pause_contrast": menu_changes}


def exercise(out, cases):
    instance.RUN_DIR = str(out)
    validations(Path(os.environ.get("OVERDONE_BUILD", FORK / "Build")).resolve())
    for name in cases:
        directory = out / name
        directory.mkdir()
        context = scenarios.Context(str(directory))
        try:
            if name in ("fsr", "dlss", "rr"):
                result = temporal_images(context, name)
            elif name == "probes":
                result = light_probes(context)
            elif name == "field":
                result = generated_field(context)
            elif name == "resize":
                result = resize(context)
            elif name == "timers":
                result = timing_window()
            elif name == "validation":
                result = validate_scenes(directory)
            else:
                result = render_suite.vk_ray_tracing(context, nrd=(name == "nrd"))
            print(name, json.dumps(result, sort_keys=True), flush=True)
            if not result["passed"]:
                raise RuntimeError(f"Failed {name} renderer test")
        finally:
            context.close()


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("cases", choices=("nrd", "builtin", "validation", "timers", "fsr", "dlss", "rr", "resize", "probes", "field"), nargs="+")
    args = parser.parse_args()
    if {name for _, name in socket.if_nameindex()} != {"lo"}:
        parser.error("Start in an isolated network namespace with loopback up")
    out = Path(tempfile.mkdtemp(dir=PROJECT / "target", prefix="render-"))
    print("Testing rendering in", out, flush=True)
    pin_client(out)
    exercise(out, args.cases)
