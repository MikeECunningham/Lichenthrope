"""Compare SDL aliases and round trips without opening a window."""
from pathlib import Path
import os
import shlex
import subprocess
from check_crates import workspace_crate
import keymap

HERE = Path(__file__).resolve().parents[1]
ROOT = Path(os.environ.get("OVERDONE_SOURCE", HERE.parents[1] / "overgrowth-online")).resolve()
OUT = HERE.parent / "target/keymap-check"
OUT.mkdir(exist_ok=True, parents=True)
cpp = shlex.split(os.environ.get("CXX", "c++"))
sdl = shlex.split(subprocess.check_output(["pkg-config","--cflags","--libs","sdl2"],text=True))
source = (ROOT/keymap.SOURCE).read_text()
strings = (ROOT/"Source/Utility/strings.cpp").read_text()
(OUT/"original.cpp").write_text("""
#include <UserInput/keyTranslator.h>
#include <iostream>
#include <cstring>
#define LOGW if(false) std::cerr
using std::string;
""" + strings[strings.index("void UTF8InPlaceLower"):strings.index("int UTF8ToUpper(")] +
    strings[strings.index("string UTF8ToLower("):strings.index("int UTF8ToLower(")] +
    source[source.index("#include <map>"):])
(OUT/"adapter.cpp").write_text(keymap.patch(source))
subprocess.run(["rustc", *workspace_crate("lichenthrope-platform"), "--edition=2024","-O","--crate-type=staticlib",HERE/"src/keymap.rs",
                "-o",OUT/"keymap.a"],check=True)
def run(port):
    exe = OUT/("rust" if port else "native")
    obj = [OUT/"adapter.cpp",OUT/"keymap.a","-lpthread","-ldl","-ludev"] if port else [OUT/"original.cpp"]
    subprocess.run([*cpp, "-std=c++17", "-I", ROOT/"Source", "-O2", HERE/"tests/keymap_trace.cpp",
                    *obj, *sdl, "-o", exe], check=True)
    return subprocess.check_output([exe],timeout=10).splitlines()


native, rust = run(False), run(True)
assert len(native)==len(rust)>0,(len(native),len(rust))
# SDL returns an empty name for some international USB codes. Empty
# bindings all resolve to one code in the original. Verify the real name
# and the round trip for those codes independently.
translated_names = {100: "nonusbackslash", 135: "intlro", 136: "kana", 137: "yen",
                    138: "convert", 139: "nonconvert"}
translated_names.update({i: f"international{i - 134}" for i in range(140, 144)})
translated_names.update({i: f"lang{i - 143}" for i in range(144, 153)})
named = 0
for a, b in zip(native, rust):
    code = a.split()[0]
    if code.isdigit() and a.startswith(code + b"  "):
        expected = translated_names[int(code)].encode()
        assert b.split()[:3] == [code, expected, code], (a, b)
        named += 1
    else:
        assert a == b, (a, b)
print(f"{len(rust) - named} named bindings match, {named} previously unnamed bindings round trip")
