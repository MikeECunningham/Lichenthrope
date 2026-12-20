"""Compare parallel and serial bakes, cached tiles, and a modified override."""
import os
from pathlib import Path
import re
import shlex
import shutil
import socket
import struct
import tempfile

from replay import PROJECT, drive, instance, pin_client, scenarios

LEVEL = "Data/Levels/Project60/4_red_hills.xml"
GRID = "Cache/Navigation/*/Project60/4_red_hills.play.*.nav"


def signature(text):
    match = re.search(r"AI navigation (\d+) tiles ([0-9a-f]{64})", text)
    assert match and int(match[1]) > 0, text[-1800:]
    return match[2]


def change_walkability(copy):
    data = bytearray(copy.read_bytes())
    # MSET v1 has a 40-byte header. Skip the first tile reference and
    # byte length, the 100-byte DNAV v7 header and the vertex array.
    magic, version, count = struct.unpack_from("<III", data)
    assert magic == int.from_bytes(b"MSET") and version == 1 and count > 0
    magic, version, *_, polys, vertices = struct.unpack_from("<8I", data, 48)
    assert magic == int.from_bytes(b"DNAV") and version == 7 and polys > 0
    data[48 + 100 + vertices * 12 + 28] ^= 1
    copy.write_bytes(data)


def exercise(output):
    tape = output / "run.lct"
    text = drive("build", ["--record", tape, "--match", "survival", "--seed", 157,
                           "--ticks", 121, "--step-batch", 7], 2, LEVEL)
    baseline = signature(text)
    root = output / "build/writedir"
    source, = root.glob(GRID)
    assert "Cached generated navigation" in text, text[-1800:]
    assert not (root / "Data/Temp/navmesh.obj").exists()
    assert not (root / "Data/LevelNavmeshes/Project60/4_red_hills.nav.zip").exists()
    serial = drive("serial", ["--verify", tape, "--step-batch", 11], 0)
    assert signature(serial) == baseline and "Replayed 121 ticks with matching observations" in serial
    other, = (output / "serial/writedir").glob(GRID)
    assert other.name == source.name and other.read_bytes() == source.read_bytes()
    print("Parallel and serial builds produced byte-identical navigation data")
    for modify in (False, True):
        case = "different" if modify else "reload"
        client = instance.Instance(case, index=65, keys={"jobs": "4"},
                                   extra_args=shlex.join(["--verify", str(tape), "--step-batch", "12"]))
        client.prepare()
        cache = Path(client.writedir) / source.relative_to(root)
        shutil.copytree(source.parent, cache.parent)
        if modify:
            change_walkability(cache)
        try:
            client.start(reuse_profile=True)
            result = client.process.wait(timeout=180)
            assert not scenarios.script_errors(client)
        finally:
            client.stop()
        log = (Path(client.dir) / "console.log").read_text(errors="replace")
        assert "Reused local navigation" in log, log[-1800:]
        if modify:
            assert result != 0 and signature(log) != baseline and "Desync at tick 0." in log, log[-2000:]
            print("A changed polygon in the local cache was detected on the first tick")
        else:
            assert result == 0 and signature(log) == baseline, log[-2000:]
            assert "Replayed 121 ticks with matching observations" in log
            print("The generated mesh and reloaded mesh matched")


if __name__ == "__main__":
    if {name for _, name in socket.if_nameindex()} != {"lo"}:
        raise SystemExit("Run this test in a network namespace with only loopback.")
    work = Path(tempfile.mkdtemp(dir=PROJECT / "target", prefix="replay-nav-"))
    print("Navigation comparison in", work)
    pin_client(work)
    instance.RUN_DIR = str(work)
    os.environ["LICH_TRACE_WITNESS"] = "0"
    exercise(work)
