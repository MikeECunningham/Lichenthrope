"""Exercise Versus equipment through LT's direct pause-menu load.

The Overdone test also edits the selection and returns to the lobby. Here
the guest and seats stay connected, so both clients reload the scene in place.
Run with multiplayer.py --suite versus-inventory in a private network namespace.
"""
import json
from pathlib import Path
import time

from ogmp.campaign_scaling_suite import RENDER_KEYS
from ogmp.mode_settings_suite import _code, _probe
from ogmp.newcampaign_local_suite import _ready
from ogmp.scenarios import script_errors


def gear(peer):
    state = peer.bridge.call("state")
    items = {item["id"]: item["file"] for item in state["items"]}
    actors = {actor["id"]: actor["weapon_slots"] for actor in state["characters"]}
    seats = peer.bridge.status()["online"]["players"]
    return {
        row["id"]: [items.get(slot) for slot in actors[row["avatar_id"]][:4]]
        for row in seats if row["avatar_id"] in actors
    }


def loads(peer):
    return (Path(peer.dir) / "console.log").read_text(errors="replace").count("Level load completed")


def reload_in_place(peers, slot, level):
    # Reading the old scene in the frame after the load request can give a
    # false positive. Require a new scene on every machine first.
    counts = [loads(p) for p in peers]
    host = peers[0]
    assert _probe(host, f"SessionLoad({slot})", "level") == "true"
    host.bridge.wait(lambda: all(loads(p) > old for p, old in zip(peers, counts)), 55,
                     what="fresh level on all computers")
    for peer in peers:
        _ready(peer, level)


def versus_inventory(ctx):
    mode = "com-wolfire-versus"
    level = "wolfire_versus/22_grass_beach.xml"
    host, guest = peers = [
        ctx.instance(f"inventory_{i}", width=848, height=480, keys={**RENDER_KEYS, "mp_port": str(port)})
        for i, port in enumerate((29898, 29899))
    ]

    def wait(check, description):
        return host.bridge.wait(check, 55, what=description)

    def seats():
        return host.bridge.status()["online"]["players"]

    _code(host, "LobbyBeginHost();LobbyAddBot();")
    guest.bridge.call("connect", ip="127.0.0.1:29898")
    wait(lambda: len(seats()) == 3, "three connected seats")
    _code(host, f'LobbySetSelection("{mode}","{mode}","Data/Levels/{level}",false);LobbyStart();')
    for peer in peers:
        _ready(peer, level)
        _code(peer, 'for (int i=0;i<GetNumCharacters();++i) ReadCharacter(i).static_char=true;', "level")
    wait(lambda: len(gear(host)) == 3, "three active characters")
    roles = {"bot" if s["bot"] else "host" if s["host"] else "guest": s for s in seats()}
    blade = "Data/Items/DogWeapons/DogBroadSword.xml"
    expected = [
        ("host", blade, "_at_grip,false"),
        ("host", "Data/Items/rabbit_weapons/rabbit_knife.xml", "_at_sheathe,true"),
        ("bot", "Data/Items/staffbasic.xml", "_at_grip,false"),
        ("guest", "Data/Items/flint_knife.xml", "_at_grip,false"),
    ]
    for role, path, socket in expected:
        weapon = "15" if path == blade else f'CreateObject("{path}",true)'
        actor = roles[role]["avatar_id"]
        _code(host, f'int item={weapon};ReadObjectFromID({actor}).AttachItem(ReadObjectFromID(item),{socket});', "level")

    def equipped(peer):
        hands = gear(peer)
        return all(path in hands.get(roles[role]["id"], []) for role, path, _ in expected)

    # The host issues the guest's knife. An older empty-hand snapshot can
    # still be in flight until the guest has reported its new inventory.
    wait(lambda: equipped(guest), "guest equipped")
    received = host.bridge.status()["online"]["records_in"]
    wait(lambda: host.bridge.status()["online"]["records_in"] > received and equipped(host),
         "host received guest equipment")
    before = gear(host)
    assert before == gear(guest)
    card = Path(host.writedir, "Data", "SessionSaves", "slot2.json")
    assert _probe(host, "SessionSave(2)", "level") == "true"
    wait(card.exists, "inventory committed")
    rows = json.loads(card.read_text())["world"]["actors"]
    for seat, slots in before.items():
        saved = rows[f"seat{seat}"]["inventory"]
        assert [w and w["path"] for w in saved] == slots
        for w in saved:
            if w and w["path"] == blade:
                assert w["map_item"] == 15

    reload_in_place(peers, 2, level)
    wait(lambda: all(gear(p) == before for p in peers), "equipment restored to its original slots")
    assert _probe(host, "int(coop_saved_inventory.length())", "level") == "3"
    _code(host, "coop_level_start=the_time-kCoopStartRead-1;CoopStoryUpdate();"
          "for(uint i=0;i<coop_seen_times.length();++i)coop_seen_times[i]=the_time-kCoopArmDelay-1;"
          "CoopStoryUpdate();", "level")
    time.sleep(.5)
    for peer in peers:
        assert gear(peer) == before
        assert sum(i["file"] == blade for i in peer.bridge.call("state")["items"]) == 2
        assert not script_errors(peer)
    return {"passed": True, "metrics": {"seats": len(before), "weapons": len(expected)}}
