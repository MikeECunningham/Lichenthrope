"""Record a real match in a moved Linux install and replay in both builds."""
import argparse
import json
import os
from pathlib import Path
import shutil
import socket
import subprocess
import sys
import tempfile

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import stage
from replay import FORK, PROJECT, drive, instance, motion_commands, pin_client
from match_replay import LEVEL


def installed_rules(output, reverse):
    """Independently installed folders must still resolve the same manifest IDs."""
    mods = []
    names = ["01_local", "99_local"]
    if reverse:
        names.reverse()
    for name, identity in zip(names, ["session-rules", "portable-rules"]):
        path = output / ("renamed" if reverse else "installed") / name
        if not path.exists():
            shutil.copytree(FORK / "test/mods/session-rules", path)
            if identity != "session-rules":
                manifest = path / "mod.xml"
                manifest.write_text(manifest.read_text().replace("session-rules", identity)
                                    .replace("Session rules test", "Portable rules test"))
                images = path / "Data/Images"
                (images / "session-rules.png").rename(images / f"{identity}.png")
        mods.append(str(path))
    return mods


def exercise(output, folder):
    binary = folder / stage.BINARY
    stage.readelf(binary)
    for name, original in {
        "AngelScript.txt": "language/LICENSE",
        "BULLET-LICENSE.txt": "BULLET-LICENSE.txt",
        "TINYXML-LICENSE.txt": "TINYXML-LICENSE.txt",
        "JSONCPP-LICENSE.txt": "game/JSONCPP-LICENSE.txt",
        "VMA-LICENSE.txt": "game/VMA-LICENSE.txt",
    }.items():
        assert (folder / "notices" / name).read_bytes() == (stage.HERE / original).read_bytes()
    expected = set(stage.runtime_files(FORK))
    actual = {path.relative_to(folder) for path in (folder / "Data").rglob("*") if path.is_file()}
    assert expected == actual, (expected - actual, actual - expected)
    assert (folder / "PLAY.md").read_bytes() == (stage.HERE / "PLAY.md").read_bytes()
    # Validate the existing-folder guard before it can invoke Cargo.
    try:
        stage.package(folder)
    except subprocess.CalledProcessError:
        pass
    else:
        raise AssertionError("existing install would be replaced")
    for key in ("LD_LIBRARY_PATH", "LD_PRELOAD", "OVERDONE_SOURCE", "OVERDONE_BUILD", "NRD_SDK"):
        os.environ.pop(key, None)
    instance.RUN_DIR = str(output)
    os.environ["OGMP_EXE"] = str(binary)
    os.environ["OGMP_WORKDIR"] = str(folder)
    tape, commands = output / "moved game.lct", output / "commands.json"
    commands.write_text(json.dumps(motion_commands()))
    opts = ["--match", "survival", "--players", 2, "--bots", 1, "--seed", 157,
            "--commands", commands, "--record", tape, "--ticks", 960, "--step-batch", 7]
    log = drive("staged-record", opts, 2, LEVEL, mods=installed_rules(output, False))
    assert "Unable to stream data from file" not in log, "Empty initial soundtrack buffer"
    assert "Got invalid mod id" not in log, "Terrain was cached before its owning mod was known"
    assert "Saving detail texture weights __weights.png" not in log
    assert not (output / "staged-record/writedir/__weights.png").exists()
    assert "Recorded 960 ticks" in log and "Started survival with 2 command seats" in log, log[-1300:]
    assert "Adding data path " + str(FORK) + "/" not in log
    print("Recorded 960 ticks from the standalone game folder")
    verify = ["--verify", tape, "--step-batch", 17, "--rollback-check", "267:12:53"]
    builds = [("staged", 4)]
    software = folder / stage.SOFTWARE
    if software.exists():
        stage.readelf(software)
        assert software.read_bytes() != binary.read_bytes(), "duplicate game executable"
        builds.append(("software", 3))
    builds.append(("development", 1))
    for which, workers in builds:
        if which == "software":
            os.environ["OGMP_EXE"] = str(software)
        elif which == "development":
            os.environ["OGMP_WORKDIR"] = str(FORK)
            pin_client(output)
        args = [*verify, "--disable-rendering"] if which == "software" else verify
        log = drive(which + "-verify", args, workers, mods=installed_rules(output, True),
                    timeout=600 if which == "software" else 180)
        assert "Replayed 960 ticks with matching observations" in log, log[-1300:]
        print(f"Replayed with rollback in {which} build with {workers} worker" + ("s" if workers != 1 else ""))


def check_files():
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp).resolve()
        subprocess.run(["git", "init", "-q", root], check=True)
        for name in ("Data/Scripts/lobby.as", "Data/BlenderScript/tool.py", "Data/Models/private.obj"):
            dest = root / name
            dest.parent.mkdir(parents=True)
            dest.touch()
        subprocess.run(["git", "-C", root, "add", "Data"], check=True)
        (root / "Data/Scripts/local.as").touch()
        assert list(stage.runtime_files(root)) == [Path("Data/Scripts/lobby.as")]
        link = root / "Data/Scripts/lobby.as"
        link.unlink()
        link.symlink_to("local.as")
        try:
            list(stage.runtime_files(root))
        except ValueError:
            return
        raise AssertionError("followed a symlink while collecting assets")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path, nargs="?", default=PROJECT / "target/Lichenthrope")
    args = parser.parse_args()
    if {name for _, name in socket.if_nameindex()} != {"lo"}:
        parser.error("run in a private network namespace with only loopback enabled")
    check_files()
    output = Path(tempfile.mkdtemp(prefix="stage-", dir=os.environ.get("LICH_TEST_RUN_DIR", PROJECT / "target")))
    print("Stage test directory", output)
    exercise(output, args.folder.resolve())
