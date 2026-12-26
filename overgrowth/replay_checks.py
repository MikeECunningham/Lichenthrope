"""Compare dense, sampled and input-only recordings using the real client."""
import json
import os
from pathlib import Path
import shlex
import socket
import struct
import subprocess
import tempfile

from replay import PROJECT, drive, instance, motion_commands, pin_client


def rows(path):
    """Inspect framing independently of the client's verification report."""
    data = path.read_bytes()
    count, = struct.unpack_from("<Q", data, len(data) - 40)
    pos = 12 + struct.unpack_from("<I", data, 8)[0]
    result = []
    for _ in range(count):
        size, = struct.unpack_from("<I", data, pos)
        pos += 4
        end = pos + (size & 0x7fffffff)
        checked = size < 0x80000000
        result.append((data[pos:end], data[end:end + 16] if checked else None))
        pos = end + 16 * checked
    assert pos == len(data) - 40
    return result


def reject(name, tape, reason):
    # A corrupt file fails before the test bridge starts.
    client = instance.Instance(name, index=65)
    client.prepare()
    exe, work = instance.exe_and_dir()
    flags = [exe, "--write-dir", client.writedir, "--working-dir", work + "/",
             "--verify", str(tape), "--disable-rendering", "--step-batch", "13"]
    result = subprocess.run(flags + shlex.split(os.environ.get("OGMP_EXTRA", "")),
                            cwd=work, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                            timeout=90, text=True, errors="replace")
    assert result.returncode != 0 and reason in result.stdout, result.stdout[-900:]


def exercise(out):
    ticks = 369
    commands = out / "commands.json"
    commands.write_text(json.dumps(motion_commands()))
    cache = ["--checkpoint-cache", out / "cache", "--checkpoint-every", 120]
    common = ["--disable-rendering", "--step-batch", 11]
    paths = {}
    scenarios = [
        ("dense", 1, 0, []),
        ("worker", 1, 3, ["--checksum-every", 1]),
        ("default", 8, 3, []),
        ("custom", 17, 2, ["--checksum-every", 17]),
        ("off", 0, 3, []),
    ]
    for name, interval, workers, args in scenarios:
        path = paths[name] = out / f"{name}.lct"
        previous = os.environ.get("OGMP_KEYS", "")
        settings = {"dense": 1, "worker": 2, "off": 2, "custom": 1}
        try:
            if name in settings:
                os.environ["OGMP_KEYS"] = f"{previous};replay_checks={settings[name]}"
            text = drive(name, cache + common + args + [
                "--seed", 157, "--ticks", ticks, "--commands", commands, "--record", path,
            ], workers, "Data/Levels/Project60/4_red_hills.xml")
        finally:
            os.environ["OGMP_KEYS"] = previous
        assert f"Recorded {ticks} ticks" in text, text[-1000:]
        observed = rows(path)
        if name == "dense":
            reference = observed
            assert len(reference) == ticks
            assert all(digest is not None for _, digest in reference)
            assert len(set(cmd for cmd, _ in reference)) > 1
        expected = [
            (cmd, digest if interval and (i in (1, ticks) or i % interval == 0) else None)
            for i, (cmd, digest) in enumerate(reference, start=1)
        ]
        assert observed == expected, name
        checks = sum(digest is not None for _, digest in observed)
        print(f"{name}: {len(observed)} inputs, {checks} checks, {path.stat().st_size} bytes")
        if checks:
            log = drive(f"verify-{name}", common + ["--checksum-every", 0, "--verify", path], 2)
            assert f"with matching observations ({checks} world checks)" in log, log[-900:]
    assert paths["worker"].read_bytes() == paths["dense"].read_bytes()
    assert paths["dense"].stat().st_size - paths["off"].stat().st_size == 16 * ticks
    reject("no-samples", paths["off"], "No recorded world checks")
    broken = bytearray(paths["off"].read_bytes())
    broken[-41] ^= 1
    corrupt = out / "corrupt.lct"
    corrupt.write_bytes(broken)
    reject("corruption", corrupt, "timeline checksum mismatch")

    # Crossing a sampled checkpoint must resume at the next command. Keeping
    # the prefix intact also exercises input-only saves and changes of policy.
    for name in ("default", "off"):
        source = paths[name]
        branch = out / f"{name}-branch.lct"
        log = drive(f"branch-{name}", cache + common + [
            "--resume", source, "--seek", 249, "--ticks", ticks,
            "--record", branch, "--checksum-every", 1,
        ], 3)
        assert "Restored tick 240." in log and "Control returned at tick 249" in log, log[-900:]
        assert rows(branch)[:249] == rows(source)[:249]
        assert all(digest for _, digest in rows(branch)[249:])
        trace = out / f"{name}-inspect.jsonl"
        log = drive(f"inspect-{name}", common + ["--trace", trace, "--verify", branch], 0)
        assert "matching observations" in log, log[-900:]
        assert [json.loads(s)[0] for s in trace.read_text().splitlines()] == list(range(ticks))
    print("Verified recording policies, checks at save boundaries, integrity, takeover and full traces.")


if __name__ == "__main__":
    if {name for _, name in socket.if_nameindex()} != {"lo"}:
        raise SystemExit("Start in an isolated network namespace with loopback up")
    out = Path(tempfile.mkdtemp(dir=os.environ.get("LICH_TEST_RUN_DIR", PROJECT / "target"),
                                prefix="replay-checks-"))
    pin_client(out)
    instance.RUN_DIR = str(out)
    print(f"Test directory {out}")
    exercise(out)
