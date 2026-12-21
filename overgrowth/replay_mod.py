"""Checkpoint a cyclic script dictionary and compare native texture handles.
Only the managed test profiles receive the fixture. Never edit installed mods.
"""
from pathlib import Path
import json
import shutil
import shlex
import socket
import tempfile

from replay import pin_client, PROJECT, FORK, instance, scenarios

SCRIPT = """
dictionary lich_test;
TextureAssetRef checkpoint_icon;
TextureAssetRef cleared_icon;
FontSetup checkpoint_font;
int torch_root = -1, torch_parent = -1, torch_trigger = -1;
Object@ stored_trigger;
Object@ cleared_trigger;
MovementObject@ stored_actor;
RiggedObject@ stored_rig;
ScriptParams@ stored_level;
Level@ borrowed_level;
TokenIterator word_cursor;
CollisionPoint sample_collision;
NavPoint sample_path;
array<KeyboardPress> sample_event;
array<vec3> saved_path;
array<vec3>@ saved_alias;
array<vec4> saved_pose;
array<vec2> saved_uv;
vec3 path_position;
bool path_valid;
ScriptParams@ trigger_params;
Skeleton@ stored_skeleton;
array<AnimationClient@> stored_animation;
array<MovementObject@> actor_aliases;
int stored_actor_id = -1;
vec3 torch_destination, expected_trigger;
// a destructor can run script and grow the active context's stack
int lich_sync_droppedLabels = 0;
class CheckpointItem {
    int label;
    ~CheckpointItem() { lich_sync_droppedLabels += label; }
}
CheckpointItem@ lich_sync_ownedItem;
int lich_sync_cyclicLabels = 0;
int lich_sync_order = 0;
int lich_sync_disposals = 0;
class Retained {
    ~Retained() {
        ++lich_sync_disposals;
        if (lich_sync_disposals == 1) @lich_sync_retained = this;
    }
}
Retained@ lich_sync_retained;
class Ordered {
    Ordered@ next;
    int label;
    ~Ordered() { lich_sync_order = 10*lich_sync_order + label; }
}
Ordered@ lich_sync_first;
Ordered@ lich_sync_second;
array<vec3> lich_sync_path;
class Ring {
    Ring@ next;
    int label;
    ~Ring() { lich_sync_cyclicLabels += label; }
}
Ring@ lich_sync_retainedCycle;
// A long chain can represent a graph of connected hotspots. Verify both
// traversal past the old recursion limit and the identity of a shared tail.
class RouteNode {
    RouteNode@ next;
    int number;
}
RouteNode@ lich_sync_route;
RouteNode@ lich_sync_destination;
void CheckDeepRoute(int64 tick) {
    if (tick == 212) {
        @lich_sync_destination = RouteNode();
        @lich_sync_route = lich_sync_destination;
        for (int i = 1; i <= 192; ++i) {
            RouteNode@ head = RouteNode();
            @head.next = lich_sync_route;
            head.number = i;
            @lich_sync_route = head;
        }
    }
    if (tick != 350 && tick != 475) return;
    RouteNode@ part = lich_sync_route;
    for (int i = 192; i > 0; --i) {
        if (part is null || part.number != i) {
            Log(error,"Mod sync failed restoring deep route");
            return;
        }
        @part = part.next;
    }
    if (part is null || part !is lich_sync_destination)
        Log(error,"Mod sync failed restoring route alias");
    else Log(info,"Deep route verified " + tick);
}
void ReplaceRing(int label) {
    @lich_sync_retainedCycle = Ring();
    lich_sync_retainedCycle.label = label;
    @lich_sync_retainedCycle.next = lich_sync_retainedCycle;
}
int testReleased = 0;
class ReleaseLink {
    int remaining;
    ~ReleaseLink() { ReleaseStep(remaining); }
}
void ReleaseStep(int left) {
    ++testReleased;
    if (left > 0) {
        ReleaseLink@ next = ReleaseLink();
        next.remaining = left - 1;
        @next = null;
    }
}
void TestNestedScene(int64 tick) {
    // Change only a field inside a cycle. The tick checksum must see it,
    // while all the presentation and checkpoint-only changes below do not.
    if (tick == 220) lich_sync_path.insertLast(vec3(1,2,3));
    if (tick == 255) lich_sync_retainedCycle.label = 8;
    if (tick == 284) lich_sync_path[0].z = 5;
    if (tick == 308) lich_sync_path[0].z = 3;
    if (tick == 275) lich_sync_retainedCycle.label = 3;
    if (tick == 210) {
        @lich_sync_ownedItem = CheckpointItem();
        lich_sync_ownedItem.label = 4;
        ReplaceRing(3);
        Retained@ firstOwner = Retained();
        @firstOwner = null;
        // Allocation order is the reverse of root declaration order.
        @lich_sync_second = Ordered();
        @lich_sync_second.next = lich_sync_second;
        lich_sync_second.label = 6;
        @lich_sync_first = Ordered();
        @lich_sync_first.next = lich_sync_first;
        lich_sync_first.label = 2;
    }
    if (tick == 350 || tick == 367 || tick == 415 || tick == 475) {
        int expected = tick == 350 ? 0 : 3;
        if (lich_sync_disposals == 1 && (lich_sync_retained !is null) == (tick == 350))
            Log(info, "One finalization verified " + tick);
        else
            Log(error, "Wrong finalization count " + lich_sync_disposals);
        if (lich_sync_order != (tick == 350 ? 0 : 62))
            Log(error, "Wrong cleanup order " + lich_sync_order);
        else
            Log(info, "Expected cleanup order " + lich_sync_order);
        if (lich_sync_retainedCycle !is null && lich_sync_retainedCycle.next is lich_sync_retainedCycle &&
            lich_sync_retainedCycle.label == (tick == 350 ? 3 : 5) && lich_sync_cyclicLabels == expected)
            Log(info, "Cycle lifetime verified " + tick);
        else
            Log(error, "Unexpected cycle lifetime " + tick + ": " + lich_sync_cyclicLabels);
    }
    if (tick == 350) {
        if (lich_sync_droppedLabels != 0 || lich_sync_ownedItem is null || lich_sync_ownedItem.label != 4)
            Log(error, "Spurious release at 350 " + lich_sync_droppedLabels);
        else
            Log(info, "First object lifetime verified");
        testReleased = 0;
        ReleaseStep(16);
        if (testReleased == 17)
            Log(info, "Release chain verified");
    }
    if (tick == 118)
        CreateObject("Data/Objects/checkpoint_pair.xml",true);
    if (tick == 136 && ObjectExists(5173))
        QueueDeleteObjectID(5173);
    if (tick == 350 && !ObjectExists(5173) && ObjectExists(5174) &&
        abs(ReadObjectFromID(5174).GetTranslation().x - 95.0f) < 0.0001f)
        Log(info, "Surviving descriptor verified");
    if (tick == 164) {
        torch_root = CreateObject("Data/Objects/lights/torch.xml", true);
        array<int>@ triggers = GetObjectIDsType(_hotspot_object);
        for (uint i=0; i<triggers.length(); ++i) {
            int parent = ReadObjectFromID(triggers[i]).GetParent();
            if (parent >= 0 && ReadObjectFromID(parent).GetParent() == torch_root) {
                torch_trigger = triggers[i];
                torch_parent = parent;
            }
        }
        Log(info, "Nested ids "+torch_root+" "+torch_parent+" "+torch_trigger);
    }
    if (tick == 179 && ObjectExists(torch_trigger)) {
        @stored_trigger = ReadObjectFromID(torch_trigger);
        @cleared_trigger = stored_trigger;
        @stored_actor = ReadCharacter(0);
        stored_actor_id = stored_actor.GetID();
        @borrowed_level = level;
        @stored_level = level.GetScriptParams();
        word_cursor.Init();
        word_cursor.FindNextToken("previous second");
        sample_collision.position = vec3(1,2,3);
        sample_collision.normal = vec3(0,1,0);
        sample_collision.custom_normal = vec3(0,0,-1);
        sample_collision.id = 45678;
        sample_collision.tri = 88;
        saved_path.resize(97);
        @saved_alias = saved_path;
        for (int i=0; i<97; ++i) {
            saved_path[i] = vec3(i, -i, 7 + 3*i);
        }
        saved_pose.insertLast(vec4(3,2,1,-8));
        saved_uv.insertLast(vec2(-1,37));
        sample_event.resize(1);
        sample_event[0].s_id = 114;
        sample_event[0].keycode = 732;
        sample_event[0].scancode = 8;
        sample_event[0].mod = 36;
        sample_path = GetNavPoint(stored_actor.position);
        path_position = sample_path.GetPoint();
        path_valid = sample_path.IsSuccess();
        @trigger_params = stored_trigger.GetScriptParams();
        stored_level.SetString("lich_checkpoint_level_value", "level state from before tick 300");
        stored_level.SetInt("lich_count", -482);
        trigger_params.SetFloat("lich_height", -2.5f);
        @lich_test["trigger_parameters"] = @trigger_params;
        @stored_rig = stored_actor.rigged_object();
        @stored_skeleton = stored_rig.skeleton();
        stored_animation.resize(1);
        @stored_animation[0] = stored_rig.anim_client();
        @lich_test["skeleton"] = @stored_skeleton;
        actor_aliases.resize(2);
        @actor_aliases[0] = stored_actor;
        @actor_aliases[1] = stored_actor;
        @lich_test["scene_object"] = @stored_trigger;
    }
    if (tick == 203) @cleared_trigger = null;
    if (tick == 350) {
        Object@ from_map;
        lich_test.get("scene_object", @from_map);
        Object@ actual_trigger = ReadObjectFromID(torch_trigger);
        MovementObject@ actual_actor = ReadCharacterID(stored_actor_id);
        bool correct = saved_alias is saved_path && saved_path.length() == 97 &&
            saved_pose.length() == 1 && saved_pose[0].a == -8 &&
            saved_uv.length() == 1 && saved_uv[0].x == -1 && saved_uv[0].y == 37;
        for (int i = 0; correct && i < 97; ++i) {
            correct = saved_path[i] == vec3(i, -i, 7 + 3*i);
        }
        if (correct && borrowed_level is level && sample_collision.position.z == 3 &&
            sample_collision.id == 45678 && sample_event.length() == 1 &&
            sample_event[0].keycode == 732 && sample_event[0].s_id == 114 &&
            sample_event[0].mod == 36 && sample_event[0].scancode == 8 &&
            word_cursor.GetToken("old") == "" &&
            word_cursor.GetToken("previous second") == "previous" &&
            sample_path.IsSuccess() == path_valid && sample_path.GetPoint() == path_position)
            Log(info, "Native records restored");
        else
            Log(error, "Native records not restored");
        ScriptParams@ nested_parameters;
        lich_test.get("trigger_parameters", @nested_parameters);
        if (stored_level is level.GetScriptParams() &&
            trigger_params is actual_trigger.GetScriptParams() && nested_parameters is trigger_params &&
            stored_level.GetString("lich_checkpoint_level_value") == "level state from before tick 300" &&
            stored_level.GetInt("lich_count") == -482 &&
            !stored_level.HasParam("later_mutation") && trigger_params.GetFloat("lich_height") == -2.5f)
            Log(info, "Nested parameter maps restored");
        else
            Log(error, "Nested parameter maps not restored");
        Skeleton@ bound_skeleton;
        lich_test.get("skeleton", @bound_skeleton);
        RiggedObject@ rig = actual_actor.rigged_object();
        if (stored_rig is rig && stored_skeleton is rig.skeleton() &&
            bound_skeleton is stored_skeleton && stored_animation.length() == 1 &&
            stored_animation[0] is rig.anim_client())
            Log(info, "Actor rig restored");
        else
            Log(error, "Actor rig not restored");
        if (stored_trigger is actual_trigger && stored_trigger !is null &&
            from_map is actual_trigger && cleared_trigger is null &&
            stored_actor is actual_actor && stored_actor !is null &&
            actor_aliases.length() == 2 && actor_aliases[0] is actual_actor && actor_aliases[1] is actual_actor)
            Log(info, "Scene handles restored");
        else
            Log(error, "Scene handles not restored");
    }
    if (tick == 395 && (lich_sync_ownedItem is null || lich_sync_ownedItem.label != 7 || lich_sync_droppedLabels != 4))
        Log(error, "Spurious release at 395 " + lich_sync_droppedLabels);
    if (tick == 366) {
        @lich_sync_ownedItem = CheckpointItem();
        lich_sync_ownedItem.label = 7;
        ReplaceRing(5);
        @lich_sync_retained = null;
        @lich_sync_first = null;
        @lich_sync_second = null;
        @cleared_trigger = stored_trigger;
        @stored_trigger = null;
        @stored_actor = null;
        stored_level.SetString("lich_checkpoint_level_value", "changed");
        stored_level.SetInt("lich_count", 542);
        stored_level.SetInt("later_mutation", 1);
        trigger_params.SetFloat("lich_height", 17.0f);
        @borrowed_level = null;
        word_cursor.FindNextToken("previous second");
        sample_collision.id = -1;
        @saved_alias = null;
        saved_path.resize(0);
        saved_pose[0] = vec4(9,8,7,6);
        saved_uv.resize(0);
        sample_event.resize(0);
        sample_path = NavPoint();
        @stored_level = null;
        @trigger_params = null;
        lich_test.delete("trigger_parameters");
        @stored_rig = null;
        @stored_skeleton = null;
        lich_test.delete("skeleton");
        stored_animation.resize(0);
        actor_aliases.resize(0);
    }
    if (tick == 187 && ObjectExists(torch_trigger)) {
        vec3 offset(8.0f, 1.0f, -3.0f);
        torch_destination = ReadObjectFromID(torch_root).GetTranslation()+offset;
        expected_trigger = ReadObjectFromID(torch_trigger).GetTranslation()+offset;
        ReadObjectFromID(torch_root).SetTranslation(torch_destination);
    }
    if ((tick == 188 || tick == 350) && ObjectExists(torch_trigger)) {
        float d = distance(ReadObjectFromID(torch_trigger).GetTranslation(),expected_trigger);
        float r = distance(ReadObjectFromID(torch_root).GetTranslation(),torch_destination);
        Log(info, "Torch displacement error "+tick+" "+r+" "+d);
        if(d < 0.0001f && r < 0.0001f) Log(info, "Torch position verified "+tick);
    }
    if (tick == 350 && ObjectExists(torch_trigger) && ObjectExists(torch_parent) &&
        ObjectExists(torch_root) && ReadObjectFromID(torch_trigger).GetParent() == torch_parent &&
        ReadObjectFromID(torch_parent).GetParent() == torch_root)
        Log(info, "Nested scene restored");
    if (tick == 431 && ObjectExists(torch_root))
        QueueDeleteObjectID(torch_root);
    if (tick == 470 && !ObjectExists(torch_trigger) && !ObjectExists(torch_parent) && !ObjectExists(torch_root))
        Log(info, "Nested scene removed");
}
void CheckTestGraph() {
    int64 n=0;
    if(lich_test.get("tick",n)==false){
        dictionary@ inner = dictionary();
        inner["name"]="memory";
        array<int>@ indices={4,8,15,16,23,42};
        @inner["primes"]=@indices;
        @lich_test["child"]=@inner;
        @lich_test["alias"]=@inner;
        @inner["parent"]=@lich_test;
    }
    lich_test["tick"]=n+1;
    CheckDeepRoute(n);
    if (!LichInTick() || LichTick() < 1) Log(error,"Mod sync failed outside the tick");
    string key = "session-rules/party";
    int64 prior = LichAccumulator(key);
    uint a = LichRandom("session-rules/test", 4, 0);
    uint b = LichRandom("session-rules/other");
    if (a != LichRandom("session-rules/test", 4, 0))
        Log(error,"Mod sync failed addressing a draw");
    // Contributions can arrive before a declaration in the same tick.
    if (!LichAccumulate(key, -8) || !LichRegisterAccumulator(key, -11)
       || !LichAccumulate(key, 6) || LichAccumulator(key) != prior)
        Log(error,"Mod sync failed staging contributions");
    if ((n==0 && prior!=0) || (n>0 && prior != -11 - n*2))
        Log(error,"Mod sync failed restoring "+n+" value "+prior);
    if (n==360) Log(info, "Mod sync verified "+prior+" sample "+a);
    TestNestedScene(n);
    // Straddle a seek point. A wall timer or an origin left behind in a
    // discarded future would give a different answer after the restore.
    if(n==251) StartStopwatch();
    if(n==371) {
        uint64 duration = StopAndReportStopwatch();
        Log(info, "Script stopwatch ns " + duration);
        if(StopAndReportStopwatch()==0) Log(info, "Same tick stopwatch verified");
        if(abs(ImGui_GetTime() - float(LichTick()) / 120.0f) < 0.0001f)
            Log(info, "Simulation UI timer verified");
    }
    if (n == 113) {
        checkpoint_icon = LoadTexture("Data/Textures/Cursors/minus_nocompress.png", TextureLoadFlags_NoMipmap);
        cleared_icon = checkpoint_icon;
        checkpoint_font.fontName = "A stored font with a name too long for inline storage";
        checkpoint_font.size = 17;
        checkpoint_font.rotation = 12.5f;
        checkpoint_font.shadowed = true;
        checkpoint_font.color = vec4(0.25f,0.5f,0.75f,1.0f);
    }
    if (n == 241) cleared_icon.Clear();
    if(n==350 || n==470){
        IMFixedMessageOnMouseOver@ message = IMFixedMessageOnMouseOver(null, null, null);
        IMMouseOverBehavior@ base = message;
        IMMouseOverBehavior@ other = IMMouseOverShowBorder();
        IMMouseOverBehavior@ empty;
        IMFixedMessageOnMouseOver@ back = cast<IMFixedMessageOnMouseOver>(base);
        IMFixedMessageOnMouseOver@ wrong = cast<IMFixedMessageOnMouseOver>(other);
        IMFixedMessageOnMouseOver@ missing = cast<IMFixedMessageOnMouseOver>(empty);
        IMMouseOverShowBorder@ border = cast<IMMouseOverShowBorder>(other);
        if (message !is null && back is message && wrong is null && missing is null && border !is null) {
            Log(info, "Widget casts "+n);
        } else {
            Log(info, "Widget type mismatch "+n);
        }
        dictionary@ a, b, root;
        array<int>@ list;
        string name;
        // Load the lexicographically later texture first. Repeat in reverse
        // order to check cache hits, copies and comparison of script values.
        TextureAssetRef b_icon = LoadTexture("Data/Textures/Cursors/plus_nocompress.png");
        TextureAssetRef a_icon = LoadTexture("Data/Textures/Cursors/minus_nocompress.png");
        TextureAssetRef copy_icon = a_icon;
        TextureAssetRef cached_icon = LoadTexture("Data/Textures/Cursors/minus_nocompress.png");
        TextureAssetRef cached_b = LoadTexture("Data/Textures/Cursors/plus_nocompress.png");
        TextureAssetRef held_icon = LoadTexture("Data/Textures/Cursors/minus_nocompress.png", TextureLoadFlags_NoMipmap);
        if (checkpoint_font.fontName == "A stored font with a name too long for inline storage" &&
            checkpoint_font.size == 17 && checkpoint_font.rotation == 12.5f &&
            checkpoint_font.shadowed && checkpoint_font.color.x == 0.25f)
            Log(info, "Font restored "+n);
        if(checkpoint_icon.IsValid() && checkpoint_icon == held_icon && !cleared_icon.IsValid() &&
           checkpoint_icon != a_icon) Log(info, "Texture restored "+n);
        if (a_icon.IsValid() && b_icon.IsValid() && a_icon == copy_icon &&
            cached_icon == a_icon && cached_b == b_icon && a_icon != b_icon &&
            a_icon < b_icon && b_icon > cached_icon && !(a_icon < copy_icon)) {
            copy_icon.Clear();
            if (!copy_icon.IsValid() && a_icon.IsValid()) Log(info,"Texture order "+n);
        }
        lich_test.get("child",@a);
        lich_test.get("alias",@b);
        a.get("parent",@root);
        a.get("name",name);
        a.get("primes",@list);
        if (a is b && root is lich_test && name=="memory" && list[5]==42)
            Log(info,"Dictionary continuity "+n);
    }
}
"""


def check_script_witness(out):
    with (out/"trace.jsonl").open() as trace:
        at = {tick: fields["@script-roots"] for tick, _, fields, _ in map(json.loads,trace)}
    assert len(at)==580 and all(n>0 for n,_ in at.values())
    assert at[5]==at[150] and at[5]!=at[235]
    assert at[235]==at[332] and at[235]!=at[265] and at[235]!=at[394]
    assert at[235]!=at[295] and at[295]!=at[265]
    print("Verified script digest changes on nested and direct writes", flush=True)


def run(out):
    mod = out/"session-rules"
    shutil.copytree(FORK/"test/mods/session-rules", mod)
    level = mod/"Data/Scripts/level.as"
    level.parent.mkdir(exist_ok=True)
    source = (FORK/"Data/Scripts/level.as").read_text()
    begin = "void Update(int paused) {"
    assert source.count(begin)==1
    level.write_text(source.replace(begin, SCRIPT + "\n" + begin + "\n    CheckTestGraph();"))
    pair = mod/"Data/Objects/checkpoint_pair.xml"
    pair.parent.mkdir(exist_ok=True)
    entries = [
        f'<EnvObject t0="{x}" t1="-47" t2="45" s0="1" s1="1" s2="1" q0="0" q1="0" q2="0" q3="1" '
        f'id="{i}" color_r="1" color_g="1" color_b="1" type_file="Data/Objects/Environment/camp/stick.xml">'
        '<parameters /></EnvObject>'
        for i,x in ((5173,94),(5174,95))
    ]
    pair.write_text('<?xml version="2.0" ?>\n<Type>saved</Type><ActorObjects>'+''.join(entries)+'</ActorObjects>')
    tape = out/"archive.lct"
    for case in ("record","resume","rollback","wrong-content","missing-mod","external","recompute"):
        recording = case in ("record", "external")
        if case == "external":
            # A handle to a user's other saves cannot travel with the match.
            # It must block pinning, never silently become a dangling handle.
            tape = out/"external.lct"
            fixture = 'SavedLevel@ outside_campaign;\n' + begin + """
    @outside_campaign = save_file.GetSave("", "global", "");
"""
            level.write_text(source.replace(begin, fixture))
        if case=="wrong-content":
            level.write_text(level.read_text().replace("memory","changed"))
        args = ["--checkpoint-cache",out/"cache","--checkpoint-every","300","--step-batch","8" if recording else "17","--ticks","580"]
        if case=="record":
            args.extend(["--trace",out/"trace.jsonl"])
        if recording:
            args.extend(["--record",tape,"--seed","157"])
        elif case == "rollback":
            # Cross the handle changes at 366 and deletion at 431 in separate windows.
            args.extend(["--verify",tape,"--rollback-check","345:23:72"])
        else:
            args.extend(["--verify",tape,"--seek","312"])
        client = instance.Instance(case,index=65,keys={"jobs":"1" if recording else "3"},
                level="Data/Levels/fight_test.xml" if recording else "",
                mods=[] if case=="missing-mod" else [str(mod)],extra_args=shlex.join(map(str,args)))
        try:
            try:
                client.start(30)
            except Exception:
                if case not in ("wrong-content", "missing-mod") or not client.process:
                    raise
            code=client.process.wait(timeout=90)
            log=(Path(client.dir)/"console.log").read_text(errors="replace")
            if case in ("external", "recompute"):
                assert code == 0 and not scenarios.script_errors(client), log[-1500:]
                assert "Restored tick" not in log, log[-1500:]
                if recording:
                    assert "Skipping checkpoint at 300" in log and "outside_campaign" in log, log[-1500:]
                else:
                    assert "matching observations" in log, log[-1500:]
            elif case in ("record","resume","rollback"):
                assert code==0 and not scenarios.script_errors(client),log[-1200:]
                if case=="record":
                    check_script_witness(out)
                readings = [row.split("Script stopwatch ns ")[-1].strip().split()[0]
                            for row in log.splitlines() if "Script stopwatch ns " in row]
                assert readings and set(readings) == {"1000000000"}, readings
                assert "Mod sync verified -731 sample " in log and "Mod sync failed" not in log, [
                    row for row in log.splitlines() if "Mod sync" in row
                ][:8]
                assert "Same tick stopwatch verified" in log
                assert "Simulation UI timer verified" in log
                assert all(f"Deep route verified {tick}" in log for tick in (350, 475)), log[-1200:]
                assert "Release chain verified" in log, log[-1200:]
                assert "Expected cleanup order 62" in log and "Wrong cleanup order" not in log, log[-1200:]
                for tick in (350,367,415,475):
                    assert f"Cycle lifetime verified {tick}" in log and "Unexpected cycle" not in log, log[-1200:]
                    assert f"One finalization verified {tick}" in log and "Wrong finalization count" not in log,log[-1200:]
                assert "First object lifetime verified" in log and "Spurious release" not in log, log[-1200:]
                assert "Surviving descriptor verified" in log, log[-1200:]
                assert "Native records restored" in log and "Native records not restored" not in log, log[-1200:]
                assert "Nested parameter maps restored" in log and "Nested parameter maps not restored" not in log, log[-1200:]
                assert "Actor rig restored" in log and "Actor rig not restored" not in log, log[-1200:]
                assert "Scene handles restored" in log and "Scene handles not restored" not in log, log[-1200:]
                assert "Nested scene restored" in log and "Nested scene removed" in log,log[-1200:]
                for n in (350,470):
                    assert f"Dictionary continuity {n}" in log, log[-1200:]
                    assert f"Widget casts {n}" in log, log[-1200:]
                    assert f"Texture order {n}" in log, log[-1200:]
                    assert f"Texture restored {n}" in log, log[-1200:]
                    assert f"Font restored {n}" in log, log[-1200:]
                if case=="rollback":
                    assert "Verified rollback" in log and "matching observations" in log, log[-1200:]
                if case=="resume":
                    for where in (out/"record"/"console.log", out/"resume"/"console.log"):
                        assert "Torch position verified 350" in where.read_text(errors="replace"), where
                    assert "Torch position verified 188" in (out/"record"/"console.log").read_text(errors="replace")
                    assert "Restored tick 300." in log and "matching observations" in log,log[-1200:]
            else:
                expected="gameplay data changed" if case=="wrong-content" else "mod order or versions differ"
                assert code!=0 and expected in log,log[-1200:]
            print(case,"passed")
        finally:
            client.stop()


if __name__=="__main__":
    if {name for _,name in socket.if_nameindex()}!={"lo"}:
        raise SystemExit("Start in an isolated network namespace with loopback up")
    out=Path(tempfile.mkdtemp(dir=PROJECT/"target",prefix="dict-mod-"))
    pin_client(out)
    instance.RUN_DIR=str(out)
    print("Test directory",out,flush=True)
    run(out)
