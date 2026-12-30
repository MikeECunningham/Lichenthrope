"""Exercise script-created world overlays and their lifetimes on the real renderer.

Run in an isolated network namespace with loopback up. Pass --original for
the original Overdone client. Invalid handles are only tested on the Rust port.
"""
import argparse
import os
from pathlib import Path
import shutil
import socket
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[2]
FORK = Path(os.environ.get("OVERDONE_SOURCE", ROOT.parent / "overgrowth-online")).resolve()
sys.path.insert(0, str(FORK / "Tools"))
from ogmp import instance, scenarios
from ogmp.mode_settings_suite import _code, _probe


SHAPES = (
    "DebugDrawLine(a,b,c,L)",
    "DebugDrawLine(a,b,c,d,L)",
    "DebugDrawLine(a,b,v,w,L)",
    "DebugDrawLines(points,v,L)",
    "DebugDrawWireBox(a,d,c,L)",
    "DebugDrawWireSphere(a,0.4,c,L)",
    "DebugDrawWireScaledSphere(a,0.4,d,c,L)",
    "DebugDrawWireScaledSphere(a,0.4,d,v,L)",
    "DebugDrawWireCylinder(a,0.4,0.8,c,L)",
    "DebugDrawCircle(m,w,L)",
    "DebugDrawPoint(a,v,L)",
    "DebugDrawRibbon(a,b,v,w,0.12,0.07,L)",
    "DebugDrawRibbon(L)",
    "DebugDrawColorRibbon(L)",
    "DebugDrawWireMesh(\"Data/Models/box.obj\",m,w,L)",
    "DebugDrawText(a,\"overlay probe\",0.4,false,L)",
    "DebugDrawBillboard(\"Data/Textures/ui/eye_widget.tga\",b,0.35,w,L)",
)


def spawn(game, lifetime):
    common = """
        vec3 a = ReadCharacter(0).position + vec3(0,0.4,0);
        vec3 b = a + vec3(0.4,0.6,0);
        vec3 c(0.9,0.5,0.2), d(0.5,0.7,0.3);
        vec4 v(c,1), w(d,1);
        mat4 m;
        m.SetTranslationPart(a);
        array<vec3> points = {a,b,b,b+c};
        string report = "shape_handles";
    """
    commands = ["int L = " + lifetime + ";", common]
    for i, expr in enumerate(SHAPES):
        commands.append(f'int h{i}={expr}; report += " " + h{i};')
        if i in (12, 13):
            for j in range(3):
                commands.append(f"AddDebugDrawRibbonPoint(h{i},a+c*{j}.0,v,0.15);")
    commands.append("level.SendMessage(report);")
    game.bridge.call("level_messages", prefix="shape_handles")
    _code(game, "\n".join(commands), "level")
    rows = game.bridge.call("level_messages", prefix="shape_handles")["messages"]
    assert rows, lifetime
    handles = list(map(int, rows[-1].split()[1:]))
    # The three one-shot line overloads append to a shared vertex buffer.
    first = 0 if lifetime == "_persistent" else 3
    assert len(handles) == len(SHAPES) and handles[:first] == [-1] * first, handles
    assert len(set(handles[first:])) == len(SHAPES) - first and min(handles[first:]) >= 0, handles
    return handles



def script_values(game):
    """Results must survive the real AngelScript and host calling conventions."""
    game.bridge.call("level_messages", prefix="level_probe")
    _code(game, """
        string name="tutorial_opac", flag="toggle_gui", other="draw_settings";
        string number="controller_id";
        int ok = 0;
        if(level.HasVar(name) && level.HasVar(flag) && level.HasVar(other) && level.HasVar(number)){
            float a=level.GetFloatVar(name);
            bool b=level.GetBoolVar(flag);
            bool c=level.GetBoolVar(other);
            int d=level.GetIntVar(number);
            level.SetFloatVar(name,-12.75f);
            level.SetIntVar(number,-54321);
            level.SetBoolVar(other,true);
            level.SetBoolVar(flag,false);
            if(level.GetFloatVar(name)==-12.75f && level.GetIntVar(number)==-54321) ok |= 1;
            if(level.GetBoolVar(other) && !level.GetBoolVar(flag)) ok |= 2;
            level.SetBoolVar(flag,true);
            if(level.GetBoolVar(flag)) ok |= 4;
            level.SetFloatVar(number,100.0f);
            level.SetIntVar(name,0);
            if(level.GetFloatVar(name)==-12.75f && level.GetIntVar(number)==-54321) ok |= 8;
            level.SetFloatVar(name,a);
            level.SetBoolVar(flag,b);
            level.SetBoolVar(other,c);
            level.SetIntVar(number,d);
        }
        level.SetIntVar("__no_such_variable",123);
        level.SetArrayIntVar(name,-1,0);
        if(level.GetIntVar("__no_such_variable")==0 && level.GetArrayIntVar(name,999999)==0) ok |= 16;
        ScriptParams@ sp=level.GetScriptParams();
        if(sp.SetInt("probe_integer",271)==271 && sp.GetInt("probe_integer")==271) ok |= 32;
        if(sp.SetFloat("probe_float",13.25f)==13.25f && sp.GetFloat("probe_float")==13.25f) ok |= 64;
        MovementObject@ mo=ReadCharacter(0);
        int hint = mo.GetIntVar("death_hint");
        mo.SetIntVar("death_hint",1);
        if(mo.GetIntVar("death_hint")==1) ok |= 128;
        mo.SetIntVar("death_hint",hint);
        int item = mo.GetArrayIntVar("weapon_slots",0);
        mo.SetArrayIntVar("weapon_slots",0,-111);
        if(mo.GetArrayIntVar("weapon_slots",0)==-111) ok |= 256;
        mo.SetArrayIntVar("weapon_slots",0,item);
        bool ground = mo.GetBoolVar("on_ground");
        mo.SetBoolVar("on_ground",true);
        mo.SetIntVar("on_ground",0);
        if(mo.GetBoolVar("on_ground") && mo.GetIntVar("on_ground")==1) ok |= 512;
        mo.SetBoolVar("on_ground",ground);
        if(mo.GetArrayIntVar("weapon_slots",-20)==0 &&
           mo.GetArrayIntVar("weapon_slots",999)==0 &&
           mo.GetFloatVar("does_not_exist")==0) ok |= 1024;
        NavPath empty;
        if(empty.NumPoints()==0 && empty.GetFlag(-1)==0 && empty.GetPoint(17).x==0) ok |= 2048;
        JSONValue values(JSONarrayValue);
        values.append(JSONValue(3));
        values.append(JSONValue(4));
        if(!values.empty() && values.size()==2 && values.isValidIndex(1) && values[0].asInt()==3) ok |= 4096;
        values.resize(5);
        values.resize(uint64(1)<<32);
        if(values.size()==5 && !values.isValidIndex(uint64(1)<<32) && values.isArray()) ok |= 8192;
        values.clear();
        if(values.empty() && values.size()==0) ok |= 16384;
        vec3 components(1.5f,2.0f,3.0f);
        components[2]=components[0];
        ivec2 grid(1,2);
        grid[0]=grid[1];
        mat4 matrix;
        matrix[15]=4.0f;
        if(components.z==1.5f && grid[0]==2 && matrix[15]==4.0f) ok |= 32768;
        level.SendMessage("level_probe "+ok);
    """, "level")
    messages = game.bridge.call("level_messages", prefix="level_probe")["messages"]
    assert "level_probe 65535" in messages, messages



def gui_probe(directory):
    # Only the private fixture changes. Use a real DrawGUI callback so all
    # widgets run inside an ImGui frame on the SDL thread.
    mod = Path(directory) / "session-rules"
    shutil.copytree(FORK / "test/mods/session-rules", mod)
    level = mod / "Data/Scripts/level.as"
    level.parent.mkdir(exist_ok=True)
    source = (FORK / "Data/Scripts/level.as").read_text()
    start = "void DrawGUI() {"
    assert source.count(start) == 1
    level.write_text(source.replace(start, """
    bool reported_widget_check = false;
    void DrawGUI() {
        if(!reported_widget_check) {
            ImGui_Begin("Script widgets", 0);
            float number=42.25f;
            vec2 v(0.25f);
            vec3 c(0.5f);
            vec4 q(1.0f);
            ImGui_InputFloat("scalar",number);
            ImGui_InputFloat2("vector2",v,0);
            ImGui_InputFloat3("vector3",c,2);
            ImGui_InputFloat4("vector4",q,12345);
            ImGui_ColorEdit3("colour",c,0);
            ImGui_BeginDisabled(true);
            // Exercise VM calling conventions, aliases and both kinds of
            // counted string input. The packed combo has no extra NUL.
            int choice = 0;
            string[] choices = {"first", "second"};
            ImGui_Combo("array",choice,choices);
            ImGui_Combo("packed",choice,"one entry only");
            ImGui_ListBox("list",choice,choices);
            int counter = 12;
            ivec2 range(1,2);
            ImGui_DragInt2("integers",range);
            ImGui_SliderInt("number",counter,1,99);
            ImGui_DragFloatRange2("aliased",number,number);
            ImGui_DragFloat4("floats",q);
            ImGui_SliderFloat3("components",c,0.0f,1.0f);
            ImGui_ColorPicker4("pick",q,0,vec4(1.0f));
            bool checked = true;
            uint bits = 7;
            ImGui_Checkbox("enabled",checked);
            ImGui_CheckboxFlags("mask",bits,3);
            if(ImGui_TreeNodeEx(v,0,"generic node")) ImGui_TreePop();
            ImGui_TextColored(q,"100% literal");
            vec2 a(20,30), b(25,35), end(50,31);
            ImDrawList_AddText(a,0xFFFFFFFF,"script drawing");
            ImDrawList_AddTriangleFilled(a,b,end,0xFFFFFFFF);
            ImDrawList_PathClear();
            ImDrawList_PathLineTo(a);
            ImDrawList_PathLineToMergeDuplicate(a);
            ImDrawList_PathLineTo(b);
            ImDrawList_PathStroke(0xFFFFFFFF,false);
            bool widgets = choice == 0 && counter == 12 && checked && bits == 7 &&
                range.x == 1 && range.y == 2 && q.x == 1.0f && q[3] == 1.0f && c == vec3(0.5f);
            bool columns = ImGui_Columns(2,"check",false);
            bool width = ImGui_SetColumnWidth(0,100)==100;
            bool next = ImGui_NextColumn();
            bool close = ImGui_Columns(1);
            ImGui_EndDisabled();
            ImGui_End();
            if(widgets && columns && width && next && close && number == 42.25f)
                Log(info,"Script widget results verified");
            reported_widget_check = true;
        }
    """))
    return str(mod)


def check(original):
    assert {name for _, name in socket.if_nameindex()} == {"lo"}, "run under unshare -Urn"
    os.environ["OGMP_WORKDIR"] = str(FORK)
    os.environ["OGMP_EXE"] = (instance.EXE if original else
                              os.environ.get("LICH_TEST_CLIENT", str(ROOT / "target/release/lichenthrope-client")))
    instance.RUN_DIR = tempfile.mkdtemp(dir=os.environ.get("LICH_TEST_RUN_DIR", ROOT / "target"), prefix="draw-test-")
    print(instance.RUN_DIR, flush=True)
    game = instance.Instance("draw", index=69, level="Data/Levels/" + scenarios.LEVEL,
                             keys={"jobs": "3"}, width=800, height=500,
                             mods=None if original else [gui_probe(instance.RUN_DIR)])
    try:
        game.start()
        game.bridge.wait(lambda: len(game.bridge.state()) > 0, 60, what="loaded scene")
        if not original:
            script_values(game)
        for iteration in range(3):
            active = spawn(game, "_persistent")
            spawn(game, "_delete_on_draw")
            spawn(game, "_delete_on_update")
            x = [int(_probe(game, f'DebugSetPosition({h},ReadCharacter(0).position)', "level"))
                 for h in (active[0], active[-2], active[-1])]
            assert x == [0, 1, 1], x
            assert game.capture(str(Path(instance.RUN_DIR) / f"shapes{iteration}.png"))
            _code(game, "".join(f"DebugDrawRemove({h});" for h in reversed(active)), "level")
            if not original:
                _code(game, f"AddDebugDrawRibbonPoint({active[12]},vec3(0),vec4(1),0.1);"
                            "int line=DebugDrawLine(vec3(0),vec3(1),vec3(1),_persistent);"
                            "AddDebugDrawRibbonPoint(line,vec3(0),vec4(1),0.1);"
                            "DebugDrawRemove(line);", "level")
        assert game.bridge.state()
        assert not scenarios.script_errors(game)
    finally:
        game.stop()
    log = (Path(game.dir) / "console.log").read_text(errors="replace")
    if not original:
        assert game.process.returncode == 0, log[-1800:]
        assert "Program terminated successfully." in log, log[-1800:]
        assert "Script widget results verified" in log, log[-1000:]
    assert "OpenGL error" not in log and "invalid pointer" not in log
    print("Passed", len(SHAPES), "overlay constructors, 3 lifetime modes over 3 cycles")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--original", action="store_true")
    check(parser.parse_args().original)
