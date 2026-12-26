"""Exercise the live desktop event path and playback checkpoints in a hidden game."""
import argparse
from pathlib import Path
import re
import shlex
import shutil
import socket
import struct
import tempfile
from time import sleep

from replay import drive, pin_client, instance, PROJECT, scenarios
from replay_checks import rows as recorded_rows


def check(tape, out, takeover, scrub):
    if takeover:
        # Only modify an isolated copy in the test directory.
        source = tape
        tape = out / "private copy.lct"
        shutil.copyfile(source, tape)
    # A trace requests full actor samples every tick. Exercise the camera's
    # real position-only path between the recording's world checks.
    opts = ["--replay", tape.absolute(), "--checkpoint-cache", out/"cache"]
    if takeover:
        opts += ["--ticks", 1080]
    if scrub:
        # This deliberately short fixture must contain several *durable*
        # checkpoints even with the longer normal recording interval.
        opts += ["--checkpoint-every", 120]
    c = instance.Instance("viewer", index=65, keys={"jobs":"2"},
                          extra_args=shlex.join(map(str, opts)))
    try:
        c.start()
        b = c.bridge
        def status():
            return b.status()["game_time"]
        console = Path(c.dir) / "console.log"

        def controls():
            return [(int(code), int(tick)) for code, tick in re.findall(
                r"Replay control (\d+) at (\d+) rate", console.read_text(errors="replace"))]

        def key(k):
            count = len(controls())
            assert b.call("key", key=k)["ok"], k
            b.wait(lambda: len(controls()) > count, 20, what=f"consume {k}")
            rows = controls()
            assert len(rows) == count + 1, (k, rows)
            return rows[-1][1]

        b.wait(lambda: b.status()["level_loaded"] and status() > 2.1, 90, what="replay movement")
        assert c.capture(str(out / "watching.png"))
        tick = key("k")
        at = status()
        sleep(.25)
        assert status() == at, ("did not pause", at, status())
        assert c.capture(str(out / "paused.png"))
        print("paused", tick, at)
        # The bridge can service a request before the following display
        # frame finishes. Wait for the playhead, then require exact tick
        # counts at the next command rather than assuming a render rate.
        assert key(".") == tick, controls()
        b.wait(lambda: status() > at, 20, what="one step forward")
        advanced = status()
        assert key(",") == tick + 1, controls()
        b.wait(lambda: status() == at, 30, what="one step back")
        print("frame step", at, advanced, status())
        if takeover:
            assert tick + 600 < 1080
        assert key("right") == tick, controls()
        b.wait(lambda: status() >= at + 4.99, 60, what="fast-forward")
        print("fast-forward", status())
        assert key("left") == tick + 600, controls()
        b.wait(lambda: status() == at, 60, what="rewind")
        print("rewound", status())
        if scrub:
            # Compare the same paused frame before and after a rewind. The
            # playhead alone cannot catch a broken vignette or exposure pass.
            from PIL import Image, ImageStat

            def lighting(name):
                with Image.open(out / name) as img:
                    sky = img.crop((0, 0, img.width, img.height // 2))
                    return ImageStat.Stat(sky.convert("RGB")).mean

            sleep(.25)
            assert c.capture(str(out / "rewound.png"))
            before, after = lighting("paused.png"), lighting("rewound.png")
            assert max(abs(x - y) for x, y in zip(before, after)) < 25, (before, after)
            print("Restored exposure", [round(v) for v in before], [round(v) for v in after])

            def camera():
                shots = re.findall(r"Replay camera 1 (\w+) target Some\((\d+)\)",
                                   console.read_text(errors="replace"))
                return shots[-1] if shots else None

            base = camera()
            assert base, "record a normal game with a spectator target"
            # Relative mouse motion follows the same input path as a real
            # device. Moving the UI pointer alone must not unlock the camera.
            if base[0] == "Follow":
                from PIL import ImageChops

                def motion(dx, buttons=0):
                    assert b.call("pointer", x=180, y=110, dx=dx, buttons=buttons)["ok"]
                    sleep(.12)

                def snap():
                    motion(0, 1)
                    motion(0)
                    b.wait(lambda: camera() == base, 10, what="return from orbit")
                    assert status() == at

                def scene(name):
                    assert c.capture(str(out / name))
                    with Image.open(out / name) as pixels:
                        w, h = pixels.size
                        return pixels.crop((0, h // 5, w, h * 2 // 3)).convert("RGB")

                def distance(a, b):
                    return sum(ImageStat.Stat(ImageChops.difference(a, b)).mean) / 3

                motion(120)
                assert camera() == base, "cursor motion rotated a spectator"
                face = scene("follow.png")
                motion(0, 2)
                motion(12, 2)
                assert camera() == base, "tiny movement exceeded the dead zone"
                sleep(.35)
                motion(12, 2)
                assert camera() == base, "separate small movements accumulated"
                motion(180, 2)
                motion(0)
                b.wait(lambda: camera() == ("Orbit", base[1]), 10, what="orbit same player")
                turned = scene("orbit.png")
                snap()
                returned = scene("follow_again.png")
                turn, error = distance(face, turned), distance(face, returned)
                assert turn > 1 and error < turn, ("orbit images", turn, error)
                print("Orbit changed view and returned to target", base[1],
                      "image delta", round(turn, 3), "return error", round(error, 3))
            assert b.call("key", key="space", down=True)["ok"]
            b.wait(lambda: camera()[0] == "Free", 10, what="upward pan detaches the camera")
            assert b.call("key", key="space", down=False)["ok"]
            for mask in (1, 0):
                assert b.call("pointer", x=200, y=150, buttons=mask)["ok"]
                sleep(.1)
            b.wait(lambda: camera() == base, 10, what="first click returns to the original target")
            assert status() == at, "camera changed the simulation clock"
            assert key("up") == tick and key("down") == tick
            assert status() == at
            # Use pointer events at the actual output resolution. Moving with
            # the button held must update only the preview. Even off the
            # track, releasing finishes that one gesture.
            w, h = struct.unpack(">II", (out / "paused.png").read_bytes()[16:24])
            scale = min(max(.84, min(h / 790, 1.9)), w / 490, h / 208)
            y = round(h - 58 * scale)
            def pointer(x, down, row=y):
                assert b.call("pointer", x=x, y=row, buttons=int(down))["ok"]
            # Switch to the orbit shortcuts, then back to the transport.
            # Exercise actual hit boxes rather than the keyboard dispatch.
            assert b.call("key", key="tab")["ok"]
            sleep(.2)
            assert c.capture(str(out / "camera-shortcuts.png"))
            assert b.call("key", key="tab")["ok"]
            sleep(.2)
            width = min(w / scale - 40., 910.)
            wide = width > 710.
            gap = 7 if wide else 4
            slots = 11 if wide else 9
            unit = (width - 32 - gap * (slots - 1)) / (slots + (.85 if wide else .45))
            def button(index):
                left = 16 + (index + (.45 if index > 3 else 0)) * unit + index * gap
                x = round((w - width * scale) / 2 + (left + unit / 2) * scale)
                row = round(h - 97 * scale)
                pointer(x, False, row)
                pointer(x, True, row)
                sleep(.1)
                pointer(x, False, row)
            button(4)
            b.wait(lambda: status() == advanced, 20, what="click frame ahead")
            button(2)
            b.wait(lambda: status() == at, 30, what="click frame back")
            print("Tab toggled pointer and frame buttons stepped exactly one tick each")
            pointer(w // 3, True)
            pointer(w - 1, True, y - 50)
            sleep(.25)
            assert status() == at
            assert c.capture(str(out / "scrub.png"))
            pointer(w - 1, False, y - 50)
            # Only takeover uses a fixed 1080-tick playhead limit.
            with tape.open("rb") as f:
                f.seek(-40, 2)
                length, = struct.unpack("<Q", f.read(8))
            end = min(length, 1080) if takeover else length
            b.wait(lambda: status() >= (end - 1.1) / 120, 90, what="right edge")
            assert key(",") == end - 1, controls()
            b.wait(lambda: abs(status() - (end - 2) / 120) < .002, 30, what="edge frame step")
            pointer(w // 3, True)
            pointer(w // 2, False)
            tick = end // 2
            b.wait(lambda: abs(status() - tick / 120) < .002, 30, what="midpoint")
            assert b.call("pointer", enabled=False)["ok"]
            at = status()
            print("Dragged beyond track, stepped, scrubbed to midpoint", at)
        if takeover:
            # Simulate replacement by a different file while paused.
            # The viewer must retain its old reader, cursor and world.
            backup = tape.with_suffix(".saved")
            tape.rename(backup)
            tape.write_bytes(b"not a recording")
            assert key("t") == tick
            b.wait(lambda: "Could not take over the replay" in console.read_text(errors="replace"),
                   20, what="changed recording rejected")
            assert status() == at
            assert not list((Path(c.writedir) / "Replays").glob("Branch*"))
            backup.replace(tape)
            assert key("t") == tick
            b.wait(lambda: f"Control returned at tick {tick} from paused replay" in
                   console.read_text(errors="replace"), 20, what="live control")
            b.call("key", key="W", down=True)
            b.wait(lambda: status() > at + .3, 30, what="new live movement")
            b.call("key", key="W", down=False)
            assert c.process.wait(timeout=180) == 0, console.read_text(errors="replace")[-1200:]
            assert not scenarios.script_errors(c)
            assert tape.read_bytes() == source.read_bytes()
            branch, = (Path(c.writedir) / "Replays").glob("Branch *.lct")
            if scrub:
                # Before returning to the midpoint we played past 600.
                # That anchor belongs to the original, never to the fork.
                cache = ["--checkpoint-cache", out / "cache", "--step-batch", 11]
                samples = recorded_rows(tape)
                for name, start, end, expected in (("original", 633, 852, 600),
                                                   ("extend", 851, 900, 840)):
                    checked = any(check is not None for _, check in samples[expected:end])
                    mode = "--verify" if checked else "--replay"
                    result = drive(name, [mode, tape, "--seek", start, "--ticks", end,
                                          "--checkpoint-every", 120, *cache], 2)
                    assert f"Restored tick {expected}." in result, result[-800:]
                    if checked:
                        assert f"Replayed {end} ticks with matching observations" in result
                    else:
                        assert f"Replayed {end} ticks. File integrity checked, no world samples" in result
                print("Retained and extended the original's partial checkpoint index")
            for workers, seek in ((0, []), (4, ["--seek", tick])):
                result = drive(f"check-{workers}", ["--verify", branch,
                               "--checkpoint-cache", out / "cache", "--step-batch", 9,
                               "--rollback-check", f"{tick + 18}:6:89", *seek], workers)
                assert "Replayed 1080 ticks with matching observations" in result, result[-1200:]
                if seek:
                    assert f"Restored tick {tick}." in result
            print("Preserved original, verified branch from start and takeover tick", tick)
            return
        assert key("home") == tick, controls()
        b.wait(lambda: status() < .05, 30, what="restart")
        assert key("h") == 1, controls()
        for k in ["=", "=", "k"]:
            assert key(k) == 1, controls()
        assert c.process.wait(timeout=180) == 0
        assert not scenarios.script_errors(c)
        text = (Path(c.dir)/"console.log").read_text(errors="replace")
        if "File integrity checked, no world samples" in text:
            assert all(check is None for _, check in recorded_rows(tape))
            print("Played the input-only timeline to the end after interactive seeks")
        else:
            assert "matching observations" in text, text[-1200:]
            print("Verified through end of timeline after interactive seeks")
    finally:
        c.stop()


if __name__=="__main__":
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("tape", type=Path)
    parser.add_argument("--takeover", action="store_true",
                        help="play from the paused frame and verify the new branch")
    parser.add_argument("--scrub", action="store_true",
                        help="exercise mouse scrubbing before taking over")
    args=parser.parse_args()
    if args.scrub:
        args.takeover = True
    if {name for _,name in socket.if_nameindex()}!={"lo"}:
        parser.error("Use a private network namespace with loopback enabled")
    out=Path(tempfile.mkdtemp(dir=PROJECT/"target",prefix="viewer-"))
    pin_client(out)
    instance.RUN_DIR=str(out)
    print("Test directory",out,flush=True)
    check(args.tape, out, args.takeover, args.scrub)
