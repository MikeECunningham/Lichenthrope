"""Run Play, a late Join, a save, shared playback across the join, and a rematch.

Run in an isolated network namespace with loopback only. --diverge exercises
the warning path instead. The three installations get separate write folders.
"""

import argparse
import json
import os
from pathlib import Path
import re
import shutil
import socket
import tempfile
import time

from replay import PROJECT, instance, pin_client, scenarios
from replay_lobby import clock, console, control, game, key, leave, play, roster, start, waiting
from ogmp.mode_settings_suite import SANDBOX_MAP, _code, _probe


def connect(client, reuse=False, seats=1):
    if reuse:
        client.start(reuse_profile=True)
    else:
        start(client, ())
    client.bridge.call("menu", script="multiplayer_connect.as")
    _code(client, f'address="127.0.0.1:28721";join_players={seats};Connect(false);')


def prepare_prefix(host, late):
    """Observe an older save locally without sharing a cache or write directory."""
    host.bridge.wait(lambda: clock(host) > 13, 70, what="first checkpoint")
    assert _probe(host, "SessionSave(3)", "level") == "true"
    card = Path(host.writedir) / "Data/SessionSaves/slot3.json"
    host.bridge.wait(card.exists, 30, what="early save")
    snapshot = json.loads(card.read_text())
    ticks = snapshot["timeline"]["ticks"]
    play(late, ())
    replays = Path(late.writedir) / "Replays"
    replays.mkdir(exist_ok=True)
    shutil.copyfile(card.with_name(f'slot3-{snapshot["image_id"]}.lct'), replays / "Earlier.lct")
    _code(late, "FilmOpen();")
    control(late, "select", 0)
    late.bridge.wait(lambda: control(late, "ready") == "1", 15, what="open early save")
    control(late, "start")
    late.bridge.wait(lambda: late.bridge.status()["level_loaded"] and clock(late) > 1,
                     70, what="play saved timeline")
    key(late, "p")
    time.sleep(.4)
    key(late, "end")
    late.bridge.wait(lambda: clock(late) > ticks / 120 - .1, 60, what="end of prefix")
    leave(late)
    waiting(late, 1)
    late.stop()
    return ticks


def check_warning(g, path):
    from PIL import Image
    before = clock(g)
    g.bridge.wait(lambda: clock(g) > before, 10, what="frame after divergence")
    assert g.capture(str(path))
    with Image.open(path) as image:
        pixels = image.convert("RGB")
        y = round(image.height * .12) + 4
        stripe = max(sum(max(abs(a - b) for a, b in zip(pixels.getpixel((x, row)),
                                                       (255, 105, 83))) < 4
                         for row in range(y, y + 38))
                     for x in range(image.width // 4, image.width // 2))
        assert stripe >= 36, (path, stripe)


def play_together(root, mode, diverge, cached, together, open_during, split, spectate):
    together = together or open_during
    seats = 2 if split else 1
    final_count = 3 + seats
    host, first, late = clients = (game("host", 72), game("first", 73), game("late", 74))

    # Do not let the initial party stamp its ledge preference on a new
    # connection. Try clearing a solo all-ones mask as well as setting new bits.
    host.keys["auto_ledge_grab"] = "true" if open_during else "false"
    first.keys["auto_ledge_grab"] = "false"
    late.keys["auto_ledge_grab"] = "false" if open_during else "true"

    def check_all(test, what, timeout=100):
        host.bridge.wait(lambda: all(test(g) for g in clients), timeout, what=what)

    def playing(g):
        return g.bridge.status()["level_loaded"] and len(roster(g)) == final_count

    def names():
        players = [{p["id"]: p["name"] for p in roster(g)} for g in clients]
        assert all(p == players[0] for p in players), players
        return players[0]

    try:
        play(host, ())
        if open_during:
            # The guest's empty profile must use the original party's rules,
            # even for the commands played before opening the game online.
            for action in ('ProfileEdit("create","Test Player","","")',
                           'ProfileEdit("set","Test Player","outfit.rabbit","guard")',
                           'LobbyProfileEdit(255,"select","","Test Player")',
                           'ProfileSetModSetting("og-online-progression","upgrade_progression",1)'):
                assert _probe(host, action) == "true", action
        else:
            assert _probe(host, "LobbyOpenToNetwork()") == "true"
        if together:
            # Start both guests before either connects. The second party
            # changes the waiting roster during the first party's download.
            start(first, ())
            start(late, ())
            _code(host, "LobbySetAllowLatecomers(true);")
        else:
            connect(first)
            waiting(first, 2)
        _code(host, f'LobbyAddBot();LobbySetSelection("{mode}","","{SANDBOX_MAP}",false);')
        initial = 2 if together else 3
        waiting(host, initial)
        if spectate:
            _code(host, 'LobbyPartyAction("arrivals",0,2);')
        _code(host, "StartSelectedLobbyMap();")
        for g in ((host,) if together else (host, first)):
            scenarios.wait_loaded(g)
        host.bridge.wait(lambda: clock(host) > 2, 20, what="initial commands")
        if open_during:
            assert _probe(host, 'LichLink("session","")', "level") == ""
            # Failed promotion must leave the map running and allow retry.
            with socket.socket(socket.AF_INET6, socket.SOCK_DGRAM) as busy:
                busy.bind(("::", 28721))
                before = clock(host)
                assert _probe(host, "LobbyOpenToNetwork()", "level") == "true"
                host.bridge.wait(lambda: "Could not reserve lobby port" in console(host), 10,
                                 what="occupied port reported")
                assert "game port" in _probe(host, 'LichLink("party_status","")', "level")
                host.bridge.wait(lambda: clock(host) > before, 10, what="still playing locally")
                assert not host.bridge.status()["online"]["network_worker"]
                assert _probe(host, "LobbyIsLocalOnly()", "level") == "true"
            assert _probe(host, "LobbyOpenToNetwork()", "level") == "true"
            host.bridge.wait(lambda: "Control returned at tick " in console(host)
                             and host.bridge.status()["level_loaded"] and clock(host) > 3,
                             60, what="local game resumed online")
            start_tick = re.search(r"Opening local game online at tick (\d+)", console(host))
            assert start_tick and f"Control returned at tick {start_tick[1]}" in console(host)
            assert _probe(host, 'LichLink("session","")', "level") == "host"
            print("Opened a local match online at tick", start_tick[1], flush=True)
        assert _probe(host, 'LichLink("late_join","close")', "level") == "0"
        if not together:
            assert _probe(first, 'LichLink("late_join","open")', "level") == ""
        assert _probe(host, 'LichLink("late_join","")', "level") == "0"
        assert _probe(host, 'LichLink("late_join","open")', "level") == "1"
        earlier = prepare_prefix(host, late) if cached else 0
        # A held button crossing the history/live boundary must not become
        # the new player's input.
        host.bridge.call("key", key="W", down=True)
        if together:
            for g in (first, late):
                g.bridge.call("menu", script="multiplayer_connect.as")
                _code(g, 'address="127.0.0.1:28721";Connect(false);')
                if g is first:
                    host.bridge.wait(lambda: "New party joining from confirmed tick" in console(host),
                                     15, what="first party downloading")
        else:
            connect(late, reuse=cached, seats=seats)
        if spectate:
            check_all(lambda g: "Added 1 player(s) at timeline tick" in console(g),
                      "spectator joined the timeline")

            def watching(g):
                return json.loads(_probe(g, "LobbyPartyView()", "level"))["watching"]

            spectator, = watching(host)
            assign = f'LobbyPartyAction("admit",{spectator},0)'
            assert _probe(late, assign, "level") == "false"
            assert watching(host) == [spectator] and len(roster(host)) == initial
            assert _probe(host, assign, "level") == "true"
        check_all(playing, "late player admitted")
        if spectate:
            assert all(not watching(g) for g in clients)
            print("Only the host could admit the spectator", flush=True)
        host.bridge.call("key", key="W", down=False)
        joins = [re.findall(rf"Added {seats} player\(s\) at timeline tick (\d+)", console(g)) for g in clients]
        assert len(joins[0]) == 4 - initial, joins
        # The last guest replays earlier arrivals as part of the prefix.
        assert all(j and j[-1] == joins[0][-1] for j in joins), joins
        joined = int(joins[0][-1])
        expected_mask = 1 if open_during else ((1 << seats) - 1) << 2
        for g in clients:
            masks = re.findall(r"Added .*?\(ledge assist mask (0x[0-9a-f]+)\)", console(g))
            assert masks and (int(masks[-1], 16) & ((1 << (seats + 2)) - 1)) == expected_mask, masks
        if cached:
            assert f"({earlier} local," in console(late)
            assert "Restored tick 1200." in console(late)
            print("Reused the first", earlier, "ticks and the guest's local checkpoint", flush=True)
        check_all(lambda g: clock(g) > joined / 120 + 1, "inputs after arrival")
        joined_names = names()
        for g in clients:
            assert _probe(g, 'LichLink("session","")', "level") == ("host" if g is host else "guest")

        if diverge:
            # Only this negative test changes an actor outside the input stream.
            _code(late, "this_mo.position+=vec3(2,1,0);", roster(late)[0]["avatar_id"])
            def mismatch(g):
                log = (Path(g.writedir) / "logfile.txt").read_text(errors="replace")
                return re.findall(r"MULTIPLAYER DESYNC at simulation tick (\d+)", log)
            check_all(mismatch, "divergence logged for every seat", 20)
            assert all(mismatch(g) == mismatch(host) for g in clients)
            for g in clients:
                check_warning(g, root / f"{g.name}-warning.png")
            print("All players reported the mismatch at tick", mismatch(host)[0])
            return

        assert _probe(late, "SessionSave(2)", "level") == "false"
        assert _probe(host, "SessionSave(2)", "level") == "true"
        card = Path(host.writedir) / "Data/SessionSaves/slot2.json"
        host.bridge.wait(card.exists, 30, what="manual save published")
        save = json.loads(card.read_text())
        tick = save["timeline"]["ticks"]
        assert tick > joined and not save["local_only"]
        check_all(lambda g: clock(g) > tick / 120 + 1, "progress beyond the save")
        _code(host, "LobbyEndGame();", "level")
        for g in clients:
            waiting(g, final_count)
            assert "DESYNC" not in console(g)
        histories = [(Path(g.writedir) / "Replays/Last linked game.lct").read_bytes() for g in clients]
        assert all(data == histories[0] for data in histories)
        print("Identical histories including the late join at tick", joined, flush=True)
        assert _probe(host, 'LichLink("autosaves","")') == "ok"
        autosaves = [_probe(host, f"LichFilmLabel({i},0)") for i in range(int(_probe(host,"LichFilmCount(false)")))]
        assert "Last multiplayer game" in autosaves, autosaves

        _code(host, "FilmOpen();")
        count = int(_probe(host, "LichFilmCount(true)"))
        titles = [_probe(host, f"LichFilmLabel({i},0)") for i in range(count)]
        assert "Last multiplayer game" in titles and titles.count("Slot 2") == 1, titles
        if split:
            # The complete match has to play on its own, past the last card.
            control(host, "select", titles.index("Last multiplayer game"))
            host.bridge.wait(lambda: control(host, "ready") == "1", 40, what="complete match ready")
            control(host, "start")
            check_all(lambda g: g.bridge.status()["level_loaded"] and clock(g) > .5,
                      "watching complete match")
            key(host, "p")
            time.sleep(.4)
            key(host, "end")
            check_all(lambda g: playing(g) and clock(g) * 120 > tick, "watch past last save")
            leave(host)
            for g in clients:
                waiting(g, final_count)
                assert "Desync at tick" not in console(g)
            print("Watched the complete match beyond the save", flush=True)
        control(host, "select", titles.index("Slot 2"))
        host.bridge.wait(lambda: control(host, "ready") == "1", 40, what="shared save")
        control(host, "start")
        check_all(lambda g: g.bridge.status()["level_loaded"] and clock(g) > .5, "watching save")
        key(host, "p")
        time.sleep(.4)
        key(host, "end")
        check_all(playing, "join recorded")
        key(host, "home")
        check_all(lambda g: clock(g) < .1 and len(roster(g)) == initial, "rewind before the join")
        key(host, "end")
        check_all(playing, "seek back through the same join")
        assert names() == joined_names
        leave(host)
        for g in clients:
            waiting(g, final_count)
            assert "Desync at tick" not in console(g) and not scenarios.script_errors(g)
        _code(host, "FilmClose();")
        if split:
            # Simulate bringing the two controllers back on a clean machine.
            # Neither a command log nor this device's index should be required.
            folder = Path(late.writedir)
            assert folder.resolve().is_relative_to(root.resolve())
            for subdir in ("Replays", "Cache/Chronicle"):
                for path in (folder / subdir).glob("*.lc[tx]"):
                    path.rename(path.with_suffix(".held"))
            started = len(console(late))
        if cached:
            # Both guests have the exact save now. Simulate a fresh download
            # with no index for it. Leave only the original partial game on
            # late and the completed match on first as usable cache sources.
            for g in (first, late):
                store = Path(g.writedir) / "Cache/Chronicle"
                assert store.resolve().is_relative_to(root.resolve())
                keep = "Earlier.lct" if g is late else "Last linked game.lct"
                digest = (Path(g.writedir) / "Replays" / keep).read_bytes()[-32:].hex()
                assert (store / (digest + ".lcx")).exists()
                for index in store.glob("*.lcx"):
                    if index.stem != digest:
                        index.rename(index.with_suffix(".held"))
            prior = {g: len(console(g)) for g in (first, late)}
        assert _probe(host, "SessionLoad(2)") == "true", _probe(host, "SessionSaveStatus()")
        host.bridge.wait(lambda: _probe(host, "LobbyGetSaveSlot()") == "2", 30, what="save in lobby")
        _code(host, "StartSelectedLobbyMap();")
        check_all(lambda g: playing(g) and f"Control returned at tick {tick}" in console(g),
                  "same party resumes at the saved tick")
        check_all(lambda g: clock(g) > tick / 120 + 1, "resumed party in control")
        if split:
            assert f"(0 local, {tick} received)" in console(late)[started:]
        if cached:
            for g, pos in prior.items():
                restored = re.search(r"Restored tick (\d+)\.", console(g)[pos:])
                assert restored and int(restored[1]) >= 1200, g.name
                print(g.name, "resumed from matching checkpoint", restored[1], flush=True)
        assert names() == joined_names
        _code(host, "LobbyEndGame();", "level")
        for g in clients:
            waiting(g, final_count)
            assert "DESYNC" not in console(g)
        print("Played, rewound and resumed the same save at tick", tick)
    finally:
        for g in reversed(clients):
            g.stop()


if __name__ == "__main__":
    if {name for _, name in socket.if_nameindex()} != {"lo"}:
        raise SystemExit("Use an isolated network namespace with loopback only.")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--mode", choices=("survival", "wolfire_survivors", "deathmatch"), default="survival")
    parser.add_argument("--diverge", action="store_true")
    kind = parser.add_mutually_exclusive_group()
    kind.add_argument("--cached", action="store_true", help="start with a verified shorter game")
    kind.add_argument("--together", action="store_true", help="connect two late parties together")
    kind.add_argument("--open-during", action="store_true", help="open local play to two guests")
    kind.add_argument("--split", action="store_true", help="add two seats from one late connection")
    kind.add_argument("--spectate", action="store_true", help="admit a spectator during the match")
    args = parser.parse_args()
    os.environ.setdefault("LICH_TEST_HIDE_WINDOW", "1")
    output = Path(tempfile.mkdtemp(dir=PROJECT / "target", prefix="lobby-timeline-"))
    print("Test output", output, flush=True)
    pin_client(output)
    instance.RUN_DIR = str(output)
    play_together(output, args.mode, args.diverge, args.cached, args.together,
                  args.open_during, args.split, args.spectate)
