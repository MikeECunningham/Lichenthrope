"""Render identical views through Overdone's test bridge using both builds."""
import json
import os
from pathlib import Path
import sys
import subprocess
import shlex
import time

import sdk

PROJECT = Path(__file__).resolve().parents[1]
FORK = sdk.reference().resolve()
BUILD = Path(os.environ.get("OVERDONE_BUILD", FORK / "Build")).resolve()
SEEDED = "--seeded" in sys.argv
LEVEL_CLOCK = "--level-clock" in sys.argv
TERRAIN = "--terrain" in sys.argv
FIXED = "--fixed-phase" in sys.argv or LEVEL_CLOCK
if FIXED and not SEEDED:
    raise SystemExit("--fixed-phase requires --seeded")
OUTPUT = PROJECT / "target" / ("fixed-phase" if FIXED else "seeded" if SEEDED else "compare")
if LEVEL_CLOCK:
    OUTPUT = PROJECT / "target" / "level-clock"
if TERRAIN:
    OUTPUT = OUTPUT / "terrain"
OUTPUT = Path(os.environ.get("LICH_COMPARE_OUTPUT", OUTPUT)).resolve()
OUTPUT.mkdir(parents=True, exist_ok=True)
sys.path.insert(0, str(FORK / "Tools"))
os.environ["OGMP_WORKDIR"] = str(FORK)
from ogmp import instance, render_suite
from ogmp.scenarios import wait_loaded, script_errors

instance.RUN_DIR = str(OUTPUT)
level = "Data/Levels/Project60/4_red_hills.xml" if TERRAIN else render_suite.RENDER_SCENES[0][1]


def run(name, game):
    os.environ["OGMP_EXE"] = str(game)
    session = instance.Instance(name, index=71, width=1280, height=720, level=level,
                                extra_args="--seed 2718" if SEEDED and name == "rust" else "",
                                keys={"test_start_paused": "1", "limit_fps_in_game": "false"})
    try:
        session.start()
        wait_loaded(session)
        time.sleep(6)
        pause = session.bridge.status()
        assert pause["paused"], f"{name} never paused at level start"
        pos = session.bridge.me()["pos"]
        assert not script_errors(session), script_errors(session)
        state = session.bridge.state()
        actors = [(c["id"], c["pos"], c["controlled"]) for c in state]
        if LEVEL_CLOCK and not TERRAIN:
            # A display-only hide written to the world used to put these
            # props at y=-999999 even when the skeleton was in the frame.
            worn = [m for c in state if c["controlled"] for m in c["armor_attachments"]]
            assert worn, "missing player attachment"
            for prop in worn:
                assert prop["fit_valid"] and prop["fit_error"] < 0.05, prop
        (OUTPUT / (name + ".json")).write_text(json.dumps(actors, indent=2))
        for view, cam, target in render_suite.VIEWS:
            offset = lambda delta: [v + d for v, d in zip(pos, delta)]
            phase = {"interp_phase": 0.5} if FIXED else {}
            reply = session.bridge.call("view", pos=offset(cam), target=offset(target), fov=70., **phase)
            if FIXED:
                assert reply.get("interp_phase") == 0.5, reply
                if LEVEL_CLOCK:
                    assert reply["game_time"] == 0.0, reply
                print(name, view, "game time", reply["game_time"], "phase", reply["interp_phase"])
            time.sleep(1.5)
            dest = OUTPUT / f"{name}-{view}.png"
            dest.unlink(missing_ok=True)
            assert session.capture(str(dest))
            status = session.bridge.status()
            assert status["paused"] and status["game_time"] == pause["game_time"], (
                name, view, "game clock advanced", pause["game_time"], status["game_time"])
            print(dest, flush=True)
    finally:
        session.stop()
    assert session.process.returncode == 0
    if TERRAIN and name == "rust":
        log = (Path(session.dir) / "console.log").read_text(errors="replace")
        assert log.count("Calculating detail textures.") == 1
        assert "Got invalid mod id" not in log
        assert not (Path(session.writedir) / "__weights.png").exists()


def original():
    # The unmodified test_start_paused sets a request but never commits it.
    # Apply the same pause fix to a temporary reference object. The control
    # retains the original engine loop, animation, physics and gameplay.
    # Override its clock-selected srand argument in this test link only.
    cmd = shlex.split((BUILD / "CMakeFiles/Overgrowth.dir/link.txt").read_text())
    cmd = [a for a in cmd if not a.startswith("-Wl,--dependency-file=")]
    exe = OUTPUT / "control-game"
    cmd[cmd.index("-o")+1] = str(exe)
    shim = OUTPUT / "seed.c"
    shim.write_text("void __real_srand(unsigned); void __wrap_srand(unsigned seed) { __real_srand(2718); }")
    obj = OUTPUT / "seed.o"
    subprocess.run(["cc", "-c", str(shim), "-o", str(obj)], check=True)
    def compile_fixture(relative, patch):
        src = FORK / "Source" / relative
        opts = []
        for line in (BUILD / "CMakeFiles/Overgrowth.dir/flags.make").read_text().splitlines():
            key, _, value = line.partition(" = ")
            if key in ("CXX_DEFINES", "CXX_INCLUDES", "CXX_FLAGS"):
                opts.extend(shlex.split(value))
        test = OUTPUT / src.name
        test.write_text(patch(src.read_text()))
        target = test.with_suffix(".o")
        subprocess.run([cmd[0], *opts, "-iquote", str(src.parent), "-c",
                        str(test), "-o", str(target)], cwd=BUILD, check=True)
        idx, = [i for i, arg in enumerate(cmd) if arg.endswith("/Source/" + relative + ".o")]
        cmd[idx] = str(target)

    def commit_pause(source):
        marker = 'if (!waiting_for_input_ && config["test_start_paused"].toNumber<bool>()) {'
        assert source.count(marker) == 1
        pos = source.index("user_paused = true;", source.index(marker)) + len("user_paused = true;")
        source = source[:pos] + " CommitPause();" + source[pos:]
        if LEVEL_CLOCK:
            # Native loading normally adds wall time to animation time.
            # Start both builds at the same level-relative instant. Keep
            # the original clock available independently via --fixed-phase.
            reset = "ClearLoadedLevel();\n            forced_split_screen_mode = kForcedModeNone;"
            increment = "game_timer.game_time += game_timer.timestep;"
            assert source.count(reset) == source.count(increment) == 1
            source = source.replace(reset, reset + "\n            game_timer.game_time = 0.0f; game_timer.frame_count = 0;")
            source = source.replace(increment, "/* Freeze the game clock during asset loading. */")
        return source

    compile_fixture("Main/engine.cpp", commit_pause)
    if FIXED:
        from native import view_fixture
        compile_fixture("Testing/test_bridge.cpp", view_fixture.patch)
    if SEEDED:
        cmd += ["-Wl,--wrap=srand", str(obj)]
    subprocess.run(cmd + ["-s"], cwd=BUILD, check=True)
    return exe


if "--reuse-reference" not in sys.argv:
    reference = original()
    run("overdone", reference)
    run("control", reference)
if "--reference-only" not in sys.argv:
    profile = "release" if "--release" in sys.argv else "debug"
    port = Path(os.environ.get("LICH_COMPARE_CLIENT", PROJECT / f"target/{profile}/lichenthrope-client"))
    run("rust", port.resolve())
    for name in ("control", "rust"):
        assert (OUTPUT / "overdone.json").read_bytes() == (OUTPUT / (name+".json")).read_bytes(), "initial actors differ"
    # Use the same per-view noise envelope as the native render regression suite.
    noise = {}
    shots = {}
    for view, _, _ in render_suite.VIEWS:
        noise[view] = render_suite._compare(str(OUTPUT / f"overdone-{view}.png"),
                                         str(OUTPUT / f"control-{view}.png"), str(OUTPUT / f"baseline-diff-{view}.png"))
        shots[view] = str(OUTPUT / f"rust-{view}.png")
        (OUTPUT / f"{view}.png").write_bytes((OUTPUT / f"overdone-{view}.png").read_bytes())
    (OUTPUT / "noise.json").write_text(json.dumps(noise))
    render_suite.REFS = str(OUTPUT)
    results, failures = {}, []
    render_suite._judge(shots, str(OUTPUT), results, failures)
    print(json.dumps({"original_variation": noise, "rust_vs_original": results}, indent=2))
    assert not failures, failures
