"""Exercise real trigger overlap, two script owners, and seek/rollback.

Run on isolated loopback. A temporary mod moves a hotspot over the controlled
character twice. Both the hotspot script and the level must observe the new
overlap set at each transition. Seeking into an active overlap must not cause
a duplicate entry.
"""
import re
import shutil
import socket
import tempfile

from pathlib import Path
from match_replay import LEVEL
from replay import FORK, PROJECT, drive, instance, pin_client

OBJECT = """<?xml version="1.0" ?>
<Type>generic</Type>
<Hotspot>
    <BillboardColorMap>Data/UI/spawner/thumbs/Hotspot/empty.png</BillboardColorMap>
    <Script>hotspots/overlap_probe.as</Script>
</Hotspot>
"""
SCRIPT = """
void HandleEvent(string event, MovementObject @mo) {
    if (mo.controlled) {
        array<int> ids;
        level.GetCollidingObjects(hotspot.GetID(), ids);
        Log(info, "Contact probe trigger " + event + " " + (ids.find(mo.GetID()) >= 0 ? 1 : 0));
    }
}
"""
STATE = """
int probeAge = 0;
int probeID = -1;
void ProbeLevel(string label, string event, MovementObject @mo) {
    if (mo.controlled && label == "hotspots/overlap_probe.as") {
        array<int> ids;
        level.GetCollidingObjects(probeID, ids);
        Log(info, "Contact probe level " + event + " " + (ids.find(mo.GetID()) >= 0 ? 1 : 0));
    }
}
"""
UPDATE = """
    ++probeAge;
    if (probeAge == 10) {
        probeID = CreateObject("Data/Objects/Hotspots/overlap_probe.xml", true);
        ReadObjectFromID(probeID).SetScale(vec3(4.0f));
        ReadObjectFromID(probeID).SetEnabled(true);
    }
    if (probeAge == 10 || probeAge == 48 || probeAge == 94 || probeAge == 132 || probeAge == 176) {
        for (int i=0; i<GetNumCharacters(); ++i) {
            MovementObject@ actor = ReadCharacter(i);
            if (actor.controlled) {
                if (probeAge == 48 || probeAge == 132) {
                    vec3 eye = actor.position + vec3(0.0f, 1.0f, 0.0f);
                    col.GetSweptSphereCollision(eye, eye - vec3(0.0f, 6.0f, 0.0f), 0.18f);
                    int n = sphere_col.NumContacts();
                    if (n > 0) {
                        CollisionPoint floor = sphere_col.GetContact(0);
                        CollisionPoint before = sphere_col.GetContact(-1);
                        CollisionPoint after = sphere_col.GetContact(n);
                        if (floor.normal.y > 0.1f && floor.position.y < eye.y
                            && before.id == -1 && before.tri == -1
                            && after.id == -1 && after.tri == -1) {
                            Log(info, "Contact probe floor " + probeAge);
                        }
                    }
                }
                vec3 offset = vec3(0.0f, (probeAge == 48 || probeAge == 132) ? 0.0f : 35.0f, 0.0f);
                ReadObjectFromID(probeID).SetTranslation(actor.position + offset);
                Log(info, "Contact probe move " + probeAge + " " + probeID);
                break;
            }
        }
    }
"""


def probes(folder):
    text = (folder / "writedir/logfile.txt").read_text(errors="replace")
    return re.findall(r"Contact probe (trigger|level) (enter|exit) ([01])", text)


def run(out):
    mod = out / "triggers"
    shutil.copytree(FORK / "test/mods/session-rules", mod)
    scripts = mod / "Data/Scripts"
    objects = mod / "Data/Objects/Hotspots"
    objects.mkdir(parents=True)
    (scripts / "hotspots").mkdir(parents=True)
    (objects / "overlap_probe.xml").write_text(OBJECT)
    (scripts / "hotspots/overlap_probe.as").write_text(SCRIPT)
    src = (FORK / "Data/Scripts/level.as").read_text()
    for sig, code in [
        ("void Update(int paused) {", UPDATE),
        ("void HotspotEnter(string str, MovementObject @mo) {", '\n    ProbeLevel(str, "enter", mo);'),
        ("void HotspotExit(string str, MovementObject @mo) {", '\n    ProbeLevel(str, "exit", mo);'),
    ]:
        assert src.count(sig) == 1
        src = src.replace(sig, sig+code)
    (scripts / "level.as").write_text(STATE+src)
    tape = out / "triggers.lct"
    commands = out / "idle.json"
    commands.write_text("[]")
    cache = ["--checkpoint-every", 24, "--checkpoint-cache", out / "anchors"]
    log = drive("record", ["--record", tape, "--match", "survival", "--bots", 0,
                           "--commands", commands, "--ticks", 216, "--seed", 157,
                           "--step-batch", 8, *cache], 2, LEVEL, [str(mod)])
    assert "Recorded 216 ticks" in log
    def floor_hits(directory):
        text = (directory / "writedir/logfile.txt").read_text(errors="replace")
        return re.findall(r"Contact probe floor (\d+)", text)
    assert floor_hits(out / "record") == ["48", "132"], "missing or malformed collision points"
    expected = [(target, event, flag) for event, flag in (("enter","1"),("exit","0")) * 2
                for target in ("trigger","level")]
    observed = probes(out / "record")
    assert observed == expected, observed
    print("Two ordered entries and exits in both scripts", flush=True)
    for tick, skip in [(72, 2), (120, 4), (None, 0)]:
        args = ["--verify", tape, "--step-batch", 19]
        if tick:
            args.extend(["--seek", tick+1, *cache])
        else:
            args.extend(["--rollback-check","35:18:37"])
        name = f"seek-{tick}" if tick else "rewind"
        log = drive(name,args,4 if tick else 0,mods=[str(mod)])
        assert "matching observations" in log
        assert (f"Restored tick {tick}." if tick else "Verified rollback restored") in log
        if tick:
            assert floor_hits(out / name) == ["132"]
            observed = probes(out / name)
            assert observed == expected[skip:], observed
        print(f"Restored at {tick}" if tick else "Rollback passed",flush=True)


if __name__ == "__main__":
    if socket.if_nameindex() != [(1,"lo")]:
        raise SystemExit("Run in a private loopback namespace.")
    folder=Path(tempfile.mkdtemp(dir=PROJECT/"target",prefix="contact-replay-"))
    pin_client(folder)
    instance.RUN_DIR=str(folder)
    print("Test directory",folder,flush=True)
    run(folder)
