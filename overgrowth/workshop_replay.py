"""Check a local mod stack across recording, clean playback and a checkpoint seek.

Each pass starts a new process with a private profile. The optional recorder
and viewer saves are independent. Playback must leave its copy untouched.
Use trusted mods only. A private write directory does not sandbox scripts.
"""

import argparse
import filecmp
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
from xml.etree.ElementTree import ParseError
from xml.sax.saxutils import quoteattr


def identity(folder):
    from mod_audit import manifest

    info = manifest(folder)
    name, version = (info.findtext(key, "").strip() for key in ("Id", "Version"))
    if not version:
        raise ValueError(f"Missing Version in {folder}/mod.xml")
    return name, version


def requested_stack(workshop, local):
    stack = [(path.resolve(), source, *identity(path))
             for source, paths in (("steamworks", workshop), ("local", local))
             for path in paths]
    if len({name for _, _, name, _ in stack}) != len(stack):
        raise ValueError("Duplicate mod ID in the requested stack")
    return stack


def require_stack(log, stack):
    rows = [line.removeprefix("Timeline providers ") for line in log.splitlines()
            if line.startswith("Timeline providers ")]
    if not rows:
        raise ValueError("The client did not report the active mod list")
    mounted = {(provider["id"], provider["release"]) for provider in json.loads(rows[0])}
    for _, _, name, version in stack:
        if (name, version) not in mounted:
            raise ValueError(f"Did not mount {name} {version}")


def profile(root, stack, workers, save):
    from ogmp import instance
    from ogmp.campaign_scaling_suite import RENDER_KEYS

    instance.RUN_DIR = str(root)
    test = instance.Instance("client", width=704, height=396, keys={
        **RENDER_KEYS, "jobs": str(workers), "tutorials": "false",
        "difficulty_preset_value": "1", "music_volume": "0",
    })
    mount(test, stack)
    dest = Path(test.writedir)
    if save:
        shutil.copyfile(save, dest / "savefile.sav3")
    return dest


def mount(test, stack):
    """Install the requested providers in a newly prepared test profile."""
    test.prepare()
    if not stack:
        return
    dest = Path(test.writedir)
    config = dest / "modconfig.xml"
    rows = []
    for folder, source, name, version in stack:
        if source == "local":
            shutil.copytree(folder, dest / "Data" / "Mods" / folder.name)
        rows.append(f'    <ModInstance id={quoteattr(name)} activated="true" '
                    f'modsource="{source}" version={quoteattr(version)} />\n')
    text = config.read_text(encoding="utf-8")
    config.write_text(text.replace("</ActiveMods>", "".join(rows) + "</ActiveMods>"), encoding="utf-8")


def report_inputs(text):
    """Group the actual unscoped reads without dumping any saved values."""
    groups = {}
    omitted = False
    for line in text.splitlines():
        if not line.startswith("Timeline save read "):
            continue
        event = json.loads(line.removeprefix("Timeline save read "))
        if event["scope"] == "omitted":
            omitted = True
            continue
        field = event["field"]
        group = event["scope"], field["record"], event["kind"]
        groups.setdefault(group, set()).add(field["key"])
    print("Unscoped saved fields read during recording", file=sys.stderr)
    for (scope, record, kind), keys in sorted(groups.items()):
        print(f"  {scope} | {json.dumps(record)} | {kind} | {json.dumps(sorted(keys))}",
              file=sys.stderr)
    if omitted:
        print("  Some names exceeded the diagnostic limits.", file=sys.stderr)
    elif not groups:
        print("  No reads reported. Check that the client supports tracing.", file=sys.stderr)


def run(args, out):
    sys.path.insert(0, str(args.reference.resolve() / "Tools"))
    stack = requested_stack(args.workshop, args.mod)
    if not stack:
        raise ValueError("Specify at least one --mod or --workshop directory")
    tape, points = out / "test.lct", out / "points"
    span = args.ticks // 3
    record = ["--level", args.level, "--seed", args.seed, "--record", tape,
              "--ticks", args.ticks, "--checkpoint-every", span, "--checkpoint-cache", points]
    if args.commands:
        record.extend(["--commands", args.commands.resolve()])
    rewind = min(10, span // 4)
    cases = [
        ("record", 2, 6, record),
        ("clean", 0, 11, ["--verify", tape, "--rollback-check", f"{span}:{rewind}:{span}"]),
        ("seek", 1, 3, ["--verify", tape, "--seek", span + 1, "--checkpoint-cache", points]),
    ]
    result = {}
    for case, workers, batch, flags in cases:
        dest = profile(out / case, stack, workers, args.save if case == "record" else args.viewer_save)
        trace = out / f"{case}.log"
        command = [args.client.resolve(), "--game-data", args.game_data.resolve(),
                   "--working-dir", str(args.working_dir.resolve()) + os.sep,
                   "--write-dir", str(dest) + os.sep, "--no-dialogues",
                   "--step-batch", batch, "--trace", out / f"{case}.trace", *flags]
        try:
            env = os.environ.copy()
            if case == "record" and args.report_inputs:
                env["LICH_TRACE_SAVE_READS"] = "1"
            with trace.open("wb") as stream:
                rc = subprocess.run(list(map(str, command)), cwd=out, timeout=args.timeout,
                                    stdout=stream, stderr=subprocess.STDOUT, env=env).returncode
            text = trace.read_text(errors="replace")
            if case == "record" and args.report_inputs:
                report_inputs(text)
            expected = (f"Recorded {args.ticks} ticks" if case == "record" else
                        f"Replayed {args.ticks} ticks with matching observations")
            if rc or expected not in text:
                evidence = [line for line in text.splitlines() if re.search(
                    r"^Error:|[Dd]esync|[Dd]iverg|[Mm]ismatch|panicked|fatal message|^Recorded ", line)]
                raise ValueError(f"exit {rc}. " + " ".join(evidence[-3:] or text.splitlines()[-3:])[:500])
            require_stack(text, stack)
            if case != "record":
                viewer = dest / "savefile.sav3"
                if args.viewer_save:
                    if not viewer.is_file() or not filecmp.cmp(viewer, args.viewer_save, shallow=False):
                        raise ValueError("Playback changed the viewer's save")
                elif viewer.exists():
                    raise ValueError("Playback wrote unexpected player progress")
            for expected_line in args.expect:
                if expected_line not in text:
                    raise ValueError(f"Did not observe {expected_line!r} in the game log")
            if case == "seek" and f"Restored tick {span}." not in text:
                raise ValueError("Replayed without using the requested checkpoint")
            elif case == "clean" and f"Verified rollback restored {span} " not in text:
                raise ValueError("No verified rollback")
            result[case] = "ok"
        except (ValueError, subprocess.TimeoutExpired) as exc:
            result[case] = str(exc)
            if case == "record":
                break
    print(json.dumps(result, ensure_ascii=False), flush=True)
    return 0 if len(result) == 3 and set(result.values()) == {"ok"} else 1


def main():
    project = Path(__file__).resolve().parents[1]
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--reference", type=Path, default=os.environ.get(
        "OVERDONE_SOURCE", project.parent / "overgrowth-online"))
    parser.add_argument("--client", type=Path, default=project / "target/release/lichenthrope-client")
    parser.add_argument("--working-dir", type=Path, help="directory containing the game's Data folder")
    parser.add_argument("--game-data", type=Path, required=True, help="Overgrowth installation")
    parser.add_argument("--mod", action="append", type=Path, default=[], help="local mod folder, repeatable")
    parser.add_argument("--workshop", action="append", type=Path, default=[], help="installed Workshop folder")
    parser.add_argument("--level", required=True, help="level XML path relative to a game or mod root")
    parser.add_argument("--ticks", type=int, default=360)
    parser.add_argument("--seed", type=int, default=424242)
    parser.add_argument("--commands", type=Path)
    parser.add_argument("--save", type=Path, help="optional savefile.sav3 used only for recording")
    parser.add_argument("--viewer-save", type=Path, help="optional different savefile.sav3 for both playback passes")
    parser.add_argument("--report-inputs", action="store_true",
                        help="list the unscoped saved field names read during recording")
    parser.add_argument("--expect", action="append", default=[],
                        help="log text required in all three runs, repeatable")
    parser.add_argument("--timeout", type=int, default=300, help="seconds per client run")
    parser.add_argument("--output", type=Path, help="new directory to keep private logs, profiles and tape")
    args = parser.parse_args()
    if args.ticks < 90:
        parser.error("Use at least 90 ticks")
    if args.working_dir is None:
        args.working_dir = args.reference
    if not (args.reference / "Tools/mod_audit.py").is_file():
        parser.error("Use --reference to select an Overdone checkout with Tools/mod_audit.py")
    if args.timeout <= 0 or not 0 <= args.seed <= 0xffffffff:
        parser.error("Use a positive timeout and an unsigned 32-bit seed")
    try:
        if args.output:
            args.output.mkdir(mode=0o700, parents=True)
            return run(args, args.output.resolve())
        with tempfile.TemporaryDirectory(prefix="mod-replay-") as folder:
            return run(args, Path(folder))
    except (OSError, ValueError, ParseError) as exc:
        parser.error(str(exc))


if __name__ == "__main__":
    sys.exit(main())
