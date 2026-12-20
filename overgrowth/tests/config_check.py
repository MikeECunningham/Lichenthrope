"""Compare native and Rust Config behavior without initializing a game client.

Pass saved config.txt files as arguments or use the available isolated test
installations. --history also compares the original checkout's distinct test
saves. Input files are read only. All saves go into temporary folders.
"""

import argparse
import hashlib
import os
from pathlib import Path
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent.parent
ROOT = Path(os.environ.get("OVERDONE_SOURCE", HERE.parents[1] / "overgrowth-online")).resolve()
sys.path.insert(0, str(HERE / "native"))
import config


def section(text, start, end):
    left = text.index(start)
    return text[left:text.index(end, left)]


def sources():
    upstream = (ROOT / config.SOURCE).read_text()
    adapted = config.patch(upstream)
    # The file, map, StringVariant and preset methods are unchanged.
    # Omit functions that require an SDL monitor or live engine singleton.
    reference = (
        section(upstream, "// Utility function to trim", "static void AddResolution(")
        + section(upstream, "Config* Config::GetPresets()", "void Config::ReloadDynamicSettings()")
        + upstream[upstream.index("class ConfigValCompare"):]
    )
    translated = (
        section(adapted, "Config::Config()", "static void AddResolution(")
        + adapted[adapted.index("const StringVariant& Config::operator[]"):]
    )
    return reference, translated


def run(folder, files):
    header = (ROOT / "Source/Internal/config.h").read_text()
    (folder / "config_header.inc").write_text(header[header.index("class StringVariant {"):])
    archive = folder / "config.a"
    subprocess.run(["rustc", "--edition=2024", "-O", "--crate-type=staticlib",
                    HERE / "tests/fixtures/config_check.rs", "-o", archive], check=True)
    # Exercise identical order tags (std::sort), skipped rows, invalid UTF-8,
    # and stream data without a final newline alongside actual saved inputs.
    edge = folder / "edge.cfg"
    edge.write_bytes(
        b"// comment: ignored\r\nfoo: changed\n : empty key\nduplicate: first\r\n"
        b"\tduplicate\r: second // trailing\r\nempty:\n\x0bkey\x0b: \xff\xc3 \t\n"
        b"path: C:\\folder:extra\nurl: http://localhost\nno colon\n"
        b"embedded: zero\0byte\nlast:tail"
    )
    blank = folder / "empty.cfg"
    blank.write_bytes(b"")
    # The scenario suite can update its own settings during the comparison.
    # Freeze each input once so both readers always get the same bytes.
    snapshots = []
    for index, path in enumerate(files):
        saved = folder / f"input-{index}.cfg"
        saved.write_bytes(path.read_bytes())
        snapshots.append(saved)
    files = [edge, blank, *snapshots]
    traces = []
    outputs = []
    for tag, source in zip(("native", "rust"), sources()):
        (folder / "config_impl.inc").write_text(source)
        exe = folder / tag
        directory = folder / (tag + "-files")
        directory.mkdir()
        command = ["c++", "-std=c++17", "-O2", "-I", folder, HERE / "tests/config_check.cpp"]
        if tag == "rust":
            command.extend([archive, "-ldl", "-lpthread"])
        subprocess.run([*command, "-o", exe], check=True)
        traces.append(subprocess.check_output([exe, *files], cwd=directory))
        outputs.append({p.name: p.read_bytes() for p in directory.iterdir()})
    if traces[0] != traces[1]:
        raise SystemExit("Loaded values, ordering or preset transitions differ")
    if outputs[0] != outputs[1]:
        different = [key for key, data in outputs[0].items() if outputs[1].get(key) != data]
        raise SystemExit(f"Config output differs in {different}")
    print(f"Native and Rust configs agree on {len(files)} inputs and "
          f"{len(outputs[0])} byte-identical saves, including all preset transitions.")


def historical_configs():
    by_hash = {}
    for path in sorted((ROOT / "test/results").glob("**/writedir/Data/config.txt")):
        if path.is_file() and not path.is_symlink():
            by_hash.setdefault(hashlib.sha256(path.read_bytes()).digest(), path)
    return list(by_hash.values())


if __name__ == "__main__":
    args = argparse.ArgumentParser(description=__doc__)
    args.add_argument("--history", action="store_true")
    args.add_argument("paths", nargs="*", type=Path)
    options = args.parse_args()
    files = [path.resolve() for path in options.paths]
    if not files:
        files = sorted((HERE.parent / "target/loopback").glob("*/writedir/Data/config.txt"))
    if options.history:
        files.extend(historical_configs())
    # Bound memory for the two binary traces, and avoid long argument lists.
    for start in range(0, max(1, len(files)), 96):
        with tempfile.TemporaryDirectory() as temp:
            run(Path(temp), files[start:start + 96])
