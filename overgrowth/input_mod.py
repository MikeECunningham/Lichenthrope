"""Small deterministic input consumer installed only inside test profiles."""
import shutil
from replay import FORK

SOURCE = r'''
int lich_sync_handled_inputs = 0;
// Exercise the checksum of script-only state across predicted input.
// The prior self-reference is collectable at the first confirmed tick
// with the new event, independent of how many earlier ticks were replayed.
int lich_sync_prior_events = 0;
class InputEvent {
    InputEvent@ link;
    int code;
    uint seat;
    ~InputEvent() { lich_sync_prior_events += code; }
}
InputEvent@ lich_sync_current;
array<vec3> lich_sync_history;
void ProcessInputs() {
    const string topic = "session-rules.test";
    uint count = SessionInputCount(topic);
    for (uint i = 0; i < count; i++) {
        uint seat;
        int code, x, y;
        if (!SessionReadInput(topic,i,seat,code,x,y)) continue;
        lich_sync_handled_inputs++;
        @lich_sync_current = InputEvent();
        @lich_sync_current.link = lich_sync_current;
        lich_sync_current.code = code;
        lich_sync_current.seat = seat;
        lich_sync_history.insertLast(vec3(float(x),float(y),float(seat)));
        string value = "{\"count\":"+lich_sync_handled_inputs+",\"last\":"+code+",\"seat\":"+seat+"}";
        if (SessionSetModData("session-rules",value))
            Log(info,"Read session input "+seat+" "+code+" "+x+" "+y+" total "+lich_sync_handled_inputs);
    }
}
'''


def install(directory):
    mod = directory / "session-rules"
    shutil.copytree(FORK / "test/mods/session-rules", mod)
    level = mod / "Data/Scripts/level.as"
    level.parent.mkdir(exist_ok=True)
    source = (FORK / "Data/Scripts/level.as").read_text()
    mark = "void Update(int paused) {"
    assert source.count(mark) == 1
    level.write_text(source.replace(mark, SOURCE + mark + "\n    if(paused==0) ProcessInputs();"))
    return [str(mod)]
