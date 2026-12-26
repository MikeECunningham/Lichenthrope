"""Record, replay and seek in the real match simulation with local AI.

This exercises the private lobby path. A successful fallback to replay from
tick zero does not count as restoring a checkpoint. Run under unshare -Urn.
"""
import argparse
import copy
import json
import math
import os
import re
import shutil
from unittest.mock import patch
import socket
import tempfile
import xml.etree.ElementTree as ET
from pathlib import Path

from replay import FORK, PROJECT, drive as drive_client, instance, motion_commands, pin_client

LEVEL = "Data/Levels/Project60/4_red_hills.xml"
LANDSCAPE = "Data/Levels/_gen/v1_l2_6d1ab810007ca7d1_0caec69531721352.xml"
MODES = ("deathmatch", "ctf", "blade", "hill", "vip", "territories",
         "infection", "assault", "juggernaut", "survival", "arena", "script-graph", "team-switch", "squad", "focus", "escorts", "director", "wave-queue", "equipment-cleanup")


def drive(name, args, *pos, **kwargs):
    """Exercise one timeline through different execution tiers and worker counts."""
    if not compare_tiers:
        return drive_client(name, args, *pos, **kwargs)
    tier = "off" if "--record" in args else "auto" if "--seek" in args else "eager"
    with patch.dict(os.environ, {"LICH_AS_NATIVE": tier, "LICH_AS_TRACE": "native"}):
        log = drive_client(name, args, *pos, **kwargs)
    if tier == "off":
        assert "AngelScript native mapped" not in log
    else:
        assert "AngelScript native mapped" in log, log[-1200:]
    return log


compare_tiers = False


def hook_mod(out, script, source=None):
    bundle = out / "session-rules"
    shutil.copytree(FORK / "test/mods/session-rules", bundle)
    scripts = bundle / "Data/Scripts"
    scripts.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(source or Path(__file__).parent / "tests" / script, scripts / script)
    xml = bundle / "mod.xml"
    hook = f"<LevelHookFile>Data/Scripts/{script}</LevelHookFile>"
    xml.write_text(xml.read_text().replace("</Mod>", hook + "</Mod>"))
    return [str(bundle)]


def declarations(out, source):
    """Exercise the map author's opt-in using a temporary mod and a local fight_test.xml."""
    original = source.read_text()
    level = "Data/Levels/placements_probe.xml"
    bundle = out / "author"
    shutil.copytree(FORK / "test/mods/session-rules", bundle)
    table = bundle / level
    table.parent.mkdir(parents=True, exist_ok=True)
    mods = [str(bundle)]
    sizes = {}

    def param(name, value):
        kind = "int" if isinstance(value, int) else "string"
        return f'<parameter name="{name}" type="{kind}" val="{value}" />'

    # Leave the installed level alone. The hotspot exercises the case where
    # only placements can inherit, even if all the meshes are declared.
    for case, default, override in [
        ("unmarked", None, None), ("disabled", 0, None), ("invalid", "1", None),
        ("single", None, 1), ("explicit", 0, 1), ("mixed", 1, 0),
        ("bad-object", 1, "1"), ("all", 1, None), ("pure", 1, None),
    ]:
        variant = original
        if default is not None:
            start = "<LevelScriptParameters>"
            assert start in variant, "Expected the installed fight_test.xml"
            variant = variant.replace(start, start + param("Replay Static Scenery", default), 1)
        if override is not None:
            setting = param("Replay Static", override)
            variant, count = re.subn(r"(<EnvObject [^>]+>\s*)<parameters\s*/>",
                                     lambda m: f"{m[1]}<parameters>{setting}</parameters>", variant, count=1)
            assert count, "Expected a prop with empty parameters in fight_test.xml"
        if case == "pure":
            variant = re.sub(r"<Hotspot .*?</Hotspot>", "", variant, flags=re.S)
        table.write_text(variant)
        tape = out / (case + ".lct")
        flags = ["--disable-rendering", "--checkpoint-cache", out / (case + "-cache"),
                 "--checkpoint-every", 60]
        log = drive(case + "-record", flags + ["--record", tape, "--ticks", 180], 1, level, mods)
        assert "Recorded 180 ticks" in log and "Indexed 3 local checkpoints" in log, log[-1200:]
        mounted = re.search(r"Mounted scenery (\d+) placement pages, (\d+) collider pages, (\d+) bytes", log)
        if case in ("unmarked", "disabled", "invalid"):
            assert not mounted, case
        else:
            assert mounted and int(mounted[1]) == 1 and (int(mounted[2]) > 0) == (case == "pure"), case
            sizes[case] = int(mounted[3])
        log = drive(case + "-play", flags + ["--verify", tape, "--seek", 105], 3, mods=mods)
        assert "Restored tick 60." in log and "Checkpoint recovery exact" in log, log[-1200:]
        assert "Replayed 180 ticks with matching observations" in log, log[-1200:]
        print(f"  {case} verified from tick 60", flush=True)
    assert sizes["single"] == sizes["explicit"] < sizes["mixed"] == sizes["bad-object"] < sizes["all"], sizes


def scenery(out):
    """Animate a prop while toggling collisions on distant pages in Rolling Woods."""
    mods = hook_mod(out, "scenery_hook.as")
    level = LANDSCAPE
    tape = out / "scenery.lct"
    flags = ["--disable-rendering", "--checkpoint-cache", out / "landscape",
             "--checkpoint-every", 120, "--step-batch", 13]
    log = drive("landscape-record", flags + [
        "--match", "survival", "--players", 1, "--bots", 1, "--seed", 157,
        "--record", tape, "--ticks", 1740], 3, level, mods)
    for marker in ("Recorded 1740 ticks", "Indexed 14 local checkpoints", "Scenery checkpoint moved",
                   "Mounted scenery", "Scenery checkpoint transient edit",
                   "Scenery checkpoint animated",
                   "Scenery checkpoint disabled", "Scenery checkpoint reinserted", "Scenery checkpoint restored"):
        assert marker in log, (marker, log[-1200:])
    # A prop moved and returned between checkpoints one and two. That
    # page must stay live. Other pages can still refer to the map.
    inherited = [int(n) for n in re.findall(r"Checkpoint capture .*? mounted=(\d+)", log)]
    assert len(inherited) == 14 and inherited[0] > inherited[1] > 0, inherited
    assert all(0 < new <= old for old, new in zip(inherited, inherited[1:])), inherited
    for target, workers in ((638, 0), (909, 4), (0, 1)):
        args = flags + ["--verify", tape]
        if target:
            args += ["--seek", target]
        else:
            # Undo speculative ticks that move, disable and recreate scenery.
            args += ["--rollback-check", "302:13:237"]
        result = drive(f"landscape-{workers}", args, workers, mods=mods)
        assert "Replayed 1740 ticks with matching observations" in result, result[-1200:]
        if target:
            assert f"Restored tick {target // 120 * 120}." in result, result[-1200:]
            assert "Checkpoint recovery exact" in result, result[-1200:]
        else:
            assert "Verified rollback restored 302 after 13 speculative ticks" in result
        print(f"  scenery verified from tick {target} with {workers} workers", flush=True)


def director(out):
    """Read a mod's pending and committed balances on opposite sides of a refit."""
    mods = hook_mod(out, "director_hook.as")
    tape = out / "director.lct"
    cache = ["--checkpoint-cache", out / "director-points", "--checkpoint-every", 200]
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


def crowd(out, source):
    """Fight on a temporary Red Hills build using the installed player template."""
    bundle = out / "crowd"
    shutil.copytree(FORK / "test/mods/session-rules", bundle)
    level = "Data/Levels/crowd_test.xml"
    build = bundle / level
    build.parent.mkdir(parents=True, exist_ok=True)
    text = source.read_text()
    # Levels have multiple top-level tags. Parse only the actor fragment.
    match = re.search(r'<ActorObject [^>]* is_player="1"[^>]*>.*?</ActorObject>', text, re.S)
    assert match, "Expected the installed 4_red_hills.xml"
    player = ET.fromstring(match[0])
    player.find(".//parameter[@name='Teams']").set("val", "a, b")
    actors = [player]
    for side, team in ((-1, "b"), (1, "a")):
        yaw = -side * math.pi / 2
        for i in range(48):
            actor = copy.deepcopy(player)
            row, col = divmod(i, 8)
            for key, value in dict(id=6000 + len(actors), is_player=0,
                                   t0=47.7552 + side * (2.55 + 1.10 * row), t1=5.5,
                                   t2=-140.8 - col * 1.42 - .28 * (row % 2),
                                   q1=math.sin(yaw / 2), q3=math.cos(yaw / 2), euler_y=yaw).items():
                actor.set(key, str(value))
            for key, value in (("Teams", team), ("Damage Resistance", "4.0"), ("Aggression", "1.0")):
                actor.find(f".//parameter[@name='{key}']").set("val", value)
            actors.append(actor)
    build.write_text(text[:match.start()] + "\n".join(ET.tostring(a, encoding="unicode") for a in actors)
                     + text[match.end():])
    tape, trace = out / "crowd.lct", out / "crowd.jsonl"
    flags = ["--disable-rendering", "--step-batch", 8, "--checkpoint-cache", out / "points",
             "--checkpoint-every", 600]
    mods = [str(bundle)]
    log = drive("crowd-record", flags + ["--seed", 157, "--record", tape, "--ticks", 1440,
                                         "--trace", trace], 2, level, mods)
    assert "Recorded 1440 ticks" in log, log[-1000:]
    injured = set()
    with trace.open() as rows:
        for row in rows:
            _, subjects, *_ = json.loads(row)
            fighters = [s for s in subjects if s["codes"][1] == 0 and not s["codes"][2]]
            assert len(fighters) == 96
            # Health values in the trace are raw float bits.
            injured.update(s["codes"][0] for s in fighters if s["bits"][9] != 0x3f800000)
    assert len(injured) >= 20, "The teams never engaged"
    print(f"Recorded 48 vs 48 with {len(injured)} fighters taking damage", flush=True)
    for workers, args in ((0, ["--rollback-check", "562:10:400"]), (4, ["--seek", 1211])):
        log = drive(f"crowd-{workers}", flags + ["--verify", tape] + args, workers, mods=mods)
        assert "Replayed 1440 ticks with matching observations" in log, log[-1400:]
        if workers:
            assert "Restored tick 1200." in log
        else:
            for tick in (562, 962, 1362):
                assert f"Verified rollback restored {tick} after 10 speculative ticks" in log
        print(f"  crowd verified with {workers} workers", flush=True)


def equipment_cleanup(out):
    """Cross a drop, handoff and deletion from both sides of the ownership change."""
    mods = hook_mod(out / "cleanup", "cleanup.as", FORK / "test/equipment/cleanup.as")
    tape = out / "cleanup.lct"
    cache = ["--disable-rendering", "--checkpoint-cache", out / "cleanup-points",
             "--checkpoint-every", 50, "--step-batch", 8]
    log = drive("cleanup-record", cache + [
        "--match", "survival", "--players", 1, "--bots", 0, "--seed", 157,
        "--record", tape, "--ticks", 165], 2, LEVEL, mods)
    for marker in ("Equipment original loadout", "Equipment changed hands",
                   "Equipment survived cleanup", "Recorded 165 ticks"):
        assert marker in log, (marker, log[-1000:])
    for workers, anchor in ((0, 0), (3, 50), (1, 100)):
        options = ["--seek", anchor + 1] if anchor else ["--rollback-check", "61:10:42"]
        log = drive(f"cleanup-verify-{workers}", cache + ["--verify", tape] + options,
                    workers, mods=mods)
        assert "Replayed 165 ticks with matching observations" in log, log[-1400:]
        assert "Equipment survived cleanup" in log
        if anchor:
            assert f"Restored tick {anchor}." in log
        else:
            for tick in (61, 103):
                assert f"Verified rollback restored {tick} after 10 speculative ticks" in log
        print(f"  equipment verified from tick {anchor} with {workers} workers", flush=True)


def queue_mod(out):
    mods = hook_mod(out / "queue", "wave_queue.as")
    bundle = Path(mods[0]) / "Data"
    (bundle / "Objects").mkdir(exist_ok=True)
    (bundle / "Objects/queue_probe.xml").write_text(
        '<Actor><Character>Data/Characters/rat.xml</Character>'
        '<ControlScript>queue_probe.as</ControlScript></Actor>')
    (bundle / "Scripts/queue_probe.as").write_text(
        '#include "enemycontrol.as"\n'
        'int StampProbe() { Log(info, "Wave probe initialized"); return 1; }\n'
        'int custom_spawn_probe = StampProbe();\n')
    return mods


def wave_queue(out):
    """Exercise a packed countdown, controller overrides and immediate spawns."""
    mods = queue_mod(out)
    tape = out / "queue.lct"
    cache = ["--checkpoint-cache", out / "queue-points", "--checkpoint-every", 200]
    with patch.dict(os.environ, {"LICH_TRACE_SPAWN": "1"}):
        log = drive("queue-record", cache + [
            "--match", "survival", "--players", 1, "--bots", 0, "--seed", 157,
            "--record", tape, "--ticks", 950, "--step-batch", 9], 2, LEVEL, mods)
    timing = re.search(r"Wave queue quotes 1 prepared 24 peak 1 gap (\d+)", log)
    assert timing and int(timing[1]) >= 5, [s for s in log.splitlines() if "Wave queue" in s]
    assert "Wave queue custom controller" in log and log.count("Wave queue immediate ") == 3
    assert "Recorded 950 ticks" in log
    assert "Spawn level prepared 7/7 bodies 4 items" in log
    assert "Spawn controller cached true queue_probe.as" in log
    assert log.count("Wave probe initialized") == 1
    assert log.index("Wave queue quotes") < log.index("Wave probe initialized") < log.index("Wave queue custom controller")
    # Use only this test's isolated profile. Retain valid headers on some
    # entries to exercise a failed read after several levels of detail.
    folder = out / "queue-record/writedir/Data/Characters"
    originals = {p: p.read_bytes() for p in sorted(folder.glob("*.xml.lod_cache"))}
    assert len(originals) >= 6, list(originals)
    for i, (path, data) in enumerate(originals.items()):
        path.write_bytes([data[:3], data[:-1], data[:6] + b"\xff" * 4 + data[10:]][i % 3])
    repaired = drive("queue-record", ["--verify", tape, "--step-batch", 11], 2,
                     mods=mods, reuse_profile=True)
    assert "Replayed 950 ticks with matching observations" in repaired, repaired[-1400:]
    for path, data in originals.items():
        assert path.read_bytes() == data, f"Failed to recover {path.name}"
    print(f"  recovered {len(originals)} incomplete or invalid body caches")
    for workers, anchor in ((0, 0), (4, 200), (1, 600)):
        args = ["--verify", tape, "--step-batch", 17]
        if anchor:
            args += cache + ["--seek", anchor + 11]
        else:
            args += ["--rollback-check", "112:13:227"]
        # Worker timing and availability cannot change gameplay or IDs.
        disabled = {"LICH_DISABLE_SPAWN_RESERVE": "1", "LICH_DISABLE_ACTOR_PREFETCH": "1",
                    "LICH_DISABLE_INSTRUCTION_CACHE": "1"}
        with patch.dict(os.environ, disabled if workers == 0 else {}):
            result = drive(f"queue-verify-{workers}", args, workers, mods=mods)
        assert "Replayed 950 ticks with matching observations" in result, result[-1400:]
        if anchor:
            assert f"Restored tick {anchor}." in result
        else:
            assert "Verified rollback restored 112 after 13 speculative ticks" in result
        print(f"  wave queue verified from tick {anchor} with {workers} workers", flush=True)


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


def exercise(out, mode, level=LEVEL):
    single_team = mode == "survival"
    # Combat length can change with the AI model. Require the next wave
    # to deploy and derive seek anchors from the actual population changes.
    # Leave a full checkpoint window after the final staggered spawn,
    # including runs where the initial character contact shifts the fight.
    step, ticks = (300, 6600) if single_team else (720, 1650)
    players, bots = (1, 3) if single_team else (2, 2)
    name, route = mode, []
    commands = out / "commands.json"
    if single_team:
        # Keep the host near its guards. The campaign movement script runs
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
        # The opening wave can park a dormant actor before the first
        # checkpoint. Bracket the subsequent population change as well.
        before = max(1, (additions[0] - 1) // step) * step
        after = (additions[-1] // step + 1) * step
        assert 0 < before < additions[-1] < after < ticks - 12, (before, after, additions)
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
    special = parser.add_mutually_exclusive_group()
    special.add_argument("--endurance", action="store_true",
                        help="Run only the 18-minute Survival regression with the default cadence")
    special.add_argument("--scenery", action="store_true",
                         help="Test shared map pages, collision toggles, seeks and rollback on generated terrain")
    special.add_argument("--pvp-sites", action="store_true",
                         help="Replay authored and generated objective layouts across a checkpoint")
    special.add_argument("--crowd", type=Path, metavar="RED_HILLS_XML",
                         help="Verify a 48 vs 48 fight, rollback and seek using the installed 4_red_hills.xml")
    special.add_argument("--declarations", type=Path, metavar="FIGHT_TEST_XML",
                         help="Check replay declarations on temporary variants of the installed fight_test.xml")
    parser.add_argument("--script-tiers", action="store_true",
                        help="Record with the interpreter, verify with native code and seek with automatic tiering")
    parser.add_argument("modes", nargs="*", help="One or more of " + ", ".join(MODES))
    args = parser.parse_args()
    compare_tiers = args.script_tiers
    if (args.endurance or args.scenery or args.pvp_sites or args.declarations or args.crowd) and args.modes:
        parser.error("Specify a special test or a match suite")
    if any(m not in MODES for m in args.modes):
        parser.error("Unknown match mode")
    if {name for _, name in socket.if_nameindex()} != {"lo"}:
        parser.error("Start in an isolated network namespace with loopback up")
    output = Path(tempfile.mkdtemp(dir=os.environ.get("LICH_TEST_RUN_DIR", PROJECT / "target"), prefix="match-"))
    pin_client(output)
    instance.RUN_DIR = str(output)
    print(f"Test directory {output}", flush=True)
    if args.scenery or args.declarations:
        with patch.dict(os.environ, {"LICH_CHECKPOINT_TEST": "1", "LICH_CHECK_PLACEMENTS": "1",
                                    "LICH_TRACE_CHECKPOINT_TIME": "1"}):
            if args.declarations:
                declarations(output, args.declarations)
            else:
                scenery(output)
        raise SystemExit(0)
    if args.endurance:
        endurance(output)
        raise SystemExit(0)
    if args.crowd:
        crowd(output, args.crowd)
        raise SystemExit(0)
    (output / "commands.json").write_text(json.dumps(motion_commands()))
    if args.pvp_sites:
        exercise(output, "ctf", "Data/Levels/challenge/scrubby_hills.xml")
        exercise(output, "territories", LANDSCAPE)
        raise SystemExit(0)
    for key in args.modes or MODES:
        if key == "equipment-cleanup":
            equipment_cleanup(output)
            continue
        if key == "wave-queue":
            wave_queue(output)
            continue
        with patch.dict(os.environ, {"LICH_TRACE_ACTOR": "1"} if key == "team-switch" else {}):
            if key == "director":
                director(output)
            else:
                exercise(output, key)
