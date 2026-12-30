"""Real Play/Join, two local cameras, a guest and a dormant lobby bot.

Use a private loopback namespace. The test records its own two-character
Freeplay match unless given an equivalent 14+ second recording.
"""
import argparse
import os
from pathlib import Path
import shutil
import socket
import tempfile
import time

from replay import PROJECT, instance, pin_client, scenarios
from workshop_replay import mount, requested_stack, require_stack
from ogmp.campaign_scaling_suite import RENDER_KEYS
from ogmp.mode_settings_suite import SANDBOX_MAP, _code, _probe


def game(name, index):
    return instance.Instance(name, index=index, width=1024, height=720,
                             keys={**RENDER_KEYS, "jobs": str(1 + index % 3),
                                   "mp_port": str(28721 + index - 72)},
                             extra_args="--seed 807")


def control(g, action, value=""):
    return _probe(g, f'LichLink("replay_{action}","{value}")')


def click(g, window, x, y):
    left, top, right, bottom = next(
        w["rect"] for w in g.bridge.call("ui_state")["windows"] if w["name"] == window)
    for buttons in (0, 1, 0):
        g.bridge.call("pointer", x=int(left + (right-left)*x), y=int(top + (bottom-top)*y),
                      buttons=buttons)
        time.sleep(.09)


def roster(g):
    return g.bridge.status()["online"]["players"]


def waiting(g, n):
    def back():
        s = g.bridge.status()
        return (not s["level_loaded"] and s["online"]["lobby_waiting"]
                and len(s["online"]["players"]) == n)
    g.bridge.wait(back, 45, what=f"{g.name} lobby with {n} seats")
    time.sleep(.3)


def start(g, stack):
    mount(g, stack)
    g.start(reuse_profile=True)


def play(g, stack):
    start(g, stack)
    _code(g, 'imGUI.receiveMessage(IMMessage("Play"));')
    waiting(g, 1)
    assert not g.bridge.status()["online"]["network_worker"]


def clock(g):
    return g.bridge.status()["game_time"]


def key(g, name):
    assert g.bridge.call("key", key=name)["ok"]


def console(g):
    return (Path(g.dir) / "console.log").read_text(errors="replace")


def record(stack=()):
    g = game("record", 71)
    try:
        play(g, stack)
        _code(g, f'LobbyAddBot();LobbySetSelection("freeplay","","{SANDBOX_MAP}",false);'
                 'StartSelectedLobbyMap();')
        scenarios.wait_loaded(g)
        g.bridge.wait(lambda: clock(g) > 14, 90, what="source match")
        assert not scenarios.script_errors(g)
        if stack:
            require_stack(console(g), stack)
    finally:
        g.stop()
    return Path(g.writedir) / "Replays/Last game.lct"


def install(g, tape):
    folder = Path(g.writedir) / "Replays"
    folder.mkdir(exist_ok=True)
    shutil.copyfile(tape, folder / f"{g.name}.lct")


def pad(g, button, delay=.12):
    for down in (True, False):
        assert g.bridge.call("virtual_pad", action="button", slot=0, button=button, down=down)["ok"]
        time.sleep(delay if down else .17)


def leave(g):
    key(g, "escape")
    time.sleep(.2)
    assert g.bridge.status()["level_loaded"], "Escape should ask before leaving"
    key(g, "return")


def exercise(out, tape, stack=()):
    host, guest = game("host", 72), game("guest", 73)
    viewers = [host, guest]

    def clocks(expected):
        def both():
            return all(abs(clock(g) - expected) < .003 for g in viewers)
        host.bridge.wait(both, 25, what=f"both clocks at {expected}")
        time.sleep(.15)
        assert both(), (expected, [clock(g) for g in viewers])

    try:
        play(host, stack)
        install(host, tape)
        host.bridge.call("virtual_pad", action="attach", slot=0)
        time.sleep(.2)
        pad(host, 0)
        waiting(host, 2)
        couch = next(p["id"] for p in roster(host) if p["local_index"] == 1)
        assert _probe(host, "LobbyAddBot()") == "true"
        waiting(host, 3)
        assert host.capture(str(out / "games.png"))
        click(host, "##lobby_browser", .90, .23)
        assert control(host, "mode") == "1"
        assert host.capture(str(out / "recordings.png"))
        click(host, "##lobby_browser", .50, .39)
        assert control(host, "title") == "host"
        assert control(host, "ready") == "1"
        assert _probe(host, "LobbyOpenToNetwork()") == "true"
        start(guest, stack)
        _code(guest, 'imGUI.receiveMessage(IMMessage("Join"));')
        guest.bridge.call("menu", script="multiplayer_connect.as")
        _code(guest, 'address="127.0.0.1:28721";Connect(false);')
        waiting(guest, 4)
        folder = Path(guest.writedir) / "Replays"
        host.bridge.wait(lambda: control(host, "ready") == "1", 30, what="automatic replay transfer")
        received, = folder.glob("*.lct")
        assert received.read_bytes() == tape.read_bytes()
        assert not list(folder.glob("*.part"))
        assert "Recording found" in control(guest, "status")
        # A matching file with a completely different name is sufficient.
        kept = received.with_name("local name.lct")
        received.rename(kept)
        control(guest, "refresh")
        guest.bridge.wait(lambda: "Recording found" in control(guest, "status"), 10, what="local copy")
        host.bridge.wait(lambda: control(host, "ready") == "1", 15, what="matching film by content")
        control(host, "select", 0)
        time.sleep(.25)
        assert control(host, "ready") == "1", "reselecting the same film lost the guest"
        assert list(folder.glob("*.lct")) == [kept]
        print("Guest kept the verified recording and reused it under a different name", flush=True)
        remote = next(p["id"] for p in roster(host) if p["peer_id"] != 255 and not p["bot"])
        seats = {(p["id"], p["bot"], p["name"]) for p in roster(host)}
        # The file can disappear between browsing and pressing Watch.
        # An unsuccessful open must restore the live session and its devices.
        source = Path(host.writedir) / "Replays/host.lct"
        backup = source.with_suffix(".aside")
        source.rename(backup)
        try:
            click(host, "##lobby_cards", .9, .5)
            host.bridge.wait(lambda: "Cannot start a replay" in console(host), 12,
                             what="recording rechecked at launch")
            for g in viewers:
                waiting(g, 4)
        finally:
            backup.rename(source)
        control(host, "refresh")
        control(host, "select", 0)
        for run in range(2):
            for seat in (remote, couch):
                assert control(host, "remote", seat) != "1"
            click(host, "##lobby_cards", .5, .5)
            if run:
                # Exercise the actual remote checkboxes for the two viewers.
                # The host is always checked, the bot has no remote.
                # Font metrics and player names can change row height.
                def checkboxes():
                    rows = host.bridge.call("ui_state")["checkboxes"]
                    return [r["rect"] for r in rows if "##remote" in r["label"]]
                host.bridge.wait(lambda: len(checkboxes()) == 2, 10, what="two assignable remotes")
                for index in range(2):
                    x, y, _, bottom = checkboxes()[index]
                    for buttons in (0, 1, 0):
                        host.bridge.call("pointer", x=round(x+8), y=round((y+bottom)/2), buttons=buttons)
                        time.sleep(.1)
                for seat in (remote, couch):
                    assert control(host, "remote", seat) == "1"
            assert host.capture(str(out / f"remotes{run}.png"))
            click(host, "##lobby_cards", .9, .5)
            for g in viewers:
                g.bridge.wait(lambda: g.bridge.status()["level_loaded"] and clock(g) > .8, 90,
                              what=f"viewer {g.name}")
            key(host, "k")
            host.bridge.wait(lambda: console(host).count("Replay remote 255 Pause") > run,
                             10, what="host pauses")
            at = clock(host)
            clocks(at)
            for g in viewers:
                assert g.capture(str(out / f"{g.name}-paused{run}.png"))
            key(guest, "right")
            time.sleep(.4)
            clocks(at + 5 * run)
            pad(host, 10, .35)
            assert console(host).count("Replay camera 2 Free") > run
            assert "Replay camera 2 Free" not in console(guest)
            assert host.capture(str(out / f"fly{run}.png"))
            # The second local controller cannot dismiss the whole room,
            # even when the host has lent it a playback remote.
            pad(host, 1)
            pad(host, 14)
            time.sleep(.3)
            clocks(at + 10 * run)
            assert len(roster(host)) == 2, "watching must not join the film"
            if run == 0:
                key(host, "right")
                clocks(at + 5)
            key(host, "left")
            clocks(at + 5 * run)
            if run == 0:
                leave(guest)
                waiting(guest, 4)
                assert host.bridge.status()["level_loaded"], "guest ended the host's viewing"
            leave(host)
            for g in viewers:
                waiting(g, 4)
                text = console(g)
                assert text.count("ticks with matching observations") > run, text[-1200:]
                assert "DESYNC" not in text and not scenarios.script_errors(g)
                assert control(g, "mode") == "1"
            assert {(p["id"], p["bot"], p["name"]) for p in roster(host)} == seats
            print("Matched clocks and restored all four seats, guest controls", bool(run), flush=True)

        _code(host, f'FilmClose();LobbySetSelection("freeplay","","{SANDBOX_MAP}",false);')
        guest.bridge.wait(lambda: control(guest, "mode") != "1", 12, what="leave Replay mode")
        _code(host, "StartSelectedLobbyMap();")
        for g in viewers:
            scenarios.wait_loaded(g)
            g.bridge.wait(lambda: len(roster(g)) == 4 and clock(g) > 1.2, 40, what="live four-seat match")
            assert not scenarios.script_errors(g)
        print("Ordinary multiplayer recovered after replay playback", flush=True)
    finally:
        for g in reversed(viewers):
            g.stop()


if __name__ == "__main__":
    if {name for _, name in socket.if_nameindex()} != {"lo"}:
        raise SystemExit("Use an isolated network namespace with only loopback enabled.")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("tape", type=Path, nargs="?")
    parser.add_argument("--workshop", action="append", default=[], type=Path,
                        help="trusted Workshop package to enable in each test profile")
    parser.add_argument("--mod", action="append", default=[], type=Path,
                        help="trusted local package to enable in each test profile")
    args = parser.parse_args()
    stack = requested_stack(args.workshop, args.mod)
    # A virtual display with no window manager never gives either game
    # focus. Only these private test windows should accept the injected pad.
    os.environ.setdefault("LICH_TEST_HIDE_WINDOW", "1")
    if stack:
        os.environ["LICH_TRACE_MENUS"] = "1"
    root = Path(tempfile.mkdtemp(dir=PROJECT/"target", prefix="shared-replay-"))
    print("Shared replay test", root, flush=True)
    pin_client(root)
    instance.RUN_DIR = str(root)
    exercise(root, args.tape or record(stack), stack)
