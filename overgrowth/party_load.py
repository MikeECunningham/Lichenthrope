"""Pause-menu load with unchanged seats, a fresh ready check and a changed party.
Run in a private network namespace containing only the loopback interface.
"""
import json
import os
from pathlib import Path
import socket
import tempfile

from replay import PROJECT, instance, pin_client, scenarios
from ogmp.party_suite import (
    SANDBOX_MAP, _action, _code, _deployed, _join, _machine, _main_play,
    _probe, _ready, _rows, _view, _wait,
)


def start(ctx, port, voting=None):
    host = _machine(ctx, "host", port)
    _main_play(host)
    players = [host]
    if voting is not None:
        assert _probe(host, "LobbyOpenToNetwork()") == "true"
    _code(host, f'LobbySetSelection("survival","","{SANDBOX_MAP}",false);')
    if voting is None:
        _code(host, "LobbyAddBot();")
    else:
        _action(host, "check", int(voting))
        guest = _machine(ctx, "guest", port+1)
        _join(guest, port)
        players.append(guest)
        host.bridge.wait(lambda: all(len(_rows(g)) == 2 for g in players),
                         40, what="two computers in the room")
    if voting:
        vote(players)
    else:
        _code(host, "StartSelectedLobbyMap();")
    _deployed(host)
    for g in players[1:]:
        _ready(g, SANDBOX_MAP)
    # Never mutate just the host in a networked game. Save a real command
    # prefix, advance past it and check the exact takeover tick on every peer.
    if voting is None:
        _code(host, "battery=6;due=the_time+900;Publish();", "level", "level_specific")
    else:
        host.bridge.wait(lambda: host.bridge.status()["game_time"] > 2, 20, what="initial commands")
    host.bridge.wait(lambda: _probe(host, "SessionSave(2)", "level") == "true",
                     12, what="writable session")
    card = Path(host.writedir)/"Data/SessionSaves/slot2.json"
    host.bridge.wait(card.exists, 55, what="slot written")
    if voting is None:
        _code(host, "battery=7;", "level", "level_specific")
        return players, None
    tick = json.loads(card.read_text())["timeline"]["ticks"]
    host.bridge.wait(lambda: host.bridge.status()["game_time"] > tick / 120 + 1, 20,
                     what="game advanced past the save")
    return players, tick


def vote(players):
    for game in players:
        _wait(game, lambda v: v["voting"] and not v["mine"], "fresh ready check")
        _action(game, "ready", 1)


def load(host):
    host.bridge.call("input", controller=0, hold={"quit": 1}, steps=1)
    host.bridge.wait(lambda: 0 in host.bridge.status()["open_menu_players"],
                     15, what="open pause")
    for code in ("OpenSaveCards(false);", "ChooseSaveCard(2);"):
        host.bridge.call("exec", target="player_menu", local_player=0, code=code)


def lobby(game):
    def waiting():
        status = game.bridge.status()
        return status["online"]["lobby_waiting"] and not status["level_loaded"]
    game.bridge.wait(waiting, 40, what="confirm the party")


def exercise(ctx, port, voting=None, changed=False):
    players, tick = start(ctx, port, voting)
    host = players[0]
    if changed:
        assert _probe(host, "LobbyAddLocalPlayer()", "level") == "true"
        host.bridge.wait(lambda: len(_rows(host)) == 3, 15, what="new controller")
    load(host)
    if changed:
        lobby(host)
        host.bridge.wait(lambda: "assignments" in _probe(host, "notice"),
                         15, what="explain the change of seats")
        assert _probe(host, "LobbyGetSaveSlot()") == "2"
        assert len(_rows(host)) == 3
        _code(host, "StartSelectedLobbyMap();")
    elif voting:
        for game in players:
            lobby(game)
        assert not _view(host)["ready"]
        # Lobby state can arrive before the first frame of its header.
        host.bridge.wait(lambda: "Ready up" in _probe(host, "notice"),
                         15, what="explain the new party vote")
        vote(players)
    # Wait for actual state, since a same-map load can briefly report the
    # previous session as loaded until the old scene has been torn down.
    def restored():
        status = host.bridge.status()
        if not status["level_loaded"] or status["online"]["lobby_waiting"]:
            return False
        if tick is not None:
            return all(f"Control returned at tick {tick}" in
                       (Path(g.dir) / "console.log").read_text(errors="replace") for g in players)
        return _probe(host, "battery", "level", "level_specific") == "6"
    host.bridge.wait(restored, 90, what="restored battery")
    for game in players:
        _ready(game, SANDBOX_MAP)
        assert "MULTIPLAYER DESYNC" not in (Path(game.dir) / "console.log").read_text(errors="replace")
        assert len(_rows(game)) == (3 if changed else 2)
        errors = scenarios.script_errors(game)
        assert not errors, errors


if __name__ == "__main__":
    if {name for _, name in socket.if_nameindex()} != {"lo"}:
        raise SystemExit("Run in an isolated network namespace with only loopback enabled.")
    os.environ.setdefault("LICH_TEST_HIDE_WINDOW", "1")
    root = Path(tempfile.mkdtemp(dir=PROJECT/"target", prefix="party-load-"))
    pin_client(root)
    for i, (case, args) in enumerate([
        ("local", {}), ("changed", {"changed": True}),
        ("connected", {"voting": False}), ("ready", {"voting": True}),
    ]):
        instance.RUN_DIR = str(root/case)
        ctx = scenarios.Context(instance.RUN_DIR)
        try:
            exercise(ctx, 28200 + 2*i, **args)
            print("PASS", case, flush=True)
        finally:
            ctx.close()
