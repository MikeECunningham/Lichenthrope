"""Record, replay and seek in the real match simulation with local AI.

This exercises the private lobby path. A successful fallback to replay from
tick zero does not count as restoring a checkpoint. Run under unshare -Urn.
"""
import argparse
import json
import os
import shutil
from unittest.mock import patch
import socket
import tempfile
from pathlib import Path

from replay import FORK, PROJECT, drive, instance, motion_commands, pin_client

LEVEL = "Data/Levels/Project60/4_red_hills.xml"
MODES = ("deathmatch", "ctf", "blade", "hill", "vip", "territories",
         "infection", "assault", "juggernaut", "survival", "arena", "script-graph", "team-switch", "squad", "focus", "escorts", "director")


def director(out):
    """Read a mod's pending and committed balances on opposite sides of a refit."""
    bundle = out / "session-rules"
    shutil.copytree(FORK / "test/mods/session-rules", bundle)
    scripts = bundle / "Data/Scripts"
    scripts.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(Path(__file__).parent / "tests/director_hook.as", scripts / "director_hook.as")
    xml = bundle / "mod.xml"
    hook = "<LevelHookFile>Data/Scripts/director_hook.as</LevelHookFile>"
    xml.write_text(xml.read_text().replace("</Mod>", hook + "</Mod>"))
    tape = out / "director.lct"
    cache = ["--checkpoint-cache", out / "director-points", "--checkpoint-every", 200]
    mods = [str(bundle)]
    log = drive("director-record", cache + [
        "--match", "survival", "--players", 1, "--bots", 0, "--seed", 157,
        "--record", tape, "--ticks", 1400, "--step-batch", 6], 2, LEVEL, mods)
    for marker in ("Recorded 1400 ticks", "Director test deposited", "Director test purchased",
                   "Director test settled"):
        assert marker in log, (marker, log[-1000:])
    for anchor, workers in ((0, 0), (400, 4), (800, 1)):
        args = ["--verify", tape, "--step-batch", 17]
        if anchor:
            args += cache + ["--seek", anchor + 12]
        else:
            args += ["--rollback-check", "597:12:163"]
        result = drive(f"director-verify-{workers}", args, workers, mods=mods)
        assert "Replayed 1400 ticks with matching observations" in result, result[-1300:]
        if anchor:
            assert f"Restored tick {anchor}." in result, result[-1300:]
        else:
            assert "Verified rollback restored 597 after 12 speculative ticks" in result
        assert "Director test settled" in result, result[-1300:]
        print(f"  director verified from tick {anchor} with {workers} workers")


def spectator_samples(trace):
    """The following camera is local presentation, outside gameplay hashes."""
    keys = ("eye0", "eye1", "eye2", "view0", "view1", "view2")
    samples = {}
    with trace.open() as rows:
        for row in rows:
            tick, _, fields, *_ = json.loads(row)
            if 837 <= tick <= 1150:
                samples[tick] = tuple(fields[key][1] for key in keys)
    assert len(set(samples.values())) > 50, "spectator target did not move"
    return samples


def exercise(out, mode):
    single_team = mode == "survival"
    # Combat length can change with the AI model. Require the next wave
    # to deploy and derive seek anchors from the actual population changes.
    # Leave a full checkpoint window after the final staggered spawn,
    # including runs where the initial character contact shifts the fight.
    step, ticks = (300, 6600) if single_team else (720, 1650)
    players, bots = (1, 1) if single_team else (2, 2)
    name, level, route = mode, LEVEL, []
    commands = out / "commands.json"
    if single_team:
        # Keep the host near its guard. The campaign movement script runs
        # far past the first attacker, leaving both party members isolated
        # and routinely ending the match before the second wave can spawn.
        moves = motion_commands()
        for move in moves:
            if move["key"] == "up":
                move["steps"] = 60
        commands = out / "survival-input.json"
        commands.write_text(json.dumps(moves))
    if mode == "escorts":
        # Force a leader to leave through the normal Players menu command.
        # Combat can legitimately leave both leaders alive for the whole fight.
        # ID 255 is the host roster slot, independent of its spawned actor.
        name, step, ticks, players, bots = "survival", 480, 2700, 2, 4
        switch = 1125
        commands = out / "escorts.json"
        commands.write_text(json.dumps([
            *motion_commands(), {"tick": switch, "target": 255, "respawn_team": 2},
        ]))
    if mode == "focus":
        # Separate from early respawn coverage. Six bots on Red Hills
        # encounter each other often enough to exercise target ranking.
        name, bots, ticks = "deathmatch", 6, 2250
    if mode == "squad":
        # Survival companions exchange direct observations. Competitive
        # bots use the PvP vision tracker and share only assignments here.
        name, step, ticks, players, bots = "survival", 500, 2500, 1, 4
    if mode == "team-switch":
        name = "deathmatch"
        step, ticks = 100, 1450
        commands = out / "teams.json"
        # Unauthorized switch, authorized guest switch, then the host moves
        # itself and one bot. The second actor id is a slot, never a body.
        commands.write_text(json.dumps([
            {"tick": 230, "player": 1, "target": 255, "respawn_team": 2},
            {"tick": 251, "player": 1, "target": 1, "respawn_team": 1},
            # The host will spectate Player 2. Keep that target in motion
            # through the checkpoint so leaked glide history is observable.
            {"tick": 810, "player": 1, "steps": 346, "key": "up"},
            {"tick": 836, "target": 255, "respawn_team": 2},
            {"tick": 836, "target": 2, "respawn_team": 2},
        ]))
    if mode == "arena":
        name = "com-wolfire-arena"
        route = ["--campaign", name]
        level = "Data/Levels/arenas/Cave_Arena.xml"
        step, ticks, players, bots = 900, 2320, 2, 1
    if mode == "script-graph":
        # Exercise a challenge UI containing derived Element handles and
        # Dividers with only parameterized constructors. Intentionally run
        # outside the arena campaign so the level keeps its own scripts.
        name = "com-wolfire-arena"
    # Tick 32 predates the first synchronized respawn. This also exercises
    # the placement queue when the recording uses a different render rate.
    cadence = 32 if mode == "deathmatch" else step
    cache = ["--checkpoint-cache", out / "points", "--checkpoint-every", cadence]
    tape = out / f"{mode}.lct"
    trace = out / f"{mode}.jsonl"
    # Software-rendered arena frames can exceed three minutes when the
    # verification pass runs alongside the campaign or render suites.
    timeout = max(300, ticks // 6)
    log = drive(f"{mode}-record", cache + route + [
        "--match", name, "--players", players, "--bots", bots, "--seed", 157,
        "--commands", commands, "--record", tape, "--trace", trace,
        "--ticks", ticks, "--step-batch", 24 if mode == "arena" else 6], 2, level, timeout=timeout)
    assert f"Recorded {ticks} ticks" in log, log[-900:]
    assert f"Started {name} with {players} command seats" in log, log[-900:]
    if mode == "team-switch":
        assert "spectating Player 2" in log and "spectating stopped" in log
        reference = spectator_samples(trace)
    counts = []
    reports = reads = contacts = choices = candidates = escorts = 0
    handoff = None
    with trace.open() as rows:
        for row in rows:
            tick, subjects, fields, *_ = json.loads(row)
            if mode in ("squad", "focus"):
                changed, tested = fields.get("@focus", (0, 0))
                choices += changed
                candidates += tested
                count, used = fields.get("@squad", (0, 0))
                reports = max(reports, count)
                reads += used
                contacts += fields.get("@contacts", (0, 0))[1]
            if mode == "escorts":
                if fields.get("@escorts") == [bots, players]:
                    escorts += 1
                if tick == switch - 1:
                    assert fields.get("@escorts") == [bots, players]
                if tick >= switch and handoff is None and fields.get("@escorts") == [bots, 1]:
                    leaders = [s["codes"] for s in subjects if s["codes"][1:3] == [0, 1]]
                    assert len(leaders) == players and sum(c[6] == 0 for c in leaders) == 1
                    handoff = tick
            assert tick == len(counts)
            counts.append(sum(s["codes"][1] == 0 for s in subjects))
            if mode == "team-switch" and tick in (230, 251, 740, 836, 1370):
                down = [s["codes"][2] for s in subjects if s["codes"][1] == 0 and s["codes"][6] != 0]
                expected = {251: [1], 836: [0, 1]}.get(tick, [])
                assert sorted(down) == expected, (tick, down)
    assert len(counts) == ticks and max(counts) >= players + bots
    if mode == "escorts":
        assert escorts and handoff is not None, (escorts, handoff)
        print(f"  {bots} followers assigned across {players} seats for {escorts} ticks")
    if mode in ("squad", "focus"):
        assert "Rust squad focus lobby_pvp_ai.as bound" in log
        assert 0 < choices <= candidates, (choices, candidates)
        print(f"  {choices} target selections from {candidates} candidates")
    if mode == "squad":
        assert "Rust squad reports lobby_pvp_ai.as bound" in log
        assert reports == bots and reads > 0 and contacts > 0, (reports, reads, contacts)
        print(f"  {reports} observers, {reads} squad lookups, {contacts} direct contacts read")
    if single_team:
        additions = [t for t in range(1, ticks) if counts[t] > counts[t - 1]]
        assert len(additions) >= 2, "scenario missed the next wave"
        before = (additions[0] - 1) // step * step
        after = (additions[-1] // step + 1) * step
        assert 0 < before < after < ticks - 12, (before, after, additions)
        print(f"  new actors at ticks {additions}, seeking to {before} and {after}")
    print(f"{mode} recorded {ticks} ticks with up to {max(counts)} actors")
    checks = [(None, 0), (2 * step, 4)]
    if mode == "escorts":
        before = (handoff - 1) // step * step
        after = (handoff // step + 1) * step
        assert 0 < before < after < ticks - 12, (before, handoff, after)
        print(f"  leader lost at tick {handoff}, seeking to {before} and {after}")
        checks = [(None, 0), (before, 4), (after, 1)]
    if mode == "deathmatch":
        checks.append((32, 3))
    if mode == "team-switch":
        checks = [(None, 0), (300, 4), (900, 3)]
    if single_team:
        checks = [(None, 0), (before, 4), (after, 1)]
    for anchor, workers in checks:
        opts = ["--verify", tape, "--step-batch", 17]
        if mode == "escorts" and anchor is None:
            opts += ["--rollback-check", f"{handoff - 5}:13:163"]
        if mode in ("squad", "focus") and anchor is None:
            opts += ["--rollback-check", "499:13:163"]
        if mode == "team-switch" and anchor is None:
            opts += ["--rollback-check", "245:12:49"]
        if anchor is not None:
            opts += cache + ["--seek", anchor + 12]
        if mode == "team-switch":
            views = out / f"{mode}-views-{workers}.jsonl"
            opts += ["--trace", views]
            if anchor == 900:
                opts += ["--rollback-check", "917:14:59"]
        result = drive(f"{mode}-verify-{workers}", opts, workers, timeout=timeout)
        if mode == "team-switch":
            if anchor == 900:
                assert "Verified rollback restored 917 after 14 speculative ticks" in result
            actual = spectator_samples(views)
            expected = {t: v for t, v in reference.items() if t >= (anchor or 0)}
            assert actual.keys() == expected.keys(), (anchor, min(actual), len(actual))
            for tick, sample in actual.items():
                assert sample == expected[tick], (anchor, tick, sample, expected[tick])
        assert f"Replayed {ticks} ticks with matching observations" in result, result[-1300:]
        if anchor is not None:
            assert f"Restored tick {anchor}." in result, result[-1300:]
        print(f"  {mode} verified from tick {anchor or 0} with {workers} workers")


def endurance(out):
    """Stress the retail checkpoint cadence in a long, independent replay.

    Keep all save data in the test profile. This covers a late non-aligned
    seek as well as repeated changes in scheduler width and command batching.
    Avoid per-tick JSON traces here: for a full match those can exceed 1 GiB.
    """
    ticks = 133377
    commands = out / "commands.json"
    actions = motion_commands()
    for move in actions:
        if move["key"] == "up":
            move["steps"] = 60
    for i in range(1250, ticks - 1100, 1170):
        actions.extend([{"key": "attack", "tick": i, "steps": 23},
                        {"key": "jump", "tick": i + 140, "steps": 21},
                        {"key": "attack", "tick": i + 190, "steps": 28}])
    commands.write_text(json.dumps(actions))
    tape = out / "survival.lct"
    common = ["--checkpoint-cache", out / "points", "--disable-rendering"]
    settings = os.environ.get("OGMP_KEYS", "").strip(";").split(";")
    settings = [k for k in settings if k and not k.startswith("player_invincible=")]
    settings.append("player_invincible=true")
    with patch.dict(os.environ, {"OGMP_KEYS": ";".join(settings)}):
        result = drive("record", common + [
            "--match", "survival", "--players", 1, "--bots", 3, "--seed", 157,
            "--commands", commands, "--record", tape, "--ticks", ticks, "--step-batch", 16],
            2, LEVEL, timeout=1800)
        assert f"Recorded {ticks} ticks" in result, result[-1300:]
        assert "Started survival with 1 command seats" in result
        print(f"Recorded {ticks} ticks with two workers", flush=True)
        for check, workers, options in (
            ("serial", 0, []),
            ("seek", 4, ["--seek", 129790]),
            ("rollback", 4, ["--rollback-check", "719:12:2767"]),
        ):
            result = drive(check, common + ["--verify", tape, "--step-batch", 13] + options,
                           workers, timeout=1800)
            assert f"Replayed {ticks} ticks with matching observations" in result, result[-1300:]
            if check == "seek":
                assert "Restored tick 129600. Advancing 190 ticks" in result, result[-1300:]
            elif check == "rollback":
                for tick in range(719, ticks - 12, 2767):
                    assert f"Verified rollback restored {tick} after 12 speculative ticks" in result, tick
            print(f"Verified {check} through tick {ticks} with {workers} workers", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--endurance", action="store_true",
                        help="Run only the 18-minute Survival regression with the default cadence")
    parser.add_argument("modes", nargs="*", help="One or more of " + ", ".join(MODES))
    args = parser.parse_args()
    if args.endurance and args.modes:
        parser.error("Specify --endurance or a match suite")
    if any(m not in MODES for m in args.modes):
        parser.error("Unknown match mode")
    if {name for _, name in socket.if_nameindex()} != {"lo"}:
        parser.error("Start in an isolated network namespace with loopback up")
    output = Path(tempfile.mkdtemp(dir=os.environ.get("LICH_TEST_RUN_DIR", PROJECT / "target"), prefix="match-"))
    pin_client(output)
    instance.RUN_DIR = str(output)
    print(f"Test directory {output}", flush=True)
    if args.endurance:
        endurance(output)
        raise SystemExit(0)
    (output / "commands.json").write_text(json.dumps(motion_commands()))
    for key in args.modes or MODES:
        with patch.dict(os.environ, {"LICH_TRACE_ACTOR": "1"} if key == "team-switch" else {}):
            if key == "director":
                director(output)
            else:
                exercise(output, key)
