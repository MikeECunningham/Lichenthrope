"""Compare the Rust JSON model and session registry against Online/session_mods.cpp."""
from pathlib import Path
import os
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent.parent
ROOT = Path(os.environ.get("OVERDONE_SOURCE", HERE.parents[1] / "overgrowth-online")).resolve()
BUILD = Path(os.environ.get("OVERDONE_BUILD", ROOT / "Build")).resolve()


def main(folder):
    source = (ROOT / "Source/Online/session_mods.cpp").read_text()
    upstream = source[source.index("#include <map>"):source.index("// Version 1 predated")]
    upstream += source[source.index("void KeepLobbyEdits("):]
    jsoncpp = next((BUILD / "CMakeFiles/Overgrowth.dir").glob("**/JSON/jsoncpp.cpp.o"))
    (folder / "session_impl.inc").write_text(upstream)
    native = folder / "native"
    rust = folder / "rust"
    subprocess.run([os.getenv("CXX", "c++"), "-std=c++17", "-I", ROOT / "Source", "-I", folder,
                    HERE / "tests/session_mods_check.cpp", jsoncpp, "-o", native], check=True)
    subprocess.run(["rustc", "--edition=2024", "-O", "--cfg", "session_mods_check",
                    HERE / "game/checks/json.rs", "-lstdc++", "-o", rust], check=True)
    traces = [subprocess.check_output([exe],timeout=30) for exe in (native,rust)]
    if traces[0] != traces[1]:
        import difflib
        raise SystemExit("".join(difflib.unified_diff(*[s.decode().splitlines(True) for s in traces])))
    print(f"Native and Rust session providers agree on {len(traces[0].splitlines())} trace rows.")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as directory:
        main(Path(directory))
