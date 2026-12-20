"""Check the AngelScript virtual registrations against the original headers."""
import os
from pathlib import Path
import re
import shlex
import subprocess
import sys
import tempfile

from geometry import HERE, SOURCE

sys.path.insert(0, str(HERE.parents[1]))
from port_inventory import inspect_methods, require

BUILD = Path(os.environ.get("OVERDONE_BUILD", SOURCE.parent / "Build"))
GAME = HERE.parent / "src"


def check(work):
    # This reference object is inspected without linking or executing it.
    source = (SOURCE / "GUI/IMUI/imui_script.cpp").read_text()
    registrations = re.findall(
        r'RegisterObjectMethod\(className\.c_str\(\), "([^"]+)", asMETHOD\(T, (\w+)\)', source)
    widgets = (GAME / "gui/imui/imui_script/elements.rs").read_text()
    methods = re.findall(r'c"([^"]+)",\s*Target::(Direct|Slot)\((\d*)', widgets)
    require(len(registrations) == len(methods) == 85, "Widget method count changed")
    expected = {}
    declarations = ["#include <GUI/IMUI/im_element.h>", "#include <Objects/object.h>",
                    "#include <Scripting/angelscript/asdebugger.h>"]

    def member(owner, name, slot):
        symbol = f"lich_vmethod_{owner}_{name}"
        declarations.append(f'extern "C" constexpr auto {symbol} = &{owner}::{name};')
        expected[symbol] = (int(slot), 0)

    for (original, name), (current, convention, slot) in zip(registrations, methods):
        require(current == original, f"Expected {original}, found {current}")
        if convention == "Slot":
            member("IMElement", name, slot)

    script = (GAME / "scripting/angelscript/callable.rs").read_text()
    for owner, name, key in [("Object", "SetTranslation", "OBJECT_TRANSLATION"),
                             ("Object", "SetRotation", "OBJECT_ROTATION"),
                             ("ASDebugger", "LineCallback", "DEBUG_LINE")]:
        member(owner, name, re.search(rf"\b{key}: usize = (\d+);", script)[1])

    cmake = BUILD / "CMakeFiles/Overgrowth.dir"
    compiler = shlex.split((cmake / "link.txt").read_text())[0]
    options = []
    for line in (cmake / "flags.make").read_text().splitlines():
        key, _, flags = line.partition(" = ")
        if key in ("CXX_DEFINES", "CXX_INCLUDES", "CXX_FLAGS"):
            options.extend(arg for arg in shlex.split(flags) if arg != "-rdynamic")
    unit = work / "callbacks.cpp"
    unit.write_text("\n".join(declarations) + "\n")
    obj = work / "callbacks.o"
    subprocess.run([os.environ.get("CXX", compiler), *options, "-fno-lto", "-c",
                    unit, "-o", obj], check=True)
    observed = inspect_methods([obj], names=expected)
    for name, record in expected.items():
        require(record == observed[name], f"{name} expected {record}, got {observed[name]}")
    print(f"Compared {len(methods)} widget registrations and {len(expected)} virtual slots")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as directory:
        check(Path(directory))
