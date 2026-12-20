"""Replay controlled handshakes against PendingConnection and the checkout implementation."""
from pathlib import Path
import difflib
import os
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent.parent
ROOT = Path(os.environ.get("OVERDONE_SOURCE", HERE.parents[1] / "overgrowth-online")).resolve()
sys.path.insert(0,str(HERE / "native"))
import online_connection_states


def main(folder):
    source = (ROOT / online_connection_states.SOURCE).read_text()
    adapted = online_connection_states.patch(source)
    actor = (ROOT / "Source/Online/online_connection_states.h").read_text()
    (folder / "actor.inc").write_text(actor[actor.index("struct PendingConnection"):])
    upstream = source[source.index("// ---------------- StateStateSuspended"):]
    translated = adapted[adapted.index("namespace {"):]
    archive = folder / "connection.a"
    subprocess.run(["rustc","--edition=2024","-O","--crate-type=staticlib",HERE / "src/connection.rs","-o",archive],check=True)
    traces = []
    for name, code, libs in (("native",upstream,[]),("rust",translated,["-DADAPTER",archive,"-ldl","-lpthread"])):
        (folder / "client_impl.inc").write_text(code)
        exe = folder / name
        subprocess.run(["c++","-std=c++17","-I",ROOT / "Source","-I",folder,HERE/"tests/connection_check.cpp",
                        *libs,"-o",exe],check=True)
        traces.append(subprocess.check_output([exe]))
    if traces[0] != traces[1]:
        raise SystemExit("".join(difflib.unified_diff(*[s.decode().splitlines(True) for s in traces])))
    print(f"Native and Rust admission agree on {len(traces[0].splitlines())} trace rows.")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as directory:
        main(Path(directory))
