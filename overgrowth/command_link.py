"""Two or more live games, distinct human controls, independent timers and worker counts.
Only run in a private network namespace, just like replay.py.
"""
from concurrent.futures import ThreadPoolExecutor
import argparse
import json
import math
import os
from pathlib import Path
import shlex
import socket
import re
import tempfile
from threading import Event, Thread
from time import monotonic

from replay import pin_client, pin_executable, PROJECT, drive, instance, point, scenarios
from replay_checks import rows as recorded_rows
from shop_replay import settings, receipts, survivors_settings
from ogmp.mode_settings_suite import _probe

LEVEL = "Data/Levels/t2/vs/ghostvscat.xml"


def assigned_seats(log, local, total):
    """The host admits concurrent guests in handshake order."""
    ready = re.findall(r"Command link ready, seats (\d+)-(\d+) of (\d+),", log)
    assert len(ready) == 1, ready
    first, last, count = map(int, ready[0])
    assert count == total and 1 <= first <= last <= total and last-first+1 == local, ready
    return range(first-1, last)


def check_script_events(log, seats, ownership):
    pattern = r"Read session input (\d+) (\d+) (-?\d+) (-?\d+) total (\d+)"
    received = {tuple(map(int, parts)) for parts in re.findall(pattern, log)}
    expected = set()
    for i, group in enumerate(ownership):
        for j, seat in enumerate(group):
            expected.add((seat, 100+sum(seats[:i])+j, -33, 7))
        expected.add((group[-1], 200+i, 86, -1))
    assert {r[:4] for r in received} == expected, received
    assert {r[4] for r in received} == set(range(1, len(expected)+1)), received
    print("Confirmed script events", sorted(received))


def delayed_link(addr):
    """An isolated, test-only loopback link. Add variable delays in each
    direction and split writes without teaching the engine about the test."""
    listener = socket.socket()
    listener.bind(("127.0.0.1", 0))
    listener.listen(1)
    proxy = "127.0.0.1:" + str(listener.getsockname()[1])

    def pump(source, destination, phase):
        try:
            while data := source.recv(4096):
                phase = (phase + 1) % 5
                Event().wait([.002, .017, .001, .009, .005][phase])
                destination.sendall(data[:7])
                destination.sendall(data[7:])
            destination.shutdown(socket.SHUT_WR)
        except OSError:
            return

    def serve():
        with listener:
            remote, _ = listener.accept()
        with remote, socket.create_connection(("127.0.0.1", int(addr.split(":")[-1]))) as local:
            for endpoint in (local, remote):
                endpoint.setsockopt(socket.IPPROTO_TCP, socket.TCP_NODELAY, 1)
            with ThreadPoolExecutor(1) as pool:
                reverse = pool.submit(pump, local, remote, 3)
                pump(remote, local, 0)
                reverse.result()

    relay = Thread(target=serve, daemon=True)
    relay.start()
    return proxy, relay


def verify_banner(screen, policy):
    """Check the full height of the warning stripe, below the score HUD."""
    from PIL import Image
    with Image.open(screen) as shot:
        # Instance uses a fixed 800x450 window here. SDL used to force it to
        # 800x480 and crop away the upper 30 rows of the actual overlay.
        assert shot.size == (800, 450)
        rgb = shot.convert("RGB")
        # The centered panel's left edge moves when the label or width changes.
        # Look for the tall solid stripe, avoiding a dependency on one X pixel.
        stripe = max(sum(max(abs(a - b) for a, b in zip(rgb.getpixel((x, y)), (255, 105, 83))) < 4
                         for y in range(57, 96))
                     for x in range(shot.width // 4, shot.width // 2))
        assert (stripe >= 36 if policy == "warn" else stripe < 4), (screen, stripe)


def desync_test(directory, clients, ticks, timeout, policy):
    """Mutate one live guest using the development bridge, outside the command stream."""
    def console(c):
        return (Path(c.dir) / "console.log").read_text(errors="replace")

    def marker(c):
        return re.findall(r"MULTIPLAYER DESYNC at simulation tick (\d+)", console(c))

    guest = clients[-1]
    guest.bridge.call("exec", target=guest.bridge.me()["id"],
                      code="this_mo.position += vec3(0.0f, 1.4f, 0.0f); blood_health *= 0.5f;")
    if policy != "crash":
        for c in clients:
            c.bridge.wait(lambda: marker(c), 60, what="divergent heartbeat")
        for c in clients:
            # Wait for a render frame following the heartbeat before capture.
            before = c.bridge.status()["game_time"]
            c.bridge.wait(lambda: c.bridge.status()["game_time"] > before, 15, what="continue play")
            screen = directory / f"{c.name}.png"
            assert c.capture(screen)
            verify_banner(screen, policy)
        # SessionSave is queued by the script. Check the previous on-disk
        # card after the game has finished, even if queuing itself succeeded.
        _probe(clients[0], "SessionSave(2)", "level")
    observations = []
    for c in clients:
        code = c.process.wait(timeout=timeout)
        log = console(c)
        assert not scenarios.script_errors(c), c.dir
        assert (code > 0 if policy == "crash" else code == 0), (code, log[-1200:])
        assert (directory / f"{c.name}.lct").read_bytes() == b"existing recording", log[-1200:]
        assert "Recorded " + str(ticks) + " ticks" not in log
        marks = set(marker(c))
        assert len(marks) == 1, log[-1200:]
        observations.append(int(marks.pop()))
        with (directory / f"{c.name}.trace").open() as trace:
            count = sum(1 for _ in trace)
        assert (count < ticks if policy == "crash" else count == ticks), (c.name, count)
    assert not (Path(clients[0].writedir) / "Data/SessionSaves/slot2.json").exists()
    assert not list(directory.glob("*.part*"))
    assert len(set(observations)) == 1, observations
    print(f"All {len(clients)} peers detected the fault at tick {observations[0]} "
          f"under {policy} policy and preserved their previous recordings")


def link_test(directory, ticks, delay, hardware=False, jitter=False, prediction=None, match=None, bots=2, seats=(1, 1), shop=None, save=False, guest_client=None, rollback=None, mod_input=False, pause=False, installed=(), guest_root=None, fault=None, watchdog=1, level=None, script_tiers=False, survivors=False):
    level = level or ("Data/Levels/Project60/4_red_hills.xml" if match else LEVEL)
    # Each additional local process also renders the full match. A guest
    # with prediction off may wait for the slowest renderer on every tick.
    # Scale the wall clock watchdog, never the simulated span or checks.
    load = max(1, len(seats) - 1) * watchdog
    simulation_timeout = max(180, 60 + ticks * load / 12)
    # Use the same temporary mod set when verifying the host save and the
    # final command history. The user's own mod activation file is not used.
    from xml.etree import ElementTree
    mods = [str(path) for path in installed]
    providers = []
    for path in installed:
        mod_id = ElementTree.parse(path / "mod.xml").findtext("Id")
        assert mod_id and mod_id.strip(), path
        providers.append(mod_id.strip())
    if mod_input:
        from input_mod import install
        mods.extend(install(directory))
    with socket.socket() as probe:
        probe.bind(("127.0.0.1", 0))
        addr = "127.0.0.1:" + str(probe.getsockname()[1])
    relays = []
    roles = ["host", "join"] + [f"join{i}" for i in range(2, len(seats))]
    mask = (1 << sum(seats)) - (1 << seats[0])
    clients = []
    for i, role in enumerate(roles):
        endpoint = addr
        if i and jitter:
            endpoint, relay = delayed_link(addr)
            relays.append(relay)
        path = directory / role
        if fault:
            path.with_suffix(".lct").write_bytes(b"existing recording")
        commands = [
            dict(tick=35 + 15*i, steps=120, key="look_right" if i else "look_left", depth=0.41),
            dict(tick=254 + 38*i, steps=385, key="up" if i else "right"),
            dict(tick=408 + 30*i, steps=25, key="jump"),
            dict(tick=522 + 19*i, steps=40, key="attack" if i else "crouch"),
        ]
        if jitter:
            commands.extend(dict(tick=t,steps=6,key="look_right" if i else "look_left",depth=0.08)
                            for t in range(180+i, ticks, 29))
        commands = [dict(item, player=j, tick=item["tick"] + j * 4)
                    for j in range(seats[i]) for item in commands]
        if mod_input:
            # Every local device generates one pulse at the same game time.
            commands.extend(dict(tick=315, player=j, mod_input="session-rules.test",
                                 code=100+sum(seats[:i])+j, arg0=-33, arg1=7)
                            for j in range(seats[i]))
        path.with_suffix(".json").write_text(json.dumps(commands))
        flags = ["--command-join" if i else "--command-host", endpoint, "--local-seats", seats[i],
                 "--ticks", ticks,
                 "--step-batch", 8 if i else 3, "--record", path.with_suffix(".lct")]
        # The host trace lets us check movement. Keep a real guest on the
        # fast path so diagnostics cannot hide skipped-tick errors.
        if i == 0 or fault:
            flags.extend(["--trace", path.with_suffix(".trace")])
        if match:
            flags.extend(["--match", match, "--bots", bots])
        if survivors:
            flags.extend(survivors_settings())
        if shop:
            os.environ["LICH_TRACE_ORDERS"] = "1"
            flags.extend(settings(progression_shared=int(shop == "shared")))
        if prediction is not None:
            flags.extend(["--prediction", prediction[i]])
        if not hardware:
            flags.extend(["--commands", path.with_suffix(".json")])
        if not i:
            flags.extend(["--seed", 157, "--command-delay", delay, "--command-peers", len(seats)-1])
        clients.append(instance.Instance(role,index=65+i,mods=mods,keys={"jobs": str((4*i)%7),
                                  # Opposite local check preferences must give identical
                                  # linked tapes, including through prediction and saves.
                                  "replay_checks": "1" if i else "2",
                                  "game_difficulty":"0.3" if i else "0.8",
                                  "auto_ledge_grab":"true" if i else "false"}, level=level,
                                         extra_args=shlex.join(map(str, flags))))
    host = clients[0]
    try:
        with ThreadPoolExecutor(len(clients)) as launch:
            started = launch.submit(host.start, 100)
            try:
                deadline = monotonic()+12
                while monotonic() < deadline:
                    log = Path(host.dir) / 'console.log'
                    if log.exists() and 'Command host listening' in log.read_text(errors='replace'):
                        break
                    if started.done():
                        started.result()
                    Event().wait(0.025)
                else:
                    raise TimeoutError("Command host did not start")
                # Only the child launch reads OGMP_EXE. The host has published
                # its listening socket, so no two launches race on this flag.
                pinned = os.environ["OGMP_EXE"]
                pinned_root = os.environ["OGMP_WORKDIR"]
                if guest_client:
                    os.environ["OGMP_EXE"] = str(guest_client)
                if guest_root:
                    os.environ["OGMP_WORKDIR"] = str(guest_root)
                if script_tiers:
                    # The listener proves that the host has already inherited
                    # the interpreter setting. Only new guests get eager code.
                    os.environ["LICH_AS_NATIVE"] = "eager"
                try:
                    connected = [launch.submit(c.start, 100) for c in clients[1:]]
                    for connection in connected:
                        connection.result()
                    started.result()
                finally:
                    os.environ["OGMP_EXE"] = pinned
                    os.environ["OGMP_WORKDIR"] = pinned_root
                    if script_tiers:
                        os.environ["LICH_AS_NATIVE"] = "auto"
            except BaseException:
                if host.process:
                    host.process.terminate()
                raise
        if match and ticks>=600:
            def views(client):
                # A cold level build can occupy the scene thread for longer
                # than the default bridge request timeout. Bound the complete
                # startup by the test watchdog, including the in-flight probe.
                limit = monotonic() + 60 * watchdog
                while client.alive() and monotonic() < limit:
                    status = client.bridge.call("status", timeout=max(.1, limit - monotonic()))
                    if status["level_loaded"] and status["game_time"] >= 0.5 and not status["dialogue_camera_control"]:
                        return status["render_views"]
                    Event().wait(.05)
                raise AssertionError(f"no gameplay viewport in {client.dir}")
            with ThreadPoolExecutor(len(clients)) as pool:
                displayed = list(pool.map(views, clients))
            print("Rendered local views", displayed)
            assert displayed == list(seats), (displayed, seats)
        if fault:
            return desync_test(directory, clients, ticks, simulation_timeout, fault)
        if pause:
            # Both machines see themselves as local controller zero. A guest
            # must neither own the host's menu nor inherit its permissions.
            guest=clients[1].bridge
            server=host.bridge
            def menu(b):
                b.call("key",key="Escape",down=True)
                Event().wait(.08)
                b.call("key",key="Escape",down=False)
                b.wait(lambda:b.status()["open_menu_players"] == [0],12,what="personal menu")
            def action(b, name="toggle_world_pause"):
                b.call("exec",target="player_menu",local_player=0,
                       code=f'imGUI.receiveMessage(IMMessage("{name}"));')
            # Remote menu focus must not swallow the host's input. Local
            # menu navigation must not steer a simulated avatar, either.
            server.call("key", key="W", down=True)
            guest.call("key", key="A", down=True)
            started=server.status()["game_time"]
            server.wait(lambda:server.status()["game_time"]>started+.4,10,what="players moving")
            menu(guest)
            assert not server.status()["open_menu_players"]
            action(guest)
            now=guest.status()["game_time"]
            guest.wait(lambda:guest.status()["game_time"]>now+0.6,10,what="guest pause refused")
            guest.call("key", key="A", down=False)
            server.call("key", key="W", down=False)
            menu(server)
            assert not server.status()["paused"]
            action(server)
            for c in clients:
                c.bridge.wait(lambda:c.bridge.status()["paused"],15,what="room paused")
            at=server.status()["game_time"]
            print("All paused", at,flush=True)
            action(guest)
            Event().wait(.55)
            for c in clients:
                state=c.bridge.status()
                assert state["paused"] and state["game_time"]==at, (state["paused"], state["game_time"], at)
            action(server)
            for b in [server,guest]:
                b.wait(lambda:not b.status()["paused"],12,what="resume world")
                action(b, "Continue")
                b.wait(lambda:not b.status()["open_menu_players"],12,what="close personal menu")
            print("Resumed",flush=True)
        if mod_input:
            # UI path. The guest's last controller has a different index in
            # the global match. An absent controller must be refused.
            for i,client in enumerate(clients):
                submit = 'SessionSubmitInput("session-rules.test",{},{} ,86,-1)'
                assert _probe(client,submit.format(seats[i],999),"level") == "false"
                assert _probe(client,submit.format(seats[i]-1,200+i),"level") == "true"
            print("Queued script events from",roles,flush=True)
        if save:
            # Submit mid-match, with non-empty prediction windows at both
            # ends. Only the host may capture a session card.
            host.bridge.wait(lambda: host.bridge.status()["game_time"] >= 4.0, 50 * load,
                             what="match in progress")
            assert _probe(clients[1], "SessionSave(2)", "level") == "false"
            assert _probe(host, "SessionSave(2)", "level") == "true"
            card = Path(host.writedir) / "Data/SessionSaves/slot2.json"
            host.bridge.wait(card.exists, 25, what="confirmed host save")
            meta = json.loads(card.read_text())
            snapshot = card.with_name(f"slot2-{meta['image_id']}.lct")
            prefix = snapshot.read_bytes()
            count = meta["timeline"]["ticks"]
            assert 430 < count < ticks, count
            assert count == int.from_bytes(prefix[-40:-32], 'little')
            assert not (Path(clients[1].writedir) / "Data/SessionSaves/slot2.json").exists()
            if mod_input:
                assert _probe(host, "ExportLeaked()", "level") == "false"
                assert "Test metadata visible during save" in (Path(host.dir) / "console.log").read_text(errors="replace")
            print("Confirmed host save at", count, "ticks", flush=True)
        if shop == "downed":
            # Individual intermissions don't wait for any knocked-out human.
            # Observe the ledger after the intermission starts even if there
            # was no frame in which a human could access an open shop.
            def recovered():
                result = host.bridge.call("progression", actor=255)
                if not result.get("ledger", {}).get("shop"):
                    return False
                assert not result["view"]["shop_open"], result["view"]
                return True
            host.bridge.wait(recovered, 140, what="bot survivors advanced to intermission")
        elif shop:
            # Use the live UI command path, not a scheduled command file. An
            # accepted gesture can be simulated repeatedly during correction
            # but may appear only once in the final, verified recording.
            for i, client in enumerate(clients[:1] if shop == "shared" else clients):
                status = client.bridge.status()
                humans = [p["id"] for p in status["online"]["players"] if not p.get("bot", False)]
                actor = 255 if not i else next(pid for pid in sorted(humans) if pid != 255)
                deadline = monotonic() + simulation_timeout
                while client.alive() and monotonic() < deadline:
                    state = client.bridge.call("progression", actor=actor)
                    view = state.get("view", {})
                    if view.get("shop_open"):
                        for verb, item in (("buy", "damage"), ("ready", "")):
                            result = client.bridge.call("progression", actor=actor, action=verb, key=item)
                            assert result.get("submitted"), result
                        print("Queued purchase and Ready on", roles[i], "actor", actor, flush=True)
                        break
                    Event().wait(.08)
                else:
                    raise AssertionError(f"no shop window on {roles[i]}")
        corrections = 0
        ownership = []
        for i, c in enumerate(clients):
            code = c.process.wait(timeout=simulation_timeout)
            log = (Path(c.dir)/'console.log').read_text(errors='replace')
            assert not scenarios.script_errors(c), c.dir
            if guest_root and c is not host:
                # Wine reports a Unix guest root through its Z: drive.
                # Match the exact mount, including the directory boundary.
                mounts = {line.split("Adding data path ", 1)[1].strip().rstrip("/")
                          for line in log.splitlines() if "Adding data path " in line}
                root = guest_root.as_posix().rstrip("/")
                expected_roots = {root, "Z:" + root} if root.startswith("/") else {root}
                assert mounts & expected_roots, f"Guest did not use {guest_root}"
            assert code == 0, log[-1600:]
            if script_tiers:
                assert ("AngelScript native mapped" in log) == (i != 0), c.dir
            ownership.append(assigned_seats(log, seats[i], sum(seats)))
            print(next(row for row in log.splitlines() if 'Command link:' in row))
            if pause:
                stopped=re.findall(r"Command session paused at tick (\d+)",log)
                resumed=re.findall(r"Command session resumed at tick (\d+)",log)
                assert len(stopped)==1 and stopped==resumed, (stopped,resumed)
                if c==host:
                    host_stop=stopped
                assert stopped==host_stop,(stopped,host_stop)
                print("Pause and resume boundary",stopped[0])
            assert f"difficulty 0.8, ledge assist mask {mask:#x}" in log, [
                row for row in log.splitlines() if "ledge assist mask" in row]
            summary = next(row for row in log.splitlines() if 'Prediction:' in row)
            print(summary)
            corrections += int(re.search(r"(\d+) corrections",summary).group(1))
            assert "DESYNC" not in log and f"Recorded {ticks} ticks" in log, log[-900:]
    finally:
        for c in clients:
            c.stop()
    for relay in relays:
        relay.join(timeout=4)
        assert not relay.is_alive(), "relay has not drained"
        if not hardware and (prediction is None or max(prediction) > 0):
            assert corrections > 0, "test did not exercise a rollback"
    assert ownership[0].start == 0, ownership
    assert sorted(n for r in ownership for n in r) == list(range(sum(seats))), ownership
    tape = directory / "host.lct"
    expected = tape.read_bytes()
    observations = recorded_rows(tape)
    assert len(observations) == ticks
    checks = {i for i, (_, h) in enumerate(observations, 1) if h is not None}
    assert checks == {1, ticks, *range(120, ticks + 1, 120)}, checks
    for provider in providers:
        assert provider.encode() in expected, f"{provider} missing from recorded environment"
    for name in roles[1:]:
        assert expected == (directory / f"{name}.lct").read_bytes(), name
    if save:
        assert expected.startswith(prefix[:-40]), "committed commands differ from the save"
        verify = drive("saved", ["--verify", snapshot, "--step-batch", 11], 1, mods=mods, timeout=simulation_timeout)
        assert f"Replayed {count} ticks with matching observations" in verify, verify[-1000:]
        print("Host save replay matched")
    paths = {}
    both_downed = recovered_together = False
    with (directory / 'host.trace').open() as rows:
        for row in rows:
            tick, subjects, *_ = json.loads(row)
            if shop == "downed":
                human_ko = [s["codes"][6] for s in subjects if s["codes"][2]]
                assert len(human_ko) == 2
                both_downed |= all(human_ko)
                recovered_together |= both_downed and not any(human_ko)
            for s in subjects:
                if s["codes"][2]:
                    paths.setdefault(s["codes"][0],[]).append(point(s))
    assert len(paths) == sum(seats) and all(len(p) == ticks for p in paths.values()), paths.keys()
    if not hardware:
        for p in paths.values():
            assert max(math.dist(p[240], pos) for pos in p[241:])>1, "missing human input"
    print(f"All {len(seats)} computers wrote identical {ticks}-tick command histories")
    extra = ["--rollback-check",rollback] if rollback else []
    log = drive("offline", ["--verify", tape, "--step-batch", 13] + extra, 2, mods=mods, timeout=simulation_timeout)
    if rollback:
        assert "Verified rollback restored" in log, log[-1300:]
    assert f"Replayed {ticks} ticks with matching observations" in log, log[-1400:]
    if mod_input:
        check_script_events(log, seats, ownership)
    if shop == "downed":
        assert both_downed and recovered_together and not receipts(log)
        print("Bots cleared the battery and both downed humans returned without submitting orders")
    elif shop:
        expected = [(0, True), (0, True)]
        if shop == "individual":
            expected.extend([(1, True), (1, True)])
        assert sorted(receipts(log)) == expected, receipts(log)
        print("Confirmed shop decisions", receipts(log))
    print("Offline replay matched")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--guest-root", type=lambda p: Path(p).resolve(strict=True),
                        help="Read game overrides on joining peers from this snapshot or installed root")
    parser.add_argument("--watchdog", type=int, choices=range(1, 9), default=1,
                        help="Multiply the startup, simulation and mid-match save timeouts for slow test builds")
    parser.add_argument("--guest-client", type=Path,
                        help="Run the joining peers with a different compiler build of this client")
    parser.add_argument("--rollback-check", metavar="START:DEPTH[:INTERVAL]",
                        help="Force corrections while verifying the confirmed recording")
    parser.add_argument("--ticks", type=int, default=1400)
    parser.add_argument("--delay", type=int, default=6)
    parser.add_argument("--pause", action="store_true", help="exercise linked personal menus and a shared pause")
    parser.add_argument("--hardware", action="store_true")
    parser.add_argument("--mod", type=Path, action="append", default=[],
                        help="copy an unpacked gameplay mod into every temporary profile")
    parser.add_argument("--mod-input", action="store_true", help="test script commands and checkpointed mod state")
    parser.add_argument("--jitter", action="store_true")
    parser.add_argument("--match", help="Also simulate a lobby mode with local bots on all peers")
    parser.add_argument("--save", action="store_true",
                        help="test host-only session saves against the final command history")
    parser.add_argument("--shop", choices=["shared", "individual", "downed"],
                        help="test live Survival purchases or both humans down at battery end")
    parser.add_argument("--survivors", action="store_true",
                        help="Run Wolfire Survivors with continuous arrivals and shared XP")
    parser.add_argument("--bots", type=int, default=2)
    parser.add_argument("--level", help="Run the match on this level, including a seeded Data/Levels/_gen path")
    parser.add_argument("--script-tiers", action="store_true",
                        help="Use the interpreter on the host, eager native spans on guests and auto for replay")
    parser.add_argument("--prediction", type=int, nargs="+", metavar="WINDOW")
    parser.add_argument("--seats", type=int, nargs="+", default=[1,1],
                        help="local seats on host and each guest, e.g. --seats 1 2 1")
    parser.add_argument("--fault", choices=("warn", "log", "crash"),
                        help="Force a divergent guest via the test bridge and verify the policy")
    args = parser.parse_args()
    if args.survivors:
        if args.shop or args.match not in (None, "wolfire_survivors"):
            parser.error("Use --survivors without --shop or another match type")
        args.match = "wolfire_survivors"
    if args.fault:
        if (not args.match or args.ticks < 720 or args.mod_input or args.save or args.shop
                or args.pause or args.rollback_check or args.jitter or args.hardware
                or any(args.prediction or ())):
            parser.error("Use --fault with --match, at least 720 ticks and no other test actions")
        args.prediction = [0] * len(args.seats)
    # Fail before starting a multi-process match for an invalid guest
    # verification pass. Keep this in sync with chronicle/rollback/probe.rs.
    if args.rollback_check is not None:
        fields = args.rollback_check.split(":")
        if (len(fields) not in (2, 3)
                or any(not re.fullmatch(r"[0-9]{1,20}", part) or int(part) >= 2**64 for part in fields)
                or not 1 <= int(fields[1]) <= 24
                or (len(fields) == 3 and int(fields[2]) == 0)):
            parser.error("Use --rollback-check START:DEPTH[:INTERVAL] with depth 1-24 and a positive interval")
        if int(fields[0]) + 1 >= args.ticks:
            parser.error("The rollback check needs at least one more tick after its starting frame")
    if args.level and not args.match:
        parser.error("Use --level with --match")
    if args.pause and (not args.hardware or not args.match or args.ticks<1500):
        parser.error("Use --pause with --match, --hardware and at least 1500 ticks")
    if args.mod_input and (args.hardware or not args.match or args.ticks<1200):
        parser.error("Use --mod-input with --match, at least 1200 ticks and scripted controls")
    if args.save and (not args.match or args.ticks < 1800):
        parser.error("Use --match and at least 1800 ticks for --save")
    if args.shop and (args.match != "survival" or args.seats != [1,1]):
        parser.error("Shop case needs --match survival and two machines with one local player each")
    if (len(args.seats)<2 or sum(args.seats)>32 or any(n<1 or n>16 for n in args.seats)
            or (not args.match and sum(args.seats)!=2)):
        parser.error("Provide a match for more than two seats and use 1..16 seats per machine, up to 32 total")
    if args.prediction and len(args.prediction) != len(args.seats):
        parser.error("Provide one prediction window per computer")
    if {name for _,name in socket.if_nameindex()} != {"lo"}:
        parser.error("Test requires a private network namespace")
    out = Path(tempfile.mkdtemp(dir=os.environ.get("LICH_TEST_RUN_DIR", PROJECT / "target"), prefix="link-"))
    pin_client(out)
    if args.guest_client:
        other = out / "guest-client"
        pin_executable(args.guest_client.resolve(strict=True), other)
        args.guest_client = other
    instance.RUN_DIR=str(out)
    os.environ["LICHENTHROPE_DESYNC"] = args.fault or "crash"
    if args.script_tiers:
        os.environ.update(LICH_AS_NATIVE="off", LICH_AS_TRACE="native")
    print(f"Test directory {out}",flush=True)
    link_test(out,args.ticks,args.delay,args.hardware,args.jitter,args.prediction,args.match,args.bots,args.seats,args.shop,args.save,args.guest_client,args.rollback_check,args.mod_input,args.pause,
              tuple(p.resolve(strict=True) for p in args.mod), guest_root=args.guest_root, fault=args.fault,
              watchdog=args.watchdog, level=args.level, script_tiers=args.script_tiers, survivors=args.survivors)
