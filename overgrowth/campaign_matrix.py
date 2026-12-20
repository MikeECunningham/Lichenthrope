"""Check individual story maps using the installed campaign's own playlist.

Run in a private network namespace, with loopback enabled. A missing or
rejected seek anchor is a failure even if the whole input tape verifies.
The generated clips and logs are retained. Discard each isolated profile's
render and navigation caches after use to bound disk use across maps.
"""
import argparse
import json
import os
from pathlib import Path
import shutil
import socket
import tempfile
import traceback
import xml.etree.ElementTree as ET

from replay import PROJECT, drive, instance, motion_commands, pin_client
from trace_diff import compare


STORIES = {
    "overgrowth": "wolfire_overgrowth_campaign",
    "lugaru": "wolfire_lugaru_campaign",
    "therium": "wolfire_timbles_therium",
    "drika": "wolfire_drika",
}


def playlist(data, story="overgrowth"):
    """Use the same virtual level paths as the campaign loader.

    The linear campaigns keep the level path in the tag text. Branching
    campaigns use a path attribute and store transitions in child nodes.
    """
    if data.name != "Data" and (data / "Data").is_dir():
        data = data / "Data"
    manifest = ET.parse(data / "Mods" / STORIES[story] / "mod.xml").getroot()
    campaign = manifest.findtext("Id").strip()
    entries = manifest.findall("Campaign/Level")
    assert entries and campaign
    levels = []
    for entry in entries:
        path = (entry.get("path") or entry.text or "").strip()
        if not path:
            raise ValueError(f"No map for {campaign} level {entry.get('id')}")
        if not path.startswith("Data/Levels/"):
            path = "Data/Levels/" + path
        levels.append((entry.attrib["id"], path))
    return campaign, levels


def exercise(directory, campaign, level, ticks, period, *, dialogue=False, ending=False, headless_check=False):
    tape = directory / "recording.lct"
    commands = directory / "commands.json"
    commands.write_text(json.dumps([] if dialogue else motion_commands()))
    cache = ["--checkpoint-every", period, "--checkpoint-cache", directory / "anchors"]
    final = period if ending else (ticks - 24) // period * period
    # High Monastery hides a standalone helmet by script. Cross that
    # transition in both directions to exercise collider reincarnation.
    monastery = level == "Data/Levels/drika/highmonastery.xml" and ticks >= 1010
    probe = "470:24:22" if monastery else f"{period//2}:9:{period}"
    runs = [
        ("write", 2, level, ["--record", tape, "--step-batch", 13, "--campaign", campaign,
                             "--ticks", ticks, "--commands", commands, "--seed", 157, *cache]),
        ("seek", 4, "", ["--verify", tape, "--step-batch", 27, "--seek", final + 12, *cache]),
        ("check", 0, "", ["--verify", tape, "--step-batch", 11,
                          "--rollback-check", probe]),
    ]
    if headless_check:
        # Keep the reference recording and the checkpoint seek rendered.
        # The third pass runs the same commands with redraws suppressed.
        runs[-1][3].append("--disable-rendering")
    for label, workers, path, args in runs:
        name = directory.name + "-" + label
        try:
            result = drive(name, [*args, "--trace", directory / f"{label}.trace"],
                           workers, path, timeout=max(180, ticks // 8))
            if label == "write":
                if ending:
                    if level == "Data/Levels/drika/foltisgarden.xml":
                        assert "levelwin level_5" in result
                    # The last conversation closes the level at tick 55. A
                    # fixed-duration recorder must finalize and quit there.
                    assert "Recorded 55 ticks" in result and "levelwin" in result
                else:
                    assert f"Recorded {ticks} ticks" in result, result[-500:]
                continue
            assert "matching observations" in result
            if label == "seek":
                assert f"Restored tick {final}." in result, "fell back to an earlier tick"
            else:
                assert "Verified rollback restored" in result
                if monastery:
                    for tick in range(470, 997, 22):
                        assert f"Verified rollback restored {tick} after 24" in result, tick
        finally:
            # Instance creates these under the new temporary directory.
            generated = directory.parent / name / "writedir/Data"
            for folder in ("Animations", "LevelNavmeshes", "Models", "Prototypes", "Temp", "Textures"):
                if (generated / folder).is_dir():
                    shutil.rmtree(generated / folder)


def weapon_contact(directory):
    # Therium e-b3 has a loose weapon above a character. An effect once
    # consumed the draw used to reflect it. Both runs still agreed on the
    # hit, but the next linear velocity was different.
    tape = directory / "write.trace"
    with tape.open("rb") as stream:
        owners = [r["codes"][4] for tick, actors, _, _ in map(json.loads, stream)
                  if tick in (1476, 1477) for r in actors if r["codes"][:2] == [1027, 1]]
    assert owners == [-1, 725], f"the weapon contact was not exercised, got {owners}"
    for label in ("seek", "check"):
        ok, message = compare(tape, directory / f"{label}.trace", overlap=label == "seek")
        assert ok, message
        print("Weapon contact", label, message)


def main():
    if {n for _, n in socket.if_nameindex()} != {"lo"}:
        raise SystemExit("Run with unshare -Urn, with only loopback enabled")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--story", choices=STORIES, default="overgrowth")
    parser.add_argument("levels", nargs="*", help="campaign level IDs or filename stems")
    parser.add_argument("--ticks", type=int, default=720)
    parser.add_argument("--headless-check", action="store_true",
                        help="disable rendering during rollback verification")
    parser.add_argument("--period", type=int, default=300)
    parser.add_argument("--data", type=Path, default=Path(os.environ.get(
        "OVERGROWTH_DATA", Path.home() / ".local/share/Steam/steamapps/common/Overgrowth/Data")))
    args = parser.parse_args()
    if args.period < 30 or args.ticks < args.period + 24:
        parser.error("require at least one checkpoint and another 24 ticks")
    os.environ["OVERGROWTH_DATA"] = str(args.data.resolve())
    campaign, levels = playlist(args.data, args.story)
    if args.levels:
        by_id = {key: (i, p) for i, p in levels for key in (i, Path(p).stem)}
        missing = set(args.levels) - by_id.keys()
        if missing:
            parser.error(f"unknown levels {sorted(missing)}")
        levels = list(dict.fromkeys(by_id[n] for n in args.levels))
    output = Path(tempfile.mkdtemp(dir=PROJECT / "target", prefix="campaign-matrix-"))
    instance.RUN_DIR = str(output)
    print("Campaign checks in", output, flush=True)
    print("Campaign", campaign, flush=True)
    pin_client(output)
    failures = []
    for i, (identifier, path) in enumerate(levels, 1):
        directory = output / f"story-{i:02d}"
        directory.mkdir()
        print(directory.name, identifier, path, flush=True)
        try:
            finale = args.story == "lugaru" and identifier == "rocky_hall_4"
            # Skipping the opening of a cutscene-only level immediately
            # changes the map. Keep the recorded checkpoints in this scene.
            # Folti's Garden also contains unused encounter metadata.
            # Its authored Intro ends with "levelwin level_5".
            drika_intro = args.story == "drika" and identifier == "level_4"
            linear_scene = drika_intro or args.story == "overgrowth" and identifier in {
                "arena_barracks_cutscene", "arena_barracks_cutscene_ret", "rock_arena_barracks",
            }
            cinematic = args.story == "therium" and identifier in {
                "e-a4-a", "e-a4-a2", "e-b4-b", "e-b4-b2",
            }
            exercise(directory, campaign, path, args.ticks, args.period,
                     dialogue=finale or cinematic or linear_scene,
                     headless_check=args.headless_check)
            if args.story == "therium" and identifier == "e-b3" and args.ticks >= 1478:
                weapon_contact(directory)
            if finale or linear_scene:
                ending = directory.with_name(directory.name + "-ending")
                ending.mkdir()
                print(identifier, "checking campaign completion" if finale else "checking level skip", flush=True)
                exercise(ending, campaign, path, 720, 24, ending=True,
                         headless_check=args.headless_check)
        except Exception:
            traceback.print_exc()
            failures.append(identifier)
        else:
            print(identifier, "passed", flush=True)
    if failures:
        raise SystemExit("Failed levels " + ", ".join(failures))
    print(f"Verified {len(levels)} campaign maps, including direct seek and prediction recovery")


if __name__ == "__main__":
    main()
