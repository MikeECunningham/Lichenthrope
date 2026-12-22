"""Exercise the private command lobby using the shipped menu scripts.

Run under unshare -Urn with loopback enabled. Never open a real invitation.
The two clients are deliberately kept alive between matches.
"""
from concurrent.futures import ThreadPoolExecutor
import argparse
from pathlib import Path
import re
import shutil
import signal
import socket
import tempfile
import time

from replay import pin_client, PROJECT, drive, instance, scenarios
from ogmp.mode_settings_suite import _code, _probe

LEVEL = "Data/Levels/Project60/4_red_hills.xml"
TEST_CODE = "PrivateTestOnly82347"


def log(client):
    return (Path(client.dir) / "console.log").read_text(errors="replace")


def state(client, field):
    return _probe(client, field)


def wait(client, expression, expected):
    client.bridge.wait(lambda: state(client, expression) == expected, 12,
                       what=f"{expression} == {expected}")


def open_menu(client):
    client.start()
    time.sleep(.6)
    item = "Play" if client.name == "host" else "Join"
    _code(client, f'imGUI.receiveMessage(IMMessage("{item}"));')
    time.sleep(.8)
    wait(client, "link_panel", "false")


def personal_menu(bridge, role):
    # With no "down" field the bridge submits key down and key up together.
    # Even on a slow renderer a short press must open exactly one menu.
    bridge.call("key", key="Escape")
    bridge.wait(lambda: bridge.status()["open_menu_players"] == [0],
                15, what=f"{role} personal menu")


def stalled_menu(host, join):
    # Suspend only the guest launched in this isolated test. Wait until
    # playout and prediction have drained. The host must be able to open
    # and close Escape without a new simulation row or a remote packet.
    peer = join.process
    assert peer is not None and peer.poll() is None
    bridge = host.bridge
    peer.send_signal(signal.SIGSTOP)
    try:
        def stalled():
            now = bridge.status()["game_time"]
            time.sleep(.35)
            return now == bridge.status()["game_time"]
        bridge.wait(stalled, 10, what="host prediction limit")
        frozen = bridge.status()["game_time"]
        personal_menu(bridge, "stalled host")
        bridge.call("input", hold={"stalled_menu_probe": 1.0}, steps=1)
        time.sleep(.25)
        bridge.call("key", key="Escape", down=True)
        bridge.wait(lambda: not bridge.status()["open_menu_players"], 6, what="close during stall")
        time.sleep(.25)
        assert not bridge.status()["open_menu_players"]
        # A single hardware poll, released well before the next network
        # tick. The guest's film must contain this tap and relative motion.
        bridge.call("input", hold={"jump": 1.0, "stalled_play_probe": 1.0},
                    steps=1, look=[3.25, -2.5])
        bridge.wait(lambda: bridge.call("input")["held"] == 0, 4, what="sample short tap")
        time.sleep(.25)
        assert bridge.status()["game_time"] == frozen
    finally:
        peer.send_signal(signal.SIGCONT)
    bridge.wait(lambda: bridge.status()["game_time"] > frozen + .5, 15, what="play after stall")
    assert not bridge.status()["open_menu_players"]
    bridge.call("key", key="Escape", down=False)
    print("Stalled host menu closed once across resume", flush=True)


def host_action(host, join, action):
    b = host.bridge
    personal_menu(b, "host")
    chapters = {client: log(client).count("Archived ") for client in (host, join)}
    b.call("exec", target="player_menu", local_player=0,
           code=f'imGUI.receiveMessage(IMMessage("{action}"));')
    b.wait(lambda:not b.status()["open_menu_players"],10,what="host menu closed")
    for client in (host, join):
        bridge = client.bridge
        # Retry resets the clock. Anchor the test at the chapter boundary,
        # not the last tick of the previous attempt.
        if action == "Retry":
            bridge.wait(lambda: log(client).count("Archived ") > chapters[client] or
                        "Map change rejected:" in log(client), 90, what="archive on retry")
        # The archive is published before the new world starts. Wait
        # for actual simulation advances, even if the old clock is visible
        # for a frame while loading.
        when = bridge.status()["game_time"]

        def advanced():
            nonlocal when
            if "Map change rejected:" in log(client):
                return True
            status = bridge.status()
            when = min(when, status["game_time"])
            return status["level_loaded"] and status["game_time"] > when + 1

        bridge.wait(advanced, 60, what=action)
        assert "Map change rejected:" not in log(client)
        assert "DESYNC" not in log(client) and not scenarios.script_errors(client)
    print("Host",action,"completed",flush=True)


def play(out, host, join, mode, index, drop, controls, reroll, level):
    _code(join, 'LinkOpen(false,"");')
    wait(join, "link_panel", "true")
    assert state(host, f'LobbySetSelection("{mode}","","{level}",false)') == "true"
    assert state(host, "LobbyPlayers().length()") == "3"
    _code(host, "LobbySetAllowAllPause(true);")
    wait(host, "LobbyGetAllowAllPause()", "true")
    if controls and mode == "survival":
        key = "og-online-survival.randomize_retries"
        _code(host, f'LobbySetModeSetting("{key}", {int(reroll)});')
        wait(host, f'LobbyGetModeSetting("{key}")', str(int(reroll)))
    assert state(host, "LinkStart()") == "true"
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        port = s.getsockname()[1]
    _code(host, f'link_port={port};link_key="{TEST_CODE}";LinkConnect();')
    wait(host, 'LichLink("busy","")', "yes")
    if index == 0:
        _code(host, "LinkBack();")
        wait(host, 'LichLink("busy","")', "")
        time.sleep(.25)
        _code(host, "LinkConnect();")
        wait(host, 'LichLink("busy","")', "yes")
        _code(join, f'link_address="localhost:{port}";link_key="WrongTestCode28763";LinkConnect();')
        wait(join, 'LichLink("busy","")', "")
        assert "keys do not match" in state(join, 'LichLink("notice","")')
        assert "0 / 1" in state(host, 'LichLink("notice","")')
    seats = 2 if index == 0 else 1
    _code(join, f'link_address="localhost:{port}";link_key="{TEST_CODE}";link_seats={seats};LinkConnect();')
    resolved = None
    for client in (join, host):
        b = client.bridge
        # A cold level load can outlast the bridge's 30-second default.
        # Poll a single snapshot within the existing level startup budget.
        budget = 300 if level.startswith("@generate:") else 110
        deadline = time.monotonic() + budget

        def started():
            row = b.call("status", timeout=max(.1, deadline - time.monotonic()))
            return row if row["level_loaded"] and row["game_time"] > .7 else None

        status = b.wait(started, budget, what="starting the invited game")
        if level.startswith("@generate:"):
            path = status["level"]
            assert path.startswith("Data/Levels/_gen/v1_"), path
            assert resolved is None or path == resolved, (path, resolved)
            assert (Path(client.writedir) / path).is_file(), path
            resolved = path
        assert status["render_views"] == (seats if client is join else 1)
        assert len(status["online"]["players"]) == 3 + seats
        assert not scenarios.script_errors(client)
    host.bridge.call("key", key="Tab", down=True)
    join.bridge.call("key", key="W", down=True)
    time.sleep(.9)
    host.bridge.call("key", key="Tab", down=False)
    join.bridge.call("key", key="W", down=False)
    host.bridge.call("key", key="A", down=True)
    time.sleep(.6)
    host.bridge.call("key", key="A", down=False)
    # The host also waits for the split-screen guest rendering two views.
    # Let software rendering use the same budget as the cold level load.
    host.bridge.wait(lambda: host.bridge.status()["game_time"] > 4, budget, what="running a linked game")
    if not index:
        # Exercise the actual lobby rule, guest key capture, pause and
        # resumption without returning to the lobby between commands.
        if controls:
            stalled_menu(host, join)
        g=join.bridge
        personal_menu(g, "guest")
        assert not host.bridge.status()["open_menu_players"]
        def action(name):
            g.call("exec",target="player_menu",local_player=0,
                   code=f'imGUI.receiveMessage(IMMessage("{name}"));')
        action("toggle_world_pause")
        for b in (g,host.bridge):
            b.wait(lambda:b.status()["paused"],10,what="guest paused room")
        frozen=g.status()["game_time"]
        time.sleep(.4)
        assert frozen==g.status()["game_time"]==host.bridge.status()["game_time"]
        if mode == "deathmatch":
            def probe(expression):
                g.call("exec",target="player_menu",local_player=0,
                       code='SetConfigValueString("test_teams_probe", "" + (' + expression + '));')
                return _probe(join,'GetConfigValueString("test_teams_probe")',"level")
            action("Players")
            g.wait(lambda:probe("personal_teams")=="true",5,what="linked player list")
            members = g.status()["online"]["players"]
            for p in members:
                owned = not p["bot"] and p["local_index"] in (1, 2)
                assert probe(f'LobbyCanSetPlayerTeam({p["id"]})') == str(owned).lower()
            original=next(p for p in members if p["host"])
            me=next(p for p in members if not p["bot"] and p["local_index"]==1)
            target=me["id"]
            switch=2 if me["team"]==1 else 1
            assert probe(f'LobbySetRespawnTeam({original["id"]},2)')=="false"
            assert probe(f'LobbySetRespawnTeam({target},{switch})')=="true"
            assert g.status()["game_time"] == frozen
            action("Back")
            g.wait(lambda:probe("personal_teams")=="false",5,what="back to pause")
        action("toggle_world_pause")
        for b in (g,host.bridge):
            b.wait(lambda:not b.status()["paused"],10,what="guest resumed room")
        if mode == "deathmatch":
            # Deathmatch has a three-second *simulation* respawn. With two
            # software renderers a 15 s wall timeout can represent fewer
            # than 360 ticks. Keep a separate watchdog for a stalled peer.
            def switched(b):
                status = b.status()
                players = status["online"]["players"]
                if any(p["id"] == target and p["team"] == switch for p in players):
                    return True
                assert status["game_time"] - frozen < 8, (target, switch, players)
                return False
            for b in (g, host.bridge):
                b.wait(lambda: switched(b), 90, what="both peers committed respawn team")
            print("Team switch committed after pause", flush=True)
        action("Continue")
        g.wait(lambda:not g.status()["open_menu_players"],8,what="guest menu closed")
        print("Guest-controlled pause",frozen,flush=True)
    replays = Path(join.writedir) / "Replays"
    before = set(replays.glob("*.lct"))
    if controls:
        def seeds():
            values = [_probe(client, '"" + LobbyGetModeSetting("survival_seed")', "level")
                      for client in (host, join)]
            assert values[0] == values[1]
            return int(values[0])
        first = seeds() if mode == "survival" else None
        if first is not None:
            # The guest may have viewed a different number of prospective
            # seeds. Neither the current seed nor the next linked retry
            # should depend on its private menu generator.
            _code(join, "for (int i=0; i<7; ++i) { LobbyNewSeed(-1); }", "level")
            assert seeds() == first
        host_action(host, join, "Retry")
        if first is not None:
            after = seeds()
            assert (first != after) == reroll, (first, after, reroll)
            print("Survival seeds", first, after, flush=True)
        host_action(host, join, "debug_kill_bots")
    if drop:
        host.stop()
        clients = [join]
    else:
        _code(host, "LobbyEndGame();", "level")
        clients = [join, host]
    for client in clients:
        b = client.bridge
        b.wait(lambda: not b.status()["level_loaded"], 20, what="leaving the match")
        time.sleep(.6)
        wait(client, "LobbyActive()", "true" if client is host else "false")
        text = log(client)
        assert "DESYNC" not in text and TEST_CODE not in text and not scenarios.script_errors(client)
    film = replays / "Last linked game.lct"
    if drop:
        assert "confirmed ticks after disconnect" in text
    else:
        wait(host, "LinkHosting()", "true")
        wait(host, "LobbyPlayers().length()", "3")
        assert film.read_bytes() == (Path(host.writedir) / "Replays/Last linked game.lct").read_bytes()
    tape = out / f"{index}-{mode}.lct"
    shutil.copyfile(film, tape)
    films = [tape]
    if controls:
        # Retrying a lobby match loads the map again. That deliberately
        # closes the previous chapter and gives the new one its own seed.
        chapters = set(replays.glob("*.lct")) - before - {film}
        assert len(chapters) == 1, chapters
        old = chapters.pop()
        assert old.read_bytes() == (Path(host.writedir) / "Replays" / old.name).read_bytes()
        if not index:
            saved = old.read_bytes()
            assert b"stalled_menu_probe" not in saved
            assert b"stalled_play_probe" in saved and b"jump" in saved
            assert b"look_right" in saved and b"look_down" in saved
        assert b"\x00I\x01\x00\x01" in old.read_bytes()
        assert b"\x00I\x01\x00\x02" in tape.read_bytes()
        previous = out / f"{index}-{mode}-before-retry.lct"
        shutil.copyfile(old, previous)
        films.insert(0, previous)
    checks = re.findall(r"(\d+) matching heartbeats", log(join))
    if not drop:
        assert checks and int(checks[-1]) >= 3
    print("Finished", mode, "with", seats, "guest screens", tape, flush=True)
    return films


def exercise(out, modes, disconnect, controls, reroll, level=LEVEL):
    clients = [
        instance.Instance(role, index=75+i, width=1104, height=660,
                          keys={"jobs": str(1+2*i), "game_difficulty": "0.4" if i else "0.7",
                                "auto_ledge_grab": "true" if i else "false"},
                          extra_args="--seed 158")
        for i, role in enumerate(("host", "join"))
    ]
    host, join = clients
    tapes = []
    try:
        with ThreadPoolExecutor(2) as pool:
            list(pool.map(open_menu, clients))
        _code(host, 'LichLink("role","host");')
        time.sleep(.8)
        wait(host, "LinkHosting()", "true")
        _code(host, "LobbyAddBot(); LobbyAddBot();")
        for i, mode in enumerate(modes):
            tapes.extend(play(out, host, join, mode, i, disconnect and i == len(modes)-1, controls, reroll, level))
    finally:
        with ThreadPoolExecutor(2) as pool:
            list(pool.map(lambda client: client.stop(), clients))
    for i, tape in enumerate(tapes):
        message = drive(f"playback-{i}", ["--verify", tape, "--step-batch", 17], 4)
        assert "with matching observations" in message
        print(re.findall(r"Replayed \d+ ticks with matching observations", message)[-1], flush=True)


if __name__ == "__main__":
    if {name for _, name in socket.if_nameindex()} != {"lo"}:
        raise SystemExit("This test requires a private network namespace with only loopback.")
    parser = argparse.ArgumentParser()
    parser.add_argument("--modes", nargs="+", default=["deathmatch", "survival"])
    parser.add_argument("--disconnect", action="store_true", help="Drop the last game's host")
    parser.add_argument("--controls", action="store_true", help="Retry and clear bots in both games")
    parser.add_argument("--reroll", action="store_true", help="Randomize the wave seed on Survival retry")
    parser.add_argument("--generated", choices=("field", "land"), help="Rebuild the host's map on the guest and in a cold replay")
    args = parser.parse_args()
    if args.reroll:
        args.controls = True
    output = Path(tempfile.mkdtemp(dir=PROJECT / "target", prefix="link-"))
    print("Testing Command Link menus in", output, flush=True)
    pin_client(output)
    instance.RUN_DIR = str(output)
    level = "@generate:" + args.generated if args.generated else LEVEL
    exercise(output, args.modes, args.disconnect, args.controls, args.reroll, level)
