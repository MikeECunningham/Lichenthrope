"""Check optimized Rust against the C++ dispatcher without opening a socket."""
import os
from pathlib import Path
import re
import subprocess
from native.game_trace import fixture_deps, game_interfaces

HERE = Path(__file__).resolve().parent
ROOT = Path(os.environ.get("OVERDONE_SOURCE", HERE.parent.parent / "overgrowth-online")).resolve()
BUILD = Path(os.environ.get("OVERDONE_BUILD", ROOT / "Build")).resolve()
OUT = HERE.parent / "target/network-policy"


def policies():
    """The type indices come from the same tuple as the live C++ handlers."""
    source = ROOT / "Source/Online"
    header = (source / "online.h").read_text()
    table = header.split("typedef OnlineMessageHandlerTemplate<", 1)[1].split(">", 1)[0]
    ids = re.findall(r"\w+", table)
    types = [f"struct {name} {{ static constexpr int id = {i}; }};" for i, name in enumerate(ids)]
    cpp = (source / "online.cpp").read_text()
    host = cpp[cpp.index("bool Online::HostOnlyMessage"):cpp.index("bool Online::IsPlayerCharacter")]
    lanes = cpp[cpp.index("int MessageLane"):cpp.index("void Online::SendMessageObjects")]
    return "\n".join([
        "#include <algorithm>",
        "#include <cstdint>",
        "#include <cstdio>",
        "#include <vector>",
        "using OnlineMessageType = uint16_t;",
        "struct Handler {",
        "    template<class T> OnlineMessageType GetMessageType() { return T::id; }",
        "} message_handler;",
        f"constexpr int count = {len(ids)};",
        "namespace OnlineMessages {", *types, "}",
        host.replace("Online::HostOnlyMessage", "HostOnlyMessage").replace("type) const", "type)"),
        "namespace {", lanes,
    ])


def main():
    OUT.mkdir(exist_ok=True, parents=True)
    # Test the actual C ABI from a C++ caller. A Rust-only comparison can
    # miss differences in which return bits a compiler tests for a bool.
    driver = (HERE / "tests/network_policy.cpp").read_text()
    (OUT / "policy.cpp").write_text(policies() + driver)
    rust_modules = [f'#[path="{HERE}/src/{name}.rs"] mod {name};'
                    for name in ("movement", "host_abi", "playback")]
    (OUT / "policy.rs").write_text(game_interfaces(packets=True) + "\n".join(rust_modules) + "\n")
    subprocess.run([
        os.environ.get("RUSTC", "rustc"), "--edition=2024", "-O", "-Adead-code",
        *fixture_deps("serde_json", "zstd_native", "bytemuck"),
        "--crate-type=staticlib", "policy.rs", "-o", "policy.a",
    ], cwd=OUT, check=True)
    subprocess.run([
        os.environ.get("CXX", "g++"), "-O3", "-std=c++14", "-Wl,--gc-sections", "policy.cpp", "policy.a",
        BUILD / "binn/libbinn.a", BUILD / "zstd/lib/libzstd.a", "-o", "policy",
    ], cwd=OUT, check=True)
    subprocess.run([OUT / "policy"], check=True)


if __name__ == "__main__":
    main()
