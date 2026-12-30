"""Resume a host save from an earlier tick of a guest's completed recording.

Pass the output of command_link.py --save. Each client gets a fresh profile.
The host has the save and no full recording. The guest has a longer tape unless --fresh is set.
"""
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import argparse
import json
import os
import re
import shutil
import socket
import tempfile
import time

from replay import PROJECT, instance, scenarios, pin_client, drive
from command_menu import state, wait, _code, log, TEST_CODE
from ogmp.bridge import BridgeError
from ogmp.mode_settings_suite import _probe


def exercise(out, source, index=2, guest_seats=1, fresh=False, jitter=False, mod_input=False):
    mods = []
    if mod_input:
        from input_mod import install
        mods = install(out)
    original = source / "host/writedir/Data/SessionSaves"
    name = f"slot{index}"
    data = json.loads((original / f"{name}.json").read_text())
    tick = data["timeline"]["ticks"]
    start = original / f"{name}-{data['image_id']}.lct"
    whole = source / "join.lct"
    assert whole.is_file() and start.stat().st_size < whole.stat().st_size
    clients = [instance.Instance(role, index=71+i, mods=mods, keys={"jobs": str(1+i*3)},
                                 width=1024 if i == 0 else 800, height=576 if i == 0 else 450)
               for i, role in enumerate(("host", "join"))]
    host, guest = clients
    for client in clients:
        client.prepare()
    folder = Path(host.writedir) / "Data/SessionSaves"
    folder.mkdir(exist_ok=True)
    for item in (original / f"{name}.json", start):
        shutil.copyfile(item, folder / item.name)
    other = Path(guest.writedir) / "Replays"
    other.mkdir(exist_ok=True)
    if not fresh:
        shutil.copyfile(whole, other / "Last linked game.lct")
    relay = None
    try:
        with ThreadPoolExecutor(2) as pool:
            list(pool.map(lambda c:c.start(reuse_profile=True),clients))
        time.sleep(.75)
        _code(host,'imGUI.receiveMessage(IMMessage("Replays"));')
        _code(guest,'this_ui.SendCallback("multiplayer_menu.as");')
        time.sleep(.9)
        assert not scenarios.script_errors(host)
        wait(host,"films_open","true")
        assert state(host,"LichFilmCount(false)") == "1"
        wait(host,"LichFilmLabel(0,4)",str(guest_seats+1))
        assert host.capture(str(out / "library.png"))
        _code(host,'imGUI.receiveMessage(IMMessage("host_film",0));')
        _code(guest,'LinkJoin();')
        for c in clients:
            wait(c,"link_panel","true")
        assert state(host,"link_resume") == "0"
        with socket.socket() as s:
            s.bind(("127.0.0.1",0))
            port=s.getsockname()[1]
        _code(host,f'link_port={port};link_key="{TEST_CODE}";link_delay=2;link_prediction=6;LinkConnect();')
        wait(host,'LichLink("busy","")',"yes")
        address = f"localhost:{port}"
        if jitter:
            from command_link import delayed_link
            address, relay = delayed_link(address)
        _code(guest,f'link_address="{address}";link_key="{TEST_CODE}";link_seats={guest_seats};link_prediction=9;LinkConnect();')
        for client in clients:
            def control():
                msg = log(client)
                if "Desync at" in msg or "MULTIPLAYER DESYNC" in msg:
                    raise AssertionError("Stored game diverged")
                result = client.bridge.call("status", timeout=90)
                if not result["level_loaded"] and not result.get("level") and "Command link ready" not in msg:
                    try:
                        if state(client, 'LichLink("busy","")') == "":
                            raise AssertionError(state(client, 'LichLink("notice","")'))
                    except BridgeError as error:
                        # The old menu can disappear between the two bridge
                        # calls. Keep probing the new level in that case.
                        if str(error) != "exec: no scriptable menu":
                            raise
                        return False
                return result["level_loaded"] and f"Control returned at tick {tick}" in msg
            client.bridge.wait(control, 120, what="resuming linked game")
            assert not scenarios.script_errors(client)
            assert client.bridge.status()["render_views"] == (guest_seats if client is guest else 1)
        print("Party restored at tick",tick,flush=True)
        if mod_input:
            # A save can predate some commands in the guest's longer tape.
            # Recover the actual prefix, then verify both copies of the script
            # graph accept exactly one new event from the resumed guest.
            count = 'lich_sync_handled_inputs'
            seen = int(_probe(host, count, "level"))
            assert seen > 0 and int(_probe(guest, count, "level")) == seen
            request = 'SessionSubmitInput("session-rules.test",0,301,31,41)'
            assert _probe(guest, request, "level") == "true"
            for c in clients:
                c.bridge.wait(lambda: int(_probe(c, count, "level")) == seen + 1,
                              25, what="resumed mod input")
                assert int(_probe(c, "lich_sync_history.length()", "level")) == seen + 1
            print("Recovered", seen, "mod commands and accepted a new one", flush=True)
        guest.bridge.call("key",key="W",down=True)
        if jitter:
            # Change the remote command near two heartbeat boundaries. They
            # are relative to takeover, even for a non-aligned saved tick.
            for i in range(13):
                time.sleep(.151)
                guest.bridge.call("key",key="W",down=bool(i % 2))
        else:
            time.sleep(1)
        guest.bridge.call("key",key="W",down=False)
        host.bridge.wait(lambda:host.bridge.status()["game_time"]>tick/120+2.9,70,what="new inputs")
        _code(host,"LobbyEndGame();","level")
        for client in clients:
            client.bridge.wait(lambda:not client.bridge.status()["level_loaded"],40,what="leave")
            assert not scenarios.script_errors(client)
            text = log(client)
            assert TEST_CODE not in text and "DESYNC" not in text
            assert int(re.findall(r"(\d+) matching heartbeats",text)[-1]) >= 2
    finally:
        with ThreadPoolExecutor(2) as pool:
            list(pool.map(lambda c:c.stop(),clients))
    if relay:
        relay.join(timeout=4)
        assert not relay.is_alive(), "relay has not drained"
        corrections = sum(int(n) for c in clients for n in re.findall(
            r"Prediction:[^\n]*?(\d+) corrections", log(c)))
        print("Corrections after takeover", corrections, flush=True)
        assert corrections > 0, "did not exercise a rollback"
    old_tape=start.read_bytes()
    assert (folder/start.name).read_bytes()==old_tape
    if fresh:
        assert "Command party received and verified" in log(guest)
        assert not list((Path(guest.writedir)/"Cache/Chronicle").glob("incoming-*"))
    else:
        assert "Command party received" not in log(guest)
        assert any(p.read_bytes()==whole.read_bytes() for p in other.glob("Linked - *.lct"))
    recorded = Path(host.writedir) / "Replays/Last linked game.lct"
    content = recorded.read_bytes()
    assert content == (other/recorded.name).read_bytes()
    assert content.startswith(old_tape[:-40])
    replayed = drive("resumed",["--verify",recorded,"--step-batch",13],3, mods=mods)
    if mod_input:
        assert f"Read session input 1 301 31 41 total {seen + 1}" in replayed
    assert "matching observations" in replayed
    print("Verified:", re.findall(r"Replayed .*matching observations", replayed)[-1])


if __name__ == "__main__":
    if {name for _,name in socket.if_nameindex()} != {"lo"}:
        raise SystemExit("Start in a private network namespace with only loopback.")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source",type=Path)
    parser.add_argument("--slot",type=int,default=2)
    parser.add_argument("--fresh",action="store_true")
    parser.add_argument("--jitter",action="store_true",
                        help="fragment and delay both directions, require a correction")
    parser.add_argument("--guest-seats",type=int,default=1)
    parser.add_argument("--mod-input", action="store_true",
                        help="restore a --mod-input party and submit a new mod command")
    args=parser.parse_args()
    out=Path(tempfile.mkdtemp(dir=os.environ.get("LICH_TEST_RUN_DIR", PROJECT / "target"), prefix="link-"))
    print("Testing multiplayer takeover in",out,flush=True)
    instance.RUN_DIR=str(out)
    pin_client(out)
    exercise(out,args.source.resolve(),args.slot,args.guest_seats,args.fresh,args.jitter,args.mod_input)
