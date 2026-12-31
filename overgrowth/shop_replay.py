"""Run the real Survival shop on three render and job schedules.

Use an isolated loopback namespace. The two companion bots win the first
battery. An account that a GUI view alone creates or a bot whose script
initialization flag is lost on restore will cause a checksum mismatch.
"""
import argparse
import json
import os
from pathlib import Path
import re
import socket
import tempfile

from match_replay import LEVEL
from trace_diff import compare
from replay import PROJECT, drive, instance, pin_client

SETTINGS = {
    "survival_seed": 8,
    "progression": 1,
    "progression_shop": 1,
    "progression_timer": 0,
    "progression_shared": 1,
    "progression_gain_damage_coins": 1,
    "progression_gain_kill_coins": 1,
    "progression_levels": 0,
}


def settings(**overrides):
    return [v for name, value in (SETTINGS | overrides).items()
            if value is not None for v in ("--setting", f"{name}={value}")]


def survivors_settings():
    return settings(progression_levels=1, progression_shop=1, progression_gain_sale_coins=1, progression_timer=None,
                    challenge_dynamic_archetype=1, challenge_archetype=2,
                    progression_shared_xp=1, progression_shared_choices=0)


def receipts(log):
    return [(int(seat), result == 'true')
            for seat, result in re.findall(r"Shop command seat (\d+) accepted=(true|false)", log)]


# On this seed the final knockout is at 5712. Wait through the full
# 1200-tick victory camera, then checkpoint the still-open generation.
SHOP_TICK = 7300


def verify(out, anytime=False):
    anchor_tick = SHOP_TICK
    total = anchor_tick + 470
    orders = out / "orders.json"
    # A cleared battery advances the order generation even when its
    # automatic shop is turned off, expiring packets from the last one.
    generation = 1
    orders.write_text(json.dumps([
        # The command seat is human zero. It cannot impersonate a bot or
        # reuse an order issued for a different shop generation.
        dict(tick=anchor_tick + 40, actor=2, target=2, generation=1, shop="buy", key="speed"),
        dict(tick=anchor_tick + 41, actor=255, target=255, generation=0, shop="buy", key="speed"),
        dict(tick=anchor_tick + 68, actor=255, target=255, generation=generation, shop="buy", key="damage"),
        dict(tick=anchor_tick + 80, actor=255, target=255, generation=generation, shop="ready"),
    ]))
    # Opening the inventory is private UI. A buy must replay without
    # opening it, and a late Ready cannot pause or dismiss a live game.
    wanted = [(0, False), (0, False), (0, True), (0, not anytime)]
    tape = out / "shop.lct"
    cache = ["--checkpoint-cache", out / "points", "--checkpoint-every", anchor_tick]
    log = drive("shop-record", cache + settings(progression_shop_anytime=int(anytime), progression_levels=int(anytime)) + [
        "--match", "survival", "--players", 1, "--bots", 2, "--seed", 157,
        "--commands", orders, "--record", tape, "--ticks", total, "--step-batch", 12,
    ], 3, LEVEL)
    assert f"Recorded {total} ticks" in log and receipts(log) == wanted, receipts(log)
    print("Live shop accepted purchase and refused readiness" if anytime else "Intermission purchase and readiness accepted")
    for anchor, workers in ((0, 4), (anchor_tick, 2)):
        opts = cache + ["--verify", tape, "--step-batch", 17 if not anchor else 18]
        if anchor:
            opts.extend(["--seek", anchor + 12])
        result = drive(f"shop-verify-{anchor}", opts, workers)
        assert f"Replayed {total} ticks with matching observations" in result, result[-1300:]
        assert receipts(result) == wanted, receipts(result)
        if anchor:
            assert f"Restored tick {anchor}." in result, result[-1300:]
        print(f"Shop replay verified from tick {anchor} with {workers} workers")


def verify_rewards(out):
    """Rewind across the first draw, then seek from a checkpoint after it."""
    total = SHOP_TICK + 360
    stream = re.compile(r"Rule checksum (\d+) streams (\d+) ([0-9a-f]+)")
    os.environ["LICH_TRACE_WITNESS"] = str(total)
    orders = out / "idle.json"
    orders.write_text("[]")
    tape = out / "rewards.lct"
    cache = ["--checkpoint-cache", out / "rewards-cache", "--checkpoint-every", SHOP_TICK]
    log = drive("rewards-record", cache + [
        "--match", "survival", "--players", 1, "--bots", 2, "--seed", 157,
        "--commands", orders, "--record", tape, "--ticks", total, "--step-batch", 15,
        *settings(progression_levels=1, progression_shop=0, progression_shared_choices=1),
    ], 1, LEVEL)
    assert f"Recorded {total} ticks" in log, log[-1600:]
    draws = stream.findall(log)
    # The map seed and two dormant cursor values occupy 16 bytes. A
    # level draft activates the progression generator.
    tick = next(int(t) for t, size, _ in draws if int(size) > 16)
    assert 10 < tick < SHOP_TICK, tick
    print(f"First Survival reward draw at tick {tick}")
    start = tick - 6
    verify = drive("rewards-rewind", cache + [
        "--verify", tape, "--step-batch", 18, "--rollback-check", f"{start}:18"
    ], 2)
    assert f"Verified rollback restored {start} after 18 speculative ticks" in verify
    assert f"Replayed {total} ticks with matching observations" in verify
    for key in ("exp", "streams"):
        at_draw = rf"Rule checksum {tick} {key} (\d+ [0-9a-f]+)"
        expected = re.findall(at_draw, log)
        assert len(expected) == 1
        assert re.findall(at_draw, verify) == expected * 2, key
    later = drive("rewards-seek", cache + [
        "--verify", tape, "--step-batch", 11, "--seek", SHOP_TICK + 12
    ], 4)
    assert f"Restored tick {SHOP_TICK}." in later, later[-1600:]
    assert f"Replayed {total} ticks with matching observations" in later
    print("Reward and random state matched across rollback and post-reward checkpoint")


def verify_survivors(out):
    """An order priced before a checkpoint must stay intact through the next arrival."""
    tape = out / "continuous.lct"
    anchor = 960
    # Include the deployment and the full default 20-second arrival delay.
    total = 3600
    cache = ["--checkpoint-cache", out / "arrivals", "--checkpoint-every", anchor]
    rules = survivors_settings()
    log = drive("stream-record", cache + rules + [
        "--match", "wolfire_survivors", "--players", 1, "--bots", 1, "--seed", 157,
        "--record", tape, "--ticks", total, "--step-batch", 11,
    ], 2, LEVEL)
    assert f"Recorded {total} ticks" in log, log[-1500:]
    for name, workers, args in (
        ("rewind", 1, ["--rollback-check", "1072:18"]),
        ("seek", 4, ["--seek", anchor + 14]),
    ):
        result = drive("stream-" + name, cache + ["--verify", tape, "--step-batch", 17] + args, workers)
        if name == "rewind":
            assert "Verified rollback restored 1072 after 18 speculative ticks" in result
        else:
            assert f"Restored tick {anchor}." in result
        assert f"Replayed {total} ticks with matching observations" in result, result[-1500:]
    print("Continuous spawns matched across rollback and a change in worker count")


def endurance(out):
    """Cross several roster replacements, including reused enemy IDs."""
    total = 24000
    orders = out / "orders.json"
    orders.write_text(json.dumps([
        dict(tick=SHOP_TICK + 68, actor=255, target=255, generation=1, shop="buy", key="damage"),
        dict(tick=SHOP_TICK + 80, actor=255, target=255, generation=1, shop="ready"),
    ]))
    tape = out / "batteries.lct"
    common = ["--ticks", total, "--checkpoint-cache", out / "anchors", "--checkpoint-every", 600]
    runs = [
        ("record", 3, 22, LEVEL, [
            "--match", "survival", "--players", 1, "--bots", 2, "--seed", 157,
            "--commands", orders, "--record", tape, *settings(progression_timer=1),
        ]),
        # A new actor reuses the ID of a discarded corpse before the next
        # reward sweep at 17403. Restore immediately before the sweep, then
        # again from a much earlier tick under speculative execution.
        ("seek", 4, 37, "", ["--verify", tape, "--seek", 17401]),
        ("play", 0, 13, "", ["--verify", tape, "--rollback-check", "746:22:757"]),
    ]
    for name, workers, batch, level, options in runs:
        trace = out / f"{name}.trace"
        log = drive(name, common + options + ["--step-batch", batch, "--trace", trace],
                    workers, level, timeout=1440)
        if name in ("record", "play"):
            assert receipts(log) == [(0, True)] * 2, receipts(log)
        if name == "record":
            assert f"Recorded {total} ticks" in log, log[-1600:]
            print("Recorded purchases, battery transitions and enemy replacements", flush=True)
            continue
        assert f"Replayed {total} ticks with matching observations" in log, log[-1600:]
        if name == "seek":
            assert "Restored tick 17400." in log, log[-1600:]
        else:
            assert "Verified rollback restored 17400 after 22 speculative ticks" in log
        equal, message = compare(out / "record.trace", trace, overlap=name == "seek")
        assert equal, message
        print(name, message, flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    checks = parser.add_mutually_exclusive_group()
    checks.add_argument("--endurance", action="store_true", help="Check XP and recycled actor IDs over 24,000 ticks")
    checks.add_argument("--rewards", action="store_true", help="Check level choices across rollback")
    checks.add_argument("--anytime", action="store_true", help="Buy during live play with levels enabled")
    checks.add_argument("--survivors", action="store_true", help="Check continuous spawns and boss timing state")
    args = parser.parse_args()
    if {name for _, name in socket.if_nameindex()} != {"lo"}:
        raise SystemExit("Run in an isolated loopback network namespace")
    output = Path(tempfile.mkdtemp(dir=PROJECT / "target", prefix="shop-"))
    pin_client(output)
    instance.RUN_DIR = str(output)
    os.environ["OGMP_KEYS"] = "game_difficulty=0.8;auto_ledge_grab=false"
    os.environ["LICH_TRACE_ORDERS"] = "1"
    print(f"Test directory {output}", flush=True)
    if args.endurance:
        endurance(output)
    elif args.survivors:
        os.environ["OGMP_KEYS"] = "game_difficulty=1;difficulty_scaling=true;auto_ledge_grab=false"
        verify_survivors(output)
    elif args.rewards:
        verify_rewards(output)
    else:
        verify(output, args.anytime)
