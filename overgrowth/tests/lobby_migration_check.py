"""Compare real JsonCpp and adapter behavior against Online/lobby_migration.cpp."""
from pathlib import Path
import os
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent.parent
ROOT = Path(os.environ.get("OVERDONE_SOURCE", HERE.parents[1] / "overgrowth-online")).resolve()
BUILD = Path(os.environ.get("OVERDONE_BUILD", ROOT / "Build")).resolve()
sys.path.insert(0,str(HERE / "native"))
import lobby_migration


def main(folder):
    source = (ROOT / lobby_migration.SOURCE).read_text()
    adapted = lobby_migration.patch(source)
    upstream = source[source.index("namespace {"):]
    translated = adapted[adapted.index("namespace {"):].replace(
        "duration<double>(steady_clock::now().time_since_epoch()).count()", "tick")
    upstream = upstream[:upstream.index("double Now()")] + "double Now(){return tick;}\n" + upstream[upstream.index("std::string Encode("):]
    def deterministic(code):
        start = code.index("std::string Secret()")
        return code[:start] + "std::string Secret(){return test_secret();}\n" + code[code.index("\n}",start)+2:]
    jsoncpp = next((BUILD / "CMakeFiles/Overgrowth.dir").glob("**/JSON/jsoncpp.cpp.o"))
    archive = folder / "mods.a"
    deps = HERE.parent / "target/release/deps"
    if not next(deps.glob("libserde_json-*.rlib"), None):
        deps = HERE.parent / "target/debug/deps"
    serde = next(deps.glob("libserde_json-*.rlib"))
    subprocess.run(["rustc", "-L",f"dependency={deps}", "--extern",f"serde_json={serde}","--edition=2024","-O","--crate-type=staticlib",HERE / "game/checks/lobby_migration.rs","-o",archive],check=True)
    traces = []
    for name, code, libs in (("native",upstream,[]),("rust",translated,[archive,"-ldl","-lpthread"])):
        (folder / "migration_impl.inc").write_text(deterministic(code))
        exe = folder / name
        subprocess.run(["c++","-std=c++17","-I",ROOT / "Source","-I",folder,HERE/"tests/lobby_migration_check.cpp",
                        jsoncpp,*libs,"-o",exe],check=True)
        traces.append(subprocess.check_output([exe]))
    if traces[0] != traces[1]:
        import difflib
        raise SystemExit("".join(difflib.unified_diff(*[s.decode().splitlines(True) for s in traces])))
    print(f"Native and Rust handoff implementations agree on {len(traces[0].splitlines())} trace rows.")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as directory:
        main(Path(directory))
