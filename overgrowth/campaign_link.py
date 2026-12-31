"""Run an authored campaign transition in a private, split command party.

Load a temporary test mod that sends the ordinary levelwin message on a
fixed update. Both computers simulate the trigger. Verify both chapters in
fresh processes, with the same mod and without a live campaign or server.
--arrive first or second uses the regular Play/Join lobby with a late guest.
"""
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import argparse
import re
import shlex
import shutil
import socket
import tempfile
import time

from replay import PROJECT, FORK, instance, scenarios, pin_client
from command_menu import open_menu, state, wait, _code, log, TEST_CODE
from ogmp.newcampaign_local_suite import CAMPAIGN, FIRST, SECOND


def fixture(out, tick):
    mod = out / "session-rules"
    shutil.copytree(FORK / "test/mods/session-rules", mod)
    target = mod / "Data/Scripts/level.as"
    target.parent.mkdir(exist_ok=True)
    original = (FORK / "Data/Scripts/level.as").read_text()
    start = "void Update(int paused) {"
    assert original.count(start) == 1
    target.write_text(original.replace(start, """
int story_test_frame=0;
void Update(int paused) {
    if (paused==0 && ++story_test_frame==%d && GetCurrLevelID()=="river_village_intro") {
        Log(info,"Lichenthrope advancing to the next campaign level");
        SendGlobalMessage("levelwin");
    }
""" % tick))
    return str(mod)


def verify(out, path, mod, index):
    args = ["--verify", path, "--step-batch", "13", "--trace", out / f"chapter-{index}.trace"]
    game = instance.Instance(f"chapter-{index}", index=77, mods=[mod], keys={"jobs": "4"},
                             extra_args=shlex.join(map(str, args)))
    try:
        game.start()
        code = game.process.wait(timeout=180)
        assert not scenarios.script_errors(game)
    finally:
        game.stop()
    text = log(game)
    assert code == 0 and "with matching observations" in text, text[-1300:]
    print(path.name, re.findall(r"Replayed \d+ ticks with matching observations", text)[-1], flush=True)
    return text


def exercise(out, tick, seats, arrive):
    mod = fixture(out, tick)
    clients = [instance.Instance(name, index=75+i, mods=[mod], width=800, height=450,
                  keys={"mp_port": str(28721+i), "jobs": str(1+i), "game_difficulty": "0.4" if i else "0.7",
                        "auto_ledge_grab": "true" if i else "false"},
                  extra_args="--seed 158") for i, name in enumerate(("host","join"))]
    host, join = clients
    level = "Data/Levels/" + FIRST
    try:
        with ThreadPoolExecutor(2) as pool:
            list(pool.map(open_menu, clients))
        if arrive:
            assert state(host, f'LobbySetSelection("{CAMPAIGN}","{CAMPAIGN}","{level}",false)') == "true"
            assert state(host, "LobbyOpenToNetwork()") == "true"
            _code(host, "LobbySetAllowLatecomers(true); StartSelectedLobbyMap();")
            at = FIRST if arrive == "first" else SECOND
            def in_chapter():
                status = host.bridge.call("status", timeout=110)
                return at in status.get("level", "") and status["level_loaded"] and status["game_time"] > 1
            host.bridge.wait(in_chapter, 120, what=f"host in {at}")
            join.bridge.call("menu", script="multiplayer_connect.as")
            _code(join, 'address="127.0.0.1:28721";Connect(false);')
            host.bridge.wait(lambda: "Added 1 player" in log(host), 100, what="guest admitted")
        else:
            _code(host, "LinkHost();")
            _code(join, "LinkJoin();")
            wait(host, "LinkHosting()", "true")
            wait(join, "link_panel", "true")
            assert state(host, f'LobbySetSelection("{CAMPAIGN}","{CAMPAIGN}","{level}",false)') == "true"
            assert state(host, "LinkStart()") == "true"
            with socket.socket() as s:
                s.bind(("127.0.0.1",0))
                port = s.getsockname()[1]
            _code(host, f'link_port={port};link_key="{TEST_CODE}";link_delay=2;link_prediction=6;LinkConnect();')
            wait(host, 'LichLink("busy","")', "yes")
            _code(join, f'link_address="localhost:{port}";link_key="{TEST_CODE}";link_seats={seats};link_prediction=12;LinkConnect();')
        for chapter in ((SECOND,) if arrive == "second" else (FIRST, SECOND)):
            for player in clients:
                def running():
                    status = player.bridge.call("status", timeout=110)
                    if "Map change rejected" in log(player) or "MULTIPLAYER DESYNC" in log(player):
                        raise AssertionError("Campaign peers disagree")
                    return chapter in status.get("level","") and status["level_loaded"] and status["game_time"] > .6
                player.bridge.wait(running, 120, what=f"loading {chapter}")
                assert len(player.bridge.status()["online"]["players"]) == 1+seats
                assert not scenarios.script_errors(player)
            print("Playing", chapter, flush=True)
            if chapter == FIRST:
                join.bridge.call("key", key="W", down=True)
                time.sleep(.35)
                join.bridge.call("key", key="W", down=False)
        finish = host.bridge.status()["game_time"] + 2
        host.bridge.wait(lambda: host.bridge.status()["game_time"] > finish, 70, what="second level simulation")
        _code(host, "LobbyEndGame();", "level")
        for player in clients:
            player.bridge.wait(lambda: not player.bridge.status()["level_loaded"], 40, what="returning")
            time.sleep(.4)
            wait(player, "LobbyActive()", "true" if player is host or arrive else "false")
            text = log(player)
            if arrive:
                assert "(ledge assist mask 0x2)" in text
            if player is host or arrive != "second":
                assert "Continuing command session" in text
            assert "DESYNC" not in text and TEST_CODE not in text
            assert not scenarios.script_errors(player)
    finally:
        with ThreadPoolExecutor(2) as pool:
            list(pool.map(lambda client: client.stop(), clients))
    first, other = [Path(c.writedir)/"Replays" for c in clients]
    tapes=sorted(first.glob("*.lct"))
    assert len(tapes)==2, tapes
    for i,tape in enumerate(tapes):
        if arrive == "second" and tape.name != "Last linked game.lct":
            assert not (other/tape.name).exists()
        else:
            assert tape.read_bytes() == (other/tape.name).read_bytes()
        verified = verify(out, tape, mod, i)
        if arrive == "first" and tape.name == "Last linked game.lct":
            assert "ledge assist mask 0x2" in verified


if __name__=="__main__":
    if {name for _, name in socket.if_nameindex()}!={"lo"}:
        raise SystemExit("Start in a private network namespace with loopback up.")
    parser=argparse.ArgumentParser()
    parser.add_argument("--tick",type=int)
    parser.add_argument("--arrive", choices=("first", "second"),
                        help="start a public lobby alone, then connect during this chapter")
    parser.add_argument("--seats",type=int,choices=(1,2),default=1)
    args=parser.parse_args()
    if args.arrive and args.seats != 1:
        parser.error("--seats applies to the direct invitation test")
    out=Path(tempfile.mkdtemp(dir=PROJECT/"target",prefix="story-link-"))
    print("Testing campaign link in",out,flush=True)
    instance.RUN_DIR=str(out)
    pin_client(out)
    exercise(out, args.tick or (5400 if args.arrive == "first" else 281), args.seats, args.arrive)
