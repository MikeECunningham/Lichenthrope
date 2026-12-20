"""Round-trip Single Player through the real campaign loader and replay library.

Exercise the guest-free private session as well as ordinary story mode. Keep
all profiles, cards and checkpoint caches under the temporary test directory.
"""
import json
from pathlib import Path
import shlex
import socket
import tempfile
import time

from replay import LEVEL, PROJECT, instance, pin_client, scenarios
from ogmp.mode_settings_suite import _code, _probe
from ogmp.newcampaign_local_suite import CAMPAIGN, FIRST, _ready


def record(progression):
    case = "progression" if progression else "solo"
    client = instance.Instance(case, index=65, keys={"jobs": "3"}, extra_args="--seed 157")
    root = Path(client.writedir)
    try:
        client.start()
        bridge = client.bridge
        bridge.wait(lambda: bridge.status()["level_loaded"] is False, 10, what="title screen")
        assert _probe(client, "BeginSinglePlayerSetup()") == "true"
        assert _probe(client, f'LobbySetSelection("{CAMPAIGN}","{CAMPAIGN}","{LEVEL}",false)') == "true"
        if progression:
            assert _probe(client, 'LobbySetModeSetting("progression",1)') == "true"
        _code(client, "LobbyStart();")
        _ready(client, FIRST)
        bridge.wait(lambda: bridge.status()["game_time"] > 1.2, 40, what="opening dialogue")
        bridge.call("key", key="W", down=True)
        time.sleep(1.3)
        bridge.call("key", key="W", down=False)
        if progression:
            assert _probe(client, "SessionSave(1)", "level") == "true"
            card = root / "Data/SessionSaves/slot1.json"
            bridge.wait(card.exists, 25, what="manual save")
        bridge.wait(lambda: bridge.status()["game_time"] > 4.2, 40, what="campaign movement")
        assert not scenarios.script_errors(client)
    finally:
        client.stop()
    movie = root / "Replays/Last game.lct"
    assert movie.is_file()
    assert b"last_campaign_played" not in movie.read_bytes(), "leaked global history"
    yield case, movie
    if progression:
        for slot in (0, 1):
            card = root / f"Data/SessionSaves/slot{slot}.json"
            data = json.loads(card.read_bytes())
            assert data["timeline"]["ticks"] > 0 and data["single_player"]
            yield f"slot{slot}", card.with_name(f'slot{slot}-{data["image_id"]}.lct')


def lugaru(case):
    # The normal interactive loading prompt and the viewer's local wardrobe
    # must never add a free simulation step or pick a different starting rig.
    offline = case == "lugaru-offline"
    advance = case == "lugaru-next"
    settings = {"jobs": "3", "skip_loading_pause": "false"}
    if offline:
        settings.update(campaign_mp_scaling="0", difficulty_scaling="0", campaign_mp_nightmare="false")
    client = instance.Instance(case, index=65, dialogues=True, keys=settings,
                               extra_args="--seed 863097841")
    campaign = "com-wolfire-lugaru-campaign"
    level = "Data/Levels/LugaruStory/Village.xml"
    try:
        client.start()
        assert _probe(client, 'ProfileEdit("create","Recording Wardrobe","","")') == "true"
        assert _probe(client, 'ProfileEdit("set","Recording Wardrobe","outfit.rabbit","civ")') == "true"
        assert _probe(client, "BeginSinglePlayerSetup()") == "true"
        assert _probe(client, f'LobbySetSelection("{campaign}","{campaign}","{level}",false)') == "true"
        assert _probe(client, f'LobbySetModeSetting("progression",{int(not offline)})') == "true"
        if advance:
            _code(client, 'LobbySetModeSetting("challenge_time",2);'
                          'LobbySetModeSetting("progression_shop",0);')
        _code(client, "LobbyStart();")
        client.bridge.wait(lambda: client.bridge.status()["level"] == level
                           and client.bridge.status()["game_time"] > 3, 120, what="local game start")
        if offline:
            assert not client.bridge.status()["online"]["active"]
        if advance:
            # Cross the scaling HUD's five-second broadcast interval. Unlike
            # accumulated difficulty, its timestamp belongs to this map only.
            client.bridge.wait(lambda: client.bridge.status()["game_time"] > 7, 60,
                               what="first scaling update")
            _code(client, 'SendGlobalMessage("levelwin");', "level")
            next_map = "Data/Levels/LugaruStory/Village_2.xml"
            _ready(client, next_map)
            client.bridge.wait(lambda: client.bridge.status()["game_time"] > 3, 60,
                               what="second chapter")
        assert not scenarios.script_errors(client)
    finally:
        client.stop()
    movie = Path(client.writedir) / "Replays/Last game.lct"
    header = movie.read_bytes()
    assert b"Recording Wardrobe" not in header and b"outfit.rabbit" in header
    return movie


def verify(case, movie, takeover=False):
    assert movie.is_file()
    # Use the first verifier's index from a separate profile, with a
    # different render batch at takeover. A seek from zero cannot pass.
    args = ["--step-batch", 13 if takeover else 17, "--checkpoint-every", 180,
            "--checkpoint-cache", movie.parent / "lookup"]
    if takeover:
        args.extend(["--resume", movie, "--seek", 213, "--ticks", 371])
    else:
        args.extend(["--verify", movie])
    client = instance.Instance("branch" if takeover else "verify-" + case, index=65,
                               keys={"jobs": "5"}, extra_args=shlex.join(map(str, args)))
    root = Path(client.writedir)
    # A valid unrelated campaign record. Attempting a write on a level
    # loader thread would replace the file even if the old record survived.
    original = (b"Overgrowth Save\x03\0\x01\0\x05\0other\x04\0data\x01\0x"
                + bytes(16 + 6))
    client.prepare()
    saved = root / "savefile.sav3"
    saved.write_bytes(original)
    try:
        client.start(reuse_profile=True)
        code = client.process.wait(timeout=180)
        text = (Path(client.dir) / "console.log").read_text(errors="replace")
        assert code == 0, text[-1400:]
        assert "Campaign accepted, loading as state" in text
        if takeover:
            assert "Restored tick 180." in text, text[-1200:]
            assert "Control returned at tick 213" in text
        else:
            assert "matching observations" in text
        assert not scenarios.script_errors(client)
    finally:
        client.stop()
    assert saved.read_bytes() == original, "playback changed the viewer's campaign"
    if not takeover:
        assert not list((root / "Data/SessionSaves").glob("slot*.json"))
    assert not (root / "Data/player_profiles.json").exists()
    print(case, "takeover" if takeover else "verified", movie.stat().st_size, "bytes")


if __name__ == "__main__":
    if {name for _, name in socket.if_nameindex()} != {"lo"}:
        raise SystemExit("Run in a private network namespace with loopback enabled")
    out = Path(tempfile.mkdtemp(dir=PROJECT / "target", prefix="story-"))
    pin_client(out)
    instance.RUN_DIR = str(out)
    print("Test directory", out, flush=True)
    for case in ("lugaru", "lugaru-next", "lugaru-offline"):
        verify(case, lugaru(case))
    for active in (False, True):
        for name, path in record(active):
            verify(name, path)
            if name == "progression":
                verify(name, path, takeover=True)
