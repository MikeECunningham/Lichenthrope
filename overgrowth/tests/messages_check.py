"""Compare the C++ and Rust message tables without starting the engine.

The fixture includes the original message classes. Only the Online receiver
and the reference counter are replaced with observations. No network access.
"""
import os
from pathlib import Path
import shlex
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent.parent
ROOT = Path(os.environ.get("OVERDONE_SOURCE", HERE.parents[1] / "overgrowth-online")).resolve()
BUILD = ROOT / "Build"
CMAKE = BUILD / "CMakeFiles/Overgrowth.dir"
sys.path.insert(0, str(HERE / "native"))
from game_trace import fixture_deps, game_interfaces, packet_wrappers
from hashlib import sha256
import message_units
import message_abi


def run(folder):
    for unit, digest in message_units.UNITS["messages"].items():
        source = ROOT / f"Source/{unit}.cpp"
        if sha256(source.read_bytes()).hexdigest() != digest:
            raise ValueError(f"Review the reference message implementation in {source}")
    flags = []
    for line in (CMAKE / "flags.make").read_text().splitlines():
        name, _, values = line.partition(" = ")
        if name in {"CXX_FLAGS", "CXX_DEFINES", "CXX_INCLUDES"}:
            flags.extend(shlex.split(values))
    compiler = shlex.split((CMAKE / "link.txt").read_text())[0]
    archive = folder / "messages.a"
    wrapper = folder / "wrapper.rs"
    wrapper.write_text(
        game_interfaces(packets=True)
        + f'include!("{HERE}/tests/support/audio_host.rs");\n'
        + f'#[path="{HERE}/src/movement.rs"] mod movement;\n'
        + f'#[path="{HERE}/src/playback.rs"] mod playback;\n'
    )
    subprocess.run(["rustc", "--edition=2024", "-O", "--crate-type=staticlib",
                    *fixture_deps("serde_json", "zstd_native", "bytemuck"),
                    "-Adead_code", wrapper, "-o", archive], check=True)
    (folder / "Online").mkdir()
    (folder / "Online/online.h").write_text("// Trace receiver declared by fixture\n")
    (folder / "Main").mkdir()
    (folder / "Main/engine.h").write_text("class Timer;\n")
    native = "".join(f'#include <{unit}.cpp>\n' for unit in message_units.UNITS["messages"])
    utility = (ROOT / message_abi.SOURCE).read_text()
    runs = []
    for mode in ["native", "rust"]:
        (folder / "message_impl.inc").write_text(
            utility + native if mode == "native" else message_abi.patch(utility))
        exe = folder / mode
        command = [compiler, "-I", folder, *flags, "-iquote", ROOT / "Source/Utility",
                   "-Wno-sign-compare", "-O1", "-g0", "-ffunction-sections", "-fdata-sections",
                   "-Wl,--gc-sections", "-Wl,--no-export-dynamic", "-UNDEBUG",
                   HERE / "tests/messages_check.cpp"]
        if mode == "rust":
            command.extend([*packet_wrappers(), archive])
        command.extend([BUILD / "binn/libbinn.a", "-ldl", "-lpthread", "-o", exe])
        subprocess.run(command, cwd=BUILD, check=True)
        runs.append(subprocess.check_output([exe], cwd=folder))
    if runs[0] != runs[1]:
        raise SystemExit("Native/Rust messages differ in wire content or dispatch")
    print(f"Message constructors, codecs and dispatch match ({len(runs[0])} bytes).")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp:
        run(Path(tmp))
