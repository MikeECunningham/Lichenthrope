"""Interrupt our isolated client, restart and verify the last confirmed second."""
from pathlib import Path
import json
import os
import shlex
import socket
import struct
import sys
import tempfile
import time

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from replay import PROJECT, LEVEL, instance, motion_commands, drive


def main():
    if [name for _,name in socket.if_nameindex()] != ["lo"]:
        raise SystemExit("Isolate this test in a private loopback network")
    root = Path(tempfile.mkdtemp(dir=PROJECT / "target", prefix="replay-"))
    print(f"Recovery test directory {root}", flush=True)
    instance.RUN_DIR = str(root)
    if "LICH_TEST_CLIENT" in os.environ:
        os.environ["OGMP_EXE"] = str(Path(os.environ["LICH_TEST_CLIENT"]).resolve())
    rec = instance.Instance("interrupted", index=66, keys={"jobs":"3"}, level=LEVEL)
    rec.prepare()
    folder = Path(rec.writedir) / "Replays"
    folder.mkdir()
    last = folder / "Last game.lct"
    commands = root / "controls.json"
    commands.write_text(json.dumps(motion_commands()))
    rec.extra_args = shlex.join(["--record",str(last),"--ticks","9600","--step-batch","7",
                                  "--seed","74","--commands",str(commands)])
    try:
        rec.start(reuse_profile=True)
        end = time.monotonic()+180
        while time.monotonic()<end:
            if not rec.alive():
                raise AssertionError((Path(rec.dir)/"console.log").read_text(errors="replace")[-1600:])
            marker = next(folder.glob("*.part.lcr"), None)
            if marker:
                blob = marker.read_bytes()
                verified = [struct.unpack_from("<Q",blob,slot+16)[0] for slot in (0,56)
                            if len(blob)>=slot+56 and blob[slot:slot+8]==b"LICHR01\n"]
                if verified and max(verified)>=600:
                    break
            time.sleep(.05)
        else:
            raise AssertionError("No verified prefix")
        # The handle here is the direct child returned by subprocess.Popen.
        rec.process.kill()
        rec.process.wait(timeout=10)
    finally:
        rec.stop()
    assert not last.exists() and marker.is_file()
    expected = marker.read_bytes()
    ticks = max(struct.unpack_from("<Q",expected,slot+16)[0] for slot in (0,56))
    print(f"Interrupted at a verified prefix of {ticks} ticks",flush=True)
    retry = instance.Instance("interrupted",index=66)
    try:
        retry.start(reuse_profile=True)
        end = time.monotonic()+40
        while not list(folder.glob("Recovered *.lct")) and time.monotonic()<end:
            time.sleep(.05)
        recovered, = folder.glob("Recovered *.lct")
        assert not marker.exists() and not last.exists()
    finally:
        retry.stop()
    result = drive("verify-recovered", ["--verify",recovered,"--step-batch",15,
                                         "--rollback-check","201:9:67"],0)
    assert f"Replayed {ticks} ticks with matching observations" in result
    assert "Verified rollback restored" in result
    print("Recovered run verified from tick zero with forced rollbacks",flush=True)


if __name__ == "__main__":
    main()
