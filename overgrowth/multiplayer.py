"""Run the original loopback scenarios against two Rust game processes."""
import argparse
from importlib import import_module
import json
import math
import os
from pathlib import Path
import re
import socket
import sys
import time
import tempfile
import zlib

import sdk

PROJECT = Path(__file__).resolve().parents[1]
CLIENT = Path(os.environ.get("LICH_TEST_CLIENT", PROJECT / "target/release/lichenthrope-client")).resolve()
FORK = sdk.reference().resolve()
SUITES = {
    "bot-migration": ("bot_migration", "bot_migration"),
    "build": ("build", "mp_build"),
    "build-session": ("build", "mp_build_session"),
    "build-level": ("build", "mp_build_level"),
    "lobby-rollback": ("lobby_rollback", "lobby_rollback"),
    "profiles": ("player_profiles", "player_profiles"),
    "profile-victories": ("player_profiles", "profile_victories"),
    "profile-intermission": ("player_profiles", "profile_intermission"),
    "lobby-authority": ("lobby_authority", "lobby_authority"),
    "lobby-transport": ("mode_settings", "lobby_transport"),
    "party-launcher": ("party", "party_launcher"),
    "party-late": ("party", "party_late"),
    "lobby-defaults": ("mode_settings", "lobby_defaults"),
    "lobby-freeplay": ("mode_settings", "lobby_freeplay"),
    "lobby-bots": ("lobby_bots", "lobby_bots"),
    "saves": ("session_saves", "session_saves"),
    "versus-inventory": ("session_saves", "versus_inventory"),
    "save-grid": ("session_saves", "save_grid"),
    "slider-drag": ("gui_navigation", "slider_drag"),
    "pause-slider": ("gui_navigation", "pause_slider"),
    "handicaps": ("friendly_progression", "progression_handicaps"),
    "armor": ("progression_armor", "progression_shared_armor"),
    "purchases": ("progression_purchases", "progression_purchases"),
    "starting-items": ("progression_weapons", "progression_starting_weapons"),
    "inventory": ("progression_weapons_xp", "progression_inventory_save"),
    "weapon-xp": ("progression_weapons_xp", "progression_weapons_xp"),
    "objectives": ("objectives", "objectives"),
    "rulesets": ("rulesets", "lobby_rulesets"),
    "pvp-traits": ("pvp_traits", "pvp_traits"),
    "saved-hosts": ("saved_hosts", "saved_hosts"),
    "ctf": ("ctf", "ctf"),
    "ctf-director": ("ctf_director", "ctf_director"),
    "mod-state": ("session_mod_state", "session_mod_state"),
    "director": ("director", "director"),
    "director-authored": ("director", "director_authored"),
    "director-network": ("director", "director_network"),
    "director-rates": ("director", "director_rates"),
    "expert-director": ("insane", "expert_director"),
    "dynamic-casual": ("insane", "dynamic_casual"),
    "dynamic-expert": ("insane", "dynamic_expert"),
    "dynamic-insane": ("insane", "dynamic_insane"),
    "dynamic-survivors": ("insane", "dynamic_survivors"),
    "dynamic-body": ("insane", "dynamic_body"),
    "dynamic-network": ("insane", "dynamic_network"),
    "dynamic-save": ("insane", "dynamic_save"),
    "difficulty-ui": ("difficulty_ui", "difficulty_ui"),
    "difficulty-rates": ("difficulty_rates", "difficulty_rates"),
    "difficulty-hud": ("difficulty_hud", "difficulty_hud"),
    "survival-hud": ("survival_status_hud", "survival_status_hud"),
    "gameplay-mods": ("gameplay_mods", "gameplay_mods"),
    "arena": ("lobby_bot_arena", "roster_bots_arena"),
    "arena-saves": ("arena_saves", "arena_saves"),
    "lugaru-retry": ("newcampaign_local", "lugaru_solo_retry"),
    "campaign": ("campaign_checkpoint", "campaign_bot_checkpoints"),
    "scaling-legacy": ("campaign_scaling", "campaign_scaling"),
    "scaling": ("campaign_director", "campaign_scaling"),
    "campaign-director": ("campaign_director", "campaign_director"),
    "survival": ("survival", "survival_waves"),
    "survival-checkpoint": ("survival_checkpoint", "survival_checkpoint"),
    "survival-locator": ("survival", "survival_locator"),
    "survival-formation": ("survival", "survival_formation"),
    "survival-orders": ("survival", "survival_orders"),
    "survival-lobby": ("survival_lobby", "survival_lobby"),
    "survival-shop": ("survival_shop", "survival_shop"),
    "survival-downed": ("survival_shop", "survival_downed_host"),
    "survival-guard": ("bot_escort", "survival_bot_defense"),
    "survival-rewards": ("survival_rewards", "survival_rewards"),
    "wolfire-survivors": ("wolfire_survivors", "wolfire_survivors"),
    "survivors-opening": ("wolfire_survivors", "survivors_opening"),
    "shared-survivors": ("wolfire_survivors", "shared_survivors"),
    "survivors-save": ("wolfire_survivors", "survivors_save"),
    "survivors-bots": ("wolfire_survivors", "survivors_bots"),
    "survivors-teams": ("wolfire_survivors", "survivors_teams"),
    "escort": ("bot_escort", "bot_escort_stealth"),
    "escort-pvp": ("bot_escort", "bot_escort_stealth"),
    "reward-slots": ("progression_rewards", "checkpoint_reward_slots"),
    "xp-events": ("progression_rewards", "progression_rewards"),
    "level-ui": ("progression_ui", "progression_level_ui"),
    "shop-ui": ("progression_ui", "progression_ui"),
    "campaign-equipment": ("survival_shop", "campaign_race_equipment"),
    "deathmatch": ("deathmatch", "deathmatch"),
    "progression": ("friendly_progression", "friendly_progression"),
}
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--original", action="store_true", help="Use two native control processes")
tests = parser.add_mutually_exclusive_group()
tests.add_argument("--duel", action="store_true")
tests.add_argument("--combat", action="store_true")
tests.add_argument("--suite", choices=SUITES)
parser.add_argument("--legacy-shared", action="store_true",
                    help="Explicitly select shared coins when constructing a v1 Arena save")
parser.add_argument("--individual-arena", action="store_true",
                    help="Request individual Arena accounts for the guest-operated timed shop test")
parser.add_argument("--after-ko", action="store_true",
                    help="In --duel leave the guest down past the challenge failure timer before recovering")
parser.add_argument("--chat-cycles", type=int, default=0,
                    help="Repeat the armor test's chat and shop handoff, including held Enter")
args = parser.parse_args()
if args.chat_cycles < 0 or (args.chat_cycles and args.suite != "armor"):
    parser.error("--chat-cycles requires --suite armor and a positive count")
if args.after_ko and not args.duel:
    parser.error("--after-ko requires --duel")
if {name for _, name in socket.if_nameindex()} != {"lo"}:
    parser.error("Run multiplayer tests in an isolated loopback namespace. See overgrowth/PORT.md.")
if args.individual_arena and args.suite != "progression":
    parser.error("--individual-arena requires --suite progression")
if args.legacy_shared and args.suite != "arena-saves":
    parser.error("--legacy-shared requires --suite arena-saves")
REFERENCE = args.original
EDITOR_TEST = args.suite in ("build", "build-session", "build-level")
BUILD = Path(os.environ.get("OVERDONE_BUILD", FORK / "Build")).resolve()
OUTPUT = Path(os.environ.get("LICH_TEST_RUN_DIR", PROJECT / "target")).resolve() / ("loopback-reference" if REFERENCE else "loopback")
sys.path.insert(0, str(FORK / "Tools"))
os.environ["OGMP_EXE"] = str(BUILD / "OvergrowthOnline.bin.x86_64" if REFERENCE else CLIENT)
os.environ["OGMP_WORKDIR"] = str(FORK)
if not REFERENCE:
    os.environ.update(OGMP_WINDOW_ISOLATION="0", LICH_TEST_HIDE_WINDOW="1")
from ogmp import instance, scenarios, combat_suite

if EDITOR_TEST:
    # Keep saved levels and the non-ASCII "outside the installation"
    # transfer case entirely inside the test directory.
    OUTPUT = OUTPUT / args.suite
    OUTPUT.mkdir(parents=True, exist_ok=True)
    tempfile.tempdir = str(OUTPUT)
instance.RUN_DIR = str(OUTPUT)
instance.BASE_PORT = int(os.environ.get("LICH_TEST_PORT", "42853"))
OUTPUT.mkdir(exist_ok=True, parents=True)


def chat_cycles(suite, game, count):
    """Exercise editor focus and physical key repeat over a running shop."""
    bridge = game.bridge
    buyer = next(row["id"] for row in suite._rows(game) if row["host"])

    def view():
        return bridge.call("progression", actor=buyer, target=buyer)["view"]

    def chat_open():
        return any(w["name"] == "Online Chat Write" for w in bridge.call("ui_state")["windows"])

    for cycle in range(count):
        start = view()
        assert start["shop_open"] and start["floor_sale_count"] == 0, cycle
        suite._code(game, 'CreateObject("Data/Items/flint_knife.xml",true);')
        bridge.wait(lambda: view()["floor_sale_count"] == 1, 5, what="one loose dagger")
        bridge.call("key", key="Return", down=True)
        bridge.wait(chat_open, 5, what="open chat over shared shop")
        if cycle % 2 == 0:
            # Longer than the initial key repeat delay, including at low FPS.
            time.sleep(0.55)
            assert chat_open(), ("opening Enter submitted chat", cycle)
        bridge.call("key", key="Return", down=False)
        bridge.call("key", key="F")
        typing = view()
        assert typing["held"] == start["held"] and typing["floor_sale_count"] == 1, cycle
        bridge.call("key", key="Return", down=True)
        bridge.wait(lambda: not chat_open(), 5, what="close chat on next Enter")
        bridge.call("key", key="Return", down=False)
        bridge.wait(lambda: not bridge.call("ui_state")["want_text_input"], 5, what="restore focus")
        bridge.call("key", key="F")
        bridge.wait(lambda: view()["held"] == start["held"] + typing["floor_sale_price"], 5, what="single floor sale")
        assert not chat_open() and view()["floor_sale_count"] == 0, cycle


# Red Hills has a "defeat all" objective. If the last guard falls while
# setting up the duel, its victory menu steals input from the test drivers.
# For the practice run leave one extra inert NPC alive outside the fight.
def practice_session(*args, **kwargs):
    host, clients = scenarios.session(*args, **kwargs)
    rosters = [sorted(p["id"] for p in scenarios.players(peer)) for peer in (host, *clients)]
    if len(rosters[0]) != 2 or any(ids != rosters[0] for ids in rosters):
        raise RuntimeError(f"Duel peers did not join the same two-player session: {rosters}")
    x, y, z = host.bridge.me()["pos"]
    spare = host.bridge.call("spawn", pos=[x+14, y+1, z+10], teams="reserve")["object_id"]
    host.bridge.call("exec", target=spare, code="this_mo.static_char=true; invincible=true; combat_allowed=false;")
    return host, clients


def by_actor(peer):
    return {c["common_id"]: c for c in peer.bridge.state()}


def compare_vitals(a, b, fighters):
    """Compare the same snapshot reads that appear in a failure trace."""
    if not fighters <= (a.keys() & b.keys()):
        raise RuntimeError("A duel participant is missing on at least one peer")
    gap = 0.0
    mismatches = []
    for actor in sorted(a.keys() & b.keys()):
        for key in ("temp_health", "blood_health", "permanent_health"):
            if actor in fighters or (key in a[actor] and key in b[actor]):
                gap = max(gap, abs(a[actor][key] - b[actor][key]))
        if a[actor].get("knocked_out") != b[actor].get("knocked_out"):
            mismatches.append(actor)
    return round(gap, 3), mismatches


def duel(ctx, profile="lan"):
    """Observe active damage and confirmation before health has regenerated."""
    host, (guest,) = practice_session(ctx, profile=profile)
    time.sleep(2.0)
    hi = host.bridge.me()["common_id"]
    gi = guest.bridge.me()["common_id"]
    if hi == gi:
        raise RuntimeError("Both peers claim the same avatar")
    x, y, z = guest.bridge.me()["pos"]
    if args.after_ko:
        # Stay on one team for a *real* challenge knockout. The local
        # character's script calls HasFocus through the same level as input.
        # Keep the second combatant awake and sample beyond the four-second
        # failure delay on the guest clock, even on slow software renderers.
        actor = guest.bridge.me()["id"]
        guest.bridge.call("exec", target=actor, code="SetKnockedOut(_dead);Ragdoll(_RGDL_LIMP);")
        guest.bridge.wait(lambda: by_actor(host)[gi]["knocked_out"], 15, what="guest down on host")
        start = guest.bridge.status()["game_time"]
        guest.bridge.wait(lambda: guest.bridge.status()["game_time"] >= start + 6, 75,
                          what="guest beyond the challenge timeout")
        for peer in (host, guest):
            bodies = by_actor(peer)
            assert bodies[gi]["knocked_out"] and not bodies[hi]["knocked_out"], peer.name
        marker = f"challenge_ko_{time.monotonic_ns()}="
        guest.bridge.call("exec", target=actor, code=f'Log(info,"{marker}"+(level.HasFocus()?1:0));')
        ctx.shot(guest, "spectating")
        guest.bridge.wait(lambda: marker in guest.log(), 8, what="challenge focus probe")
        assert marker+"0" in guest.log(), "a personal knockout trapped the guest in the results UI"
    for peer in (host, guest):
        local = by_actor(peer)
        for actor in (hi, gi):
            peer.bridge.call("exec", target=local[actor]["id"], code=(
                'ReadObjectFromID(this_mo.GetID()).GetScriptParams().'
                f'SetString("Teams", "duel_{actor}");'))
    metrics = {}
    failed = []
    for attacker, victim in ((guest, host), (host, guest)):
        # Put the idle defender's back toward the attacker. This isolates
        # replication from the ordinary chance of a clean block.
        facing = 1 if attacker is guest else -1
        yaw = -90 * facing
        for inst, sign in ((guest, 1), (host, -1)):
            inst.bridge.call("exec", target=inst.bridge.me()["id"], code=(
                'UnTether(); Recover(); SetState(_movement_state);'
                f'this_mo.position=vec3({x+.4-sign*.4},{y+.1},{z});this_mo.velocity=vec3(0);'
                f'this_mo.SetRotationFromFacing(vec3({facing},0,0));'
                f'target_rotation={yaw};cam_rotation={yaw};FixDiscontinuity();'))
        time.sleep(1)
        before_attacker, before_victim = combat_suite._counters(attacker, victim)
        too_far = combat_suite._online(victim)["hits_out_of_range"]
        minimum = [1., 1.]
        actor = victim.bridge.me()["common_id"]
        try:
            for step in range(24):
                if step % 4 == 0:
                    attacker.bridge.hold(steps=32, attack=1.)
                time.sleep(.17)
                for i, peer in enumerate((attacker,victim)):
                    body = by_actor(peer)[actor]
                    health = min(body["temp_health"], body["blood_health"])
                    minimum[i] = min(minimum[i], health)
                if max(minimum) < .98:
                    break
        finally:
            attacker.bridge.release_all()
        # Releasing attack doesn't cancel queued swings. A ragdoll can
        # also take damage on landing without sending another hit request.
        # Start the interpolation interval at the last *local* damage or
        # confirmation. Never inspect the receiving proxy to decide when
        # to sample it. Lost or stale updates must still fail the test.
        quiet = time.monotonic()
        timeout = quiet + 5
        previous = last_body = None
        local_impacts = interrupted = 0

        def took_damage(old, new):
            return old is not None and (
                any(new[k] < old[k] for k in ("blood_health", "temp_health", "permanent_health"))
                or new.get("knocked_out") != old.get("knocked_out")
            )

        while True:
            after_attacker, after_victim = combat_suite._counters(attacker, victim)
            sent = combat_suite._delta(before_attacker, after_attacker)
            received = combat_suite._delta(before_victim, after_victim)
            owner = by_actor(victim)[actor]
            now = time.monotonic()
            damaged = took_damage(last_body, owner)
            last_body = owner
            local_impacts += int(damaged)
            if damaged or previous != (sent, received):
                quiet, previous = now, (sent, received)
            complete = 0 < sent["hits_requested"] == received["hits_resolved"] == sent["hit_results"]
            if complete and now - quiet >= .55:
                # Bracket the proxy read by two authority observations. A
                # landing between RPCs can change health *after* we read the
                # proxy. Restart only for a new impact on the owner, never
                # based on agreement with the proxy or on network delay.
                start = time.monotonic()
                a, b = by_actor(attacker), by_actor(victim)
                if not took_damage(owner, b[actor]):
                    break
                local_impacts += 1
                interrupted += 1
                last_body = b[actor]
                now = quiet = time.monotonic()
            if now >= timeout:
                failed.append(f"{attacker.name} combat did not settle")
                start = time.monotonic()
                a, b = by_actor(attacker), by_actor(victim)
                break
            time.sleep(.05)
        gap, mismatches = compare_vitals(a, b, {hi, gi})
        if gap > .02 or mismatches:
            # Report the exact failing sample, including spectators, before
            # collecting later samples. Only the initial comparison counts.
            samples = []
            fields = ("id", "proxy", "temp_health", "blood_health", "permanent_health",
                      "knocked_out", "net_delay_ms", "net_frames")
            for i in range(11):
                if i:
                    a, b = by_actor(attacker), by_actor(victim)
                samples.append([round(time.monotonic() - start, 3),
                    {key: [{k: row.get(k) for k in fields} for row in (a[key], b[key])]
                     for key in sorted(a.keys() & b.keys())}])
                if i:
                    time.sleep(.075)
            path = OUTPUT / (attacker.name+"-vitals.json")
            path.write_text(json.dumps(dict(actor=actor, samples=samples),indent=1)+"\n")
        metrics[attacker.name] = dict(requested=sent["hits_requested"], resolved=received["hits_resolved"],
                                      answered=sent["hit_results"], minimum=minimum, health_gap=gap,
                                      local_damage_samples=local_impacts, interrupted_reads=interrupted,
                                      quiet_ms=round((start-quiet)*1000),
                                      out_of_range=combat_suite._online(victim)["hits_out_of_range"] - too_far, mismatches=mismatches)
        if not (0 < sent["hits_requested"] == received["hits_resolved"] == sent["hit_results"]):
            failed.append(f"{attacker.name} had unanswered hits")
        if max(minimum) >= .98 or gap > .02 or mismatches:
            failed.append(f"{attacker.name} damage failed to replicate")
        for peer in (attacker, victim):
            peer.capture(OUTPUT / f"{peer.name}-duel-{attacker.name}.png")
    for peer in (host, guest):
        failed.extend(scenarios.script_errors(peer))
    return {"passed": not failed, "metrics": metrics, "notes": failed}


def open_compact_players(guest):
    """The 900px handicap fixture predates the compact lobby's Players tab."""
    guest.bridge.wait(
        lambda: any(w["name"] in ("Lobby", "Players") for w in guest.bridge.call("ui_state")["windows"]),
        20, what="compact lobby header",
    )

    def press(key):
        for down in (True, False):
            guest.bridge.call("key", key=key, down=down)
            time.sleep(.09)

    for _ in range(10):
        state = guest.bridge.status()
        if state["ui_nav_window"].startswith("Players"):
            return
        # Inspect keyboard focus and use the same activation path as a player.
        if state["ui_nav_id"] == zlib.crc32(b"Players", state["ui_nav_window_id"]):
            press("Space")
            return
        press("Left" if state["ui_nav_window"] == "Lobby" else "Up")
    raise AssertionError("Could not focus the Players shortcut in the compact lobby")


class GameContext(scenarios.Context):
    # The automation bridge and game listener are independent sockets.
    # Never let a failed test host redirect a guest to an existing game.
    game_port = None
    listener = None

    def measure_combat(self, fight):
        # Reuse the driver's own observations, so the measurement does not
        # add a game frame between facing a target and sending an input.
        def measured(bots, seconds):
            if len(bots) != 1 or bots[0].target_id is None:
                return fight(bots, seconds)
            bot = bots[0]
            self.chasing = bot
            self.ranges = []
            self.target_health = []
            self.ownership = {}
            self.vertical = []
            start = bot.inst.bridge.status()["game_time"]
            # The upstream harness drives by wall time. With two clients
            # rendering in software a 14 s duel can cover fewer than 5 s of
            # gameplay. Drive the same bot for the requested game duration.
            # Read the clock between batches, never between aim and attack.
            deadline = time.monotonic() + max(60, 12 * seconds)
            elapsed = 0.0
            try:
                while elapsed < seconds:
                    for _ in range(4):
                        bot.step()
                    elapsed = bot.inst.bridge.status()["game_time"] - start
                    if elapsed < 0 or time.monotonic() > deadline:
                        raise AssertionError(f"Combat clock stalled or reset after {elapsed}s")
            finally:
                bot.inst.bridge.release_all()
                self.chasing = None
                probe = dict(
                    steps=len(self.ranges), in_range=sum(d <= 1.6 for d in self.ranges),
                    closest_m=round(min(self.ranges), 3) if self.ranges else None,
                    attacks=bot.attacks,
                    attacker_states=self.ownership,
                    min_height_gap=round(min(self.vertical), 3) if self.vertical else None,
                    game_seconds=round(bot.inst.bridge.status()["game_time"] - start, 3),
                )
                # The original suite heals both avatars between the two attack
                # directions and samples only after the second fight. Retain
                # both traces, without changing the original pass criteria.
                if self.target_health:
                    probe.update(min_temp=min(h[0] for h in self.target_health),
                                 min_blood=min(h[1] for h in self.target_health),
                                 knockouts=max(h[2] for h in self.target_health))
                if not hasattr(self, "guard_probe"):
                    self.guard_probe = probe
                    self.attack_probes = []
                else:
                    self.attack_probes.append(dict(attacker=bot.inst.name, **probe))
        return measured

    def guarded_call(self, inst, call, cmd, timeout=30.0, **options):
        if cmd == "progression" and "action" in options:
            # The synchronous fixture asks whether the reducer accepted an
            # action. A queued input alone says nothing about its outcome.
            reply = call(cmd, timeout=timeout, **options)
            if not reply.get("awaiting_order"):
                return reply
            query = {k: options[k] for k in ("actor", "target") if k in options}
            def decision():
                reply = call(cmd, timeout=timeout, **query)
                return reply if "order_accepted" in reply else None
            result = inst.bridge.wait(decision, timeout, step=.02,
                                      what=f"simulation decision for {options['action']}")
            result["submitted"] = result["order_accepted"]
            return result
        if cmd == "build" and EDITOR_TEST:
            if options.get("save_to"):
                destination = Path(options["save_to"]).resolve()
                if not destination.is_relative_to(OUTPUT):
                    raise ValueError(f"Outside the build fixture: {destination}")
                result = call(cmd, timeout=timeout, **options)
                if not result.get("save_to_ok"):
                    raise AssertionError(f"Save As failed for {destination}")
                self.build_saved = True
                return result
            if (options.get("save") or options.get("answer_save")) and not getattr(self, "build_saved", False):
                raise ValueError("No disposable Save As target for the editor")

        # Map loading is synchronous. The diagnostic bridge cannot reply
        # mid-load, even though the lobby join allows 180 s to finish.
        if cmd == "status" and timeout == 30.0:
            timeout = 120.0
        if cmd == "state" and (bot := getattr(self, "chasing", None)) and inst is bot.inst:
            result = call(cmd, timeout=timeout, **options)
            positions = {actor["id"]: actor["pos"] for actor in result["characters"]}
            p, q = positions.get(result["my_avatar"]), positions.get(bot.target_id)
            if p and q:
                self.ranges.append(math.hypot(p[0] - q[0], p[2] - q[2]))
                self.vertical.append(abs(p[1] - q[1]))
                actor = next(c for c in result["characters"] if c["id"] == result["my_avatar"])
                key = ", ".join(f"{k}={actor.get(k)}" for k in (
                    "id", "controller_id", "controlled", "proxy", "knocked_out", "state"))
                self.ownership[key] = 1 + self.ownership.get(key, 0)
                target = next(c for c in result["characters"] if c["id"] == bot.target_id)
                self.target_health.append((target.get("temp_health", 1.0), target.get("blood_health", 1.0),
                                           target.get("knocked_out", 0)))
            return result
        if (args.suite == "campaign" and
                ((cmd == "key" and options.get("key") in ("E", "Q")) or
                 (cmd == "virtual_pad" and options.get("action") == "button" and options.get("button") in (9, 10)))):
            # Spectator cycling is sampled in the fixed update. Both the
            # down and the up transition need to reach the simulation.
            result = call(cmd, timeout=timeout, **options)
            after = call("status")
            if after["level_loaded"] and not after["paused"]:
                inst.bridge.wait(lambda: call("status")["game_time"] >= after["game_time"] + 2 / 120,
                                 5, what="spectator control sampled by fixed steps")
            return result
        if (args.suite == "lobby-bots" and inst.name == "lobby_bots_solo" and cmd == "input"
                and options.get("hold") == {"up": 1} and options.get("steps") == 200):
            # An explicit release after a wall-clock sleep must not truncate
            # the 200-tick movement pulse. Do not change the game input.
            result = call(cmd, timeout=timeout, **options)
            start = call("status")["game_time"]
            inst.bridge.wait(lambda: call("status")["game_time"] - start >= options["steps"] / 120,
                             60, what="ally follow movement sampled by the simulation")
            return result
        if (args.suite == "campaign" and cmd == "exec" and options.get("target") == "level"
                and 'c.ReceiveScriptMessage("set_combat_allowed false");c.static_char=true;' in options.get("code", "")):
            # A checkpoint can place a companion just above sloped ground.
            # aschar.as skips *all* physics in static mode, including landing.
            # Keep combat off, but never freeze a body in mid-air and then
            # ask the test to wait for it to land. Do not change on_ground.
            options["code"] = options["code"].replace(
                "c.static_char=true;", 'c.static_char=c.GetBoolVar("on_ground");')
        if args.suite == "campaign" and cmd == "exec" and "SetKnockedOut(_dead);" in options.get("code", ""):
            result = call(cmd, timeout=timeout, **options)
            after = call("status", timeout=timeout)
            if len(after["online"]["players"]) == 1:
                # goal_level.as ignores solo retry until a second of *game*
                # time after knockout. The upstream wall-clock delay can
                # cover fewer than 30 ticks on a software renderer. Keep
                # the original input and verify it precedes the auto reset.
                inst.solo_retry = (after["game_time"], options["target"])
            return result
        if (args.suite == "campaign" and cmd == "input" and options.get("hold", {}).get("attack")
                and getattr(inst, "solo_retry", None)):
            start, avatar = inst.solo_retry
            inst.solo_retry = None
            inst.bridge.wait(lambda: call("status")["game_time"] >= start + 1.1,
                             20, what="solo retry enabled in game time")
            actor = next(c for c in call("state")["characters"] if c["id"] == avatar)
            pressed = call("status")["game_time"]
            elapsed = pressed - start
            assert actor["knocked_out"] != 0 and elapsed < 4, ("missed manual retry window", elapsed)
            # The diagnostic socket can process a press and a release
            # before even one simulation step on a busy software renderer.
            # Let the original eight-tick pulse run, without repeating it.
            result = call(cmd, timeout=timeout, **options)
            inst.bridge.wait(lambda: call("status")["game_time"] >= pressed + 8 / 120,
                             10, what="solo retry pulse sampled by fixed steps")
            alive = next(c for c in call("state")["characters"] if c["id"] == avatar)
            now = call("status")["game_time"]
            assert now < start + 5, ("solo retry reached the automatic reset deadline", now - start)
            assert alive["knocked_out"] == 0, ("attack did not trigger a manual retry", now - start)
            return result
        if (args.suite == "campaign" and cmd == "input" and options.get("hold") == {"attack": 1}
                and options.get("steps") == 8):
            # Repeat the solo safeguard for the remote spectator and P2.
            # The level samples the leading edge on their local simulation.
            # In particular, the bridge can service release_all before the
            # next tick when rendering two clients on the CPU.
            start = call("status")["game_time"]
            result = call(cmd, timeout=timeout, **options)
            inst.bridge.wait(lambda: call("status")["game_time"] >= start + 8 / 120,
                             3, what="spectator attack sampled by eight fixed steps")
            return result
        if (args.combat and inst.name == "host" and cmd == "exec"
                and options.get("code") == "Recover();"):
            # The upstream movement probe waits only for ragdoll (4).
            # On low frame rates its entire movement input can land in
            # ground/get-up (1). Check local ownership and wait for actual
            # movement state (0). Never force a state or change the avatar.
            result = call(cmd, timeout=timeout, **options)
            start = time.monotonic()
            game_start = call("status")["game_time"]
            self.recovery = []
            while True:
                roster = call("state", timeout=timeout)["characters"]
                body = next(row for row in roster if row["id"] == options["target"])
                elapsed = time.monotonic() - start
                game_elapsed = call("status")["game_time"] - game_start
                state = (body["state"], body["controlled"], body["proxy"], body["knocked_out"])
                if not self.recovery or self.recovery[-1]["state"] != state:
                    self.recovery.append(dict(state=state, game_s=round(game_elapsed, 3), wall_s=round(elapsed, 3)))
                if not 0 <= game_elapsed < 8 or elapsed >= 60:
                    raise AssertionError(f"Throw handback timed out at {game_elapsed:.3f} game seconds "
                                         f"({elapsed:.2f}s wall). Transitions {self.recovery}")
                if state == (0, True, False, 0):
                    self.recovered_after = elapsed
                    self.throw_actor = options["target"]
                    self.throw_samples = []
                    return result
                time.sleep(.12)
        if (args.combat and inst.name == "host" and hasattr(self, "throw_actor")
                and cmd == "input" and (options.get("hold") == {"up": 1.0} or options.get("release_all"))):
            # The driver's 1.2 wall seconds can be well under half a game
            # second on llvmpipe. Limit the pulse itself to exactly 144
            # steps and wait before releasing, as in the lobby-bot test.
            if "hold" in options:
                options["steps"] = 144
                reply = call(cmd, timeout=timeout, **options)
                self.throw_start = call("status")["game_time"]
                stamp = self.throw_start
            elif hasattr(self, "throw_start"):
                inst.bridge.wait(lambda: call("status")["game_time"] >= self.throw_start + 144 / 120,
                                 30, what="post-throw movement sampled by 144 steps")
                reply = call(cmd, timeout=timeout, **options)
                stamp = call("status")["game_time"]
                del self.throw_start
            else:
                return call(cmd, timeout=timeout, **options)
            actor = next(c for c in call("state")["characters"] if c["id"] == self.throw_actor)
            self.throw_samples.append({
                "action": "start" if "hold" in options else "end", "game_time": stamp,
                **{key: actor[key] for key in ("state", "controlled", "proxy", "pos", "knocked_out")},
            })
            return reply
        if cmd == "state" and not (args.suite or args.duel or args.combat):
            # The upstream connect probe uses the same "id" to compare
            # motion in both views. An actor spawned at host ID 278 can
            # legitimately have local ID 3 on the guest. Only normalize
            # this read-only probe. Script calls still require local IDs.
            result = call(cmd, timeout=timeout, **options)
            own = result.get("my_avatar")
            for actor in result["characters"]:
                local = actor["id"]
                actor["local_id"] = local
                actor["id"] = actor["common_id"]
                if local == own:
                    result["my_avatar"] = actor["common_id"]
            return result
        if (args.suite == "handicaps" and cmd == "menu" and
                options.get("script") == "multiplayer_lobby.as" and inst.name == "handicap_guest"):
            result = call(cmd, timeout=timeout, **options)
            open_compact_players(inst)
            return result
        if args.suite == "profile-intermission" and cmd == "exec" and options.get("target") == "menu":
            # The roll-only migration fixture expects both players to be
            # shoppers. In the shared shop the guest watches the host spend coins.
            selector = 'LobbySetModeSetting("progression_timer",0);LobbyStart();'
            options["code"] = options["code"].replace(
                selector, 'LobbySetModeSetting("progression_shared",0);' + selector)
        if args.suite == "handicaps" and cmd == "exec" and options.get("target") == "menu":
            # game_setup.as synchronizes controller_player with the most
            # recent input every Update. Submit the simulated seat and its
            # action together, so a render between probes can't change it.
            code = options["code"]
            if re.fullmatch(r"SetControllerPlayer\([01]\);", code):
                inst.pending_seat = code
            elif getattr(inst, "pending_seat", None):
                options["code"] = inst.pending_seat + code
                inst.pending_seat = None
        if cmd == "host" and (not args.suite or EDITOR_TEST):
            with socket.socket(socket.AF_INET, socket.SOCK_DGRAM) as sock:
                sock.bind(("0.0.0.0", 0))
                port = sock.getsockname()[1]
            if port == 25744:
                raise RuntimeError("Refusing to use the default game port for a test")
            self.game_port, self.listener = port, inst
            options["port"] = port
        elif cmd == "connect":
            if args.suite and not EDITOR_TEST:
                # The packaged suites use fixed ports in their lobby scripts.
                endpoint = options.get("ip", "")
                if args.suite == "lobby-bots" and endpoint == "127.0.0.1":
                    # This scenario passes the test port in both instance
                    # configs. Expand the endpoint before checking its owner.
                    configured = os.environ.get("OGMP_BOTS_PORT", "26964")
                    endpoint = f"127.0.0.1:{configured}"
                    options.update(ip=endpoint, port=int(configured))
                if not re.fullmatch(r"(?:127\.0\.0\.1|localhost):[0-9]+", endpoint):
                    raise RuntimeError(f"Missing explicit loopback endpoint: {endpoint}")
                port = int(endpoint.split(":")[1])
                hosts = [peer for peer in self.instances if peer is not inst]
            else:
                port, hosts = self.game_port, [self.listener]
            if not port or port == 25744 or port > 65535:
                raise RuntimeError("Missing a dedicated loopback game port")
            marker = re.compile((rb"GNS: " if REFERENCE else rb"QUIC ") + rb"listening on port " + str(port).encode() + rb"\b")

            def listening(peer):
                if not peer.alive() or not peer.bridge.status()["online"]["hosting"]:
                    return False
                # A successful host request can return before the log writer
                # flushes. Check the actual bound descriptor in that process
                # as well as its current hosting state. This also rejects stale
                # log files and a different process holding the requested port.
                if sys.platform.startswith("linux"):
                    proc = Path("/proc") / str(peer.pid)
                    try:
                        bound = {f"socket:[{row[9]}]" for proto in ("udp", "udp6")
                                 if (proc / "net" / proto).exists()
                                 for line in (proc / "net" / proto).read_text().splitlines()[1:]
                                 if len(row := line.split()) >= 10
                                 and int(row[1].split(":")[-1], 16) == port}
                        for descriptor in (proc / "fd").iterdir():
                            try:
                                if os.readlink(descriptor) in bound:
                                    return True
                            except FileNotFoundError:
                                continue
                    except OSError:
                        pass
                    return False
                logs = (Path(peer.dir) / "console.log", Path(peer.writedir) / "logfile.txt")
                return any(log.is_file() and marker.search(log.read_bytes()) for log in logs)

            deadline = time.monotonic() + 6
            while time.monotonic() < deadline:
                if any(listening(peer) for peer in hosts):
                    break
                time.sleep(.05)
            else:
                raise RuntimeError(f"No live test host confirmed port {port}, refusing to connect")
            if not args.suite or EDITOR_TEST:
                options.update(ip=f"127.0.0.1:{port}", port=port)
            if args.suite in ("lobby-rollback", "bot-migration"):
                # These scenarios predate generated guest names. Give each
                # participant the scenario's identity using the real lobby
                # editor before its first roster snapshot.
                host = self.instances[0]
                def roster():
                    return {p["id"]: p["name"] for p in host.bridge.status()["online"]["players"]}
                before = set(roster())
                result = call(cmd, timeout=timeout, **options)
                host.bridge.wait(lambda: len(set(roster()) - before) == 1, 25, what="new human seat")
                seat, = set(roster()) - before
                inst.bridge.wait(lambda: any(p["id"] == seat for p in
                                 inst.bridge.status()["online"]["players"]), 25, what="connected player")
                for peer, player in ((host, 255), (inst, seat)):
                    name = peer.fixture_name
                    if roster()[player] != name:
                        peer.bridge.call("exec", target="menu", code=(
                            f'LobbyProfileEdit({player},"create","",{json.dumps(name)});'))
                        host.bridge.wait(lambda: roster().get(player) == name, 10,
                                         what=f"migration profile {name}")
                return result
        return call(cmd, timeout=timeout, **options)

    def instance(self, name, **kwargs):
        if args.suite == "arena" and os.environ.get("LIBGL_ALWAYS_SOFTWARE"):
            # The original 720p fixture allows 40 wall seconds for the wait
            # and intro. llvmpipe can advance fewer than 3 game seconds in
            # that time. Preserve its clocks, roster and phase assertions.
            from ogmp.campaign_scaling_suite import RENDER_KEYS
            kwargs.update(width=544, height=306, keys={**RENDER_KEYS, **kwargs.get("keys", {})})
        if EDITOR_TEST:
            # Four concurrent software renderers still need to meet the
            # editor's realtime clock assertions on a headless test host.
            kwargs.setdefault("width", 512)
            kwargs.setdefault("height", 288)
            kwargs["keys"] = {
                "texture_reduce": "3", "multisample": "1", "detail_objects": "0",
                "particle_field": "0", "depth_of_field": "0",
                "limit_fps_in_game": "true", "max_frame_rate": "30",
                **kwargs.get("keys", {}),
            }
        # Check this instance's control port before launching the process.
        with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as sock:
            sock.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
            sock.bind(("127.0.0.1", instance.BASE_PORT + len(self.instances)))
        inst = super().instance(name, **kwargs)
        inst.fixture_name = kwargs.get("keys", {}).get("playername")
        def guard():
            call = inst.bridge.call
            inst.bridge.call = lambda *a, **kw: self.guarded_call(inst, call, *a, **kw)

        # A cold load creates a new bridge. Keep the same loopback checks
        # and fixture inputs after restarting an instance with its old saves.
        start = inst.start
        def restart(*a, **kw):
            result = start(*a, **kw)
            guard()
            return result
        guard()
        inst.start = restart
        return inst


# The rulesets and profiles fixture creates a fresh session-rules tree and refuses to
# overwrite existing saves. Give each invocation its own scratch directory.
fixture = tempfile.TemporaryDirectory(prefix="fixture-", dir=OUTPUT) if args.suite in ("profiles","rulesets","inventory") else None
ctx = GameContext(fixture.name if fixture else str(OUTPUT))
try:
    if args.suite:
        module, function = SUITES[args.suite]
        # These original suites locate their read-only fixtures from the checkout.
        if args.suite in ("mod-state", "gameplay-mods"):
            os.chdir(FORK)
        if args.suite == "versus-inventory" and not REFERENCE:
            suite = import_module("save_inventory")
        elif args.suite == "arena-saves" and not REFERENCE:
            suite = import_module("save_arena")
        else:
            suite = import_module(module if module == "campaign_director" else f"ogmp.{module}_suite")
        if args.suite == "profile-intermission":
            # The first profile is now claimed by the host at lobby creation.
            # Free it for the guest who is supposed to win this fixture.
            probe = suite._probe
            def arena_winner(peer, expression, *a, **kw):
                result = probe(peer, expression, *a, **kw)
                if expression == "LobbyBeginHost()":
                    seat = next(row["id"] for row in suite._rows(peer) if row["host"])
                    assert probe(peer, f'LobbyProfileEdit({seat},"select","","")') == "true"
                if expression.startswith("LobbyProfileEdit(") and '"select"' in expression:
                    host = next(p for p in ctx.instances if p.name == "profile_arena_host")
                    host.bridge.wait(lambda: any(not p["host"] and p["name"] == "Round Winner"
                                                 for p in suite._rows(host)), 15, what="remote winner assigned")
                return result
            suite._probe = arena_winner
        if args.suite == "handicaps":
            # This scenario explicitly checks independent XP balances. The
            # current default is one shared account for all three players.
            probe = suite._probe
            def individual_xp(peer, expression, *a, **kw):
                result = probe(peer, expression, *a, **kw)
                if expression == 'LobbySetModeSetting("progression",1)':
                    assert probe(peer, 'LobbySetModeSetting("progression_shared",0)') == "true"
                    assert probe(peer, 'LobbyGetModeSetting("progression_shared")') == "0"
                return result
            suite._probe = individual_xp
        if args.individual_arena:
            # The campaign portion tests both modes. The Arena portion
            # expects a guest-operable store but never selects individual XP.
            # Set it explicitly using the lobby API, before the ten-second timer.
            probe = suite._probe
            def arena_shop(peer, expression, *a, **kw):
                if expression == 'LobbySetModeSetting("progression_timer",1)':
                    assert probe(peer, 'LobbySetModeSetting("progression_shared",0)') == "true"
                    assert probe(peer, 'LobbyGetModeSetting("progression_shared")') == "0"
                return probe(peer, expression, *a, **kw)
            suite._probe = arena_shop
        if args.legacy_shared:
            # The v1 save fixture needs an explicit 1. Today's lobby elides
            # untouched default values, and shared XP used to default to 0.
            # Exercise the actual UI commands before the fixture takes its
            # first save. Leave game files, the save reader and assertions alone.
            send = suite._code
            def explicit_sharing(peer, text, target="level"):
                select = 'LobbySetModeSetting("progression_shared",1);'
                if target == "menu":
                    text = text.replace(select, 'LobbySetModeSetting("progression_shared",0);' + select)
                return send(peer, text, target)
            suite._code = explicit_sharing
        result = getattr(suite, function)(ctx, **({"pvp": True} if args.suite == "escort-pvp" else {}))
        if args.suite == "survival-checkpoint" and "passed" not in result:
            # This fixture asserts state in-game and returns its counters directly.
            complete = result["loads"] == 2 and result["raiders"] >= 4 and result["floor_items"] >= 8
            result = {"passed": complete, "metrics": result}
        if args.chat_cycles:
            chat_cycles(suite, next(p for p in ctx.instances if p.name == "shared_armor_tiers"),
                        args.chat_cycles)
            result["metrics"]["chat_cycles"] = args.chat_cycles
        if args.suite == "survival" and not REFERENCE:
            # The shop is a native level API, also exercised directly by
            # survival_waves. Only these two bindings depend on stock source.
            assert any("Survival replay HUD and final clears bound" in peer.log()
                       for peer in ctx.instances), "Check the bundled Survival script and its digest"
    else:
        if args.combat:
            # Keep the same map objective alive as for the short duel.
            combat_suite.session = practice_session
            combat_suite._fight = ctx.measure_combat(combat_suite._fight)
        scenario = combat_suite.combat_session if args.combat else scenarios.connect
        result = (duel if args.duel else scenario)(ctx, profile="lan")
        if args.combat and hasattr(ctx, "guard_probe"):
            result["metrics"]["guard_probe"] = ctx.guard_probe
            result["metrics"]["attack_probes"] = ctx.attack_probes
        if args.combat and hasattr(ctx, "recovered_after"):
            result["metrics"]["throw"]["movement_control_s"] = round(ctx.recovered_after, 3)
            result["metrics"]["throw"]["movement_samples"] = ctx.throw_samples
            result["metrics"]["throw"]["recovery"] = ctx.recovery
    print(json.dumps(result, indent=2))
    assert result["passed"]
    if not (args.suite or args.duel or args.combat):
        assert result["metrics"]["view_error_median_m"] is not None, "No shared position samples"
finally:
    ctx.close()
    if fixture is not None:
        fixture.cleanup()

# The legacy transport and the Rust client use different protocols.
# Check each client after all of its service threads have stopped.
if not REFERENCE:
    for peer in ctx.instances:
        # Some scenarios deliberately close a peer early. A runtime abort
        # or allocator failure during shutdown is still a failed test.
        console = Path(peer.dir) / "console.log"
        if console.is_file():
            output = console.read_text(errors="replace")
            for marker in ("free(): invalid pointer", "corrupted size vs.", "double free or corruption",
                           "collection length does not match its element type", "panicked at ", "fatal runtime error:"):
                assert marker not in output, (peer.name, marker, output[-1800:])
