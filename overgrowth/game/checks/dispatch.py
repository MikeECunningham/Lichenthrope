"""Compare virtual dispatch, including multiple inheritance, with the SDK compiler."""
import json
import os
from pathlib import Path
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent


def main():
    with tempfile.TemporaryDirectory() as directory:
        root = Path(directory)
        # The production mutex code uses libc's platform declarations. Build
        # the isolated fixture with those declarations instead of mocking them.
        (root / "Cargo.toml").write_text(f"""[package]
name = "operations"
version = "0.0.0"
edition = "2024"
[lib]
path = {json.dumps(str(HERE / "dispatch.rs"))}
crate-type = ["staticlib"]
[dependencies]
libc = "0.2"
lichenthrope-storage = {{ path = {json.dumps(str(HERE.parents[1] / "storage"))} }}
[workspace]
""", encoding="utf-8")
        subprocess.run(["cargo", "rustc", "--offline", "--release", "--target-dir", root,
                        "--", "--cfg", "lich_dispatch_fixture",
                        "--check-cfg", "cfg(lich_dispatch_fixture)",
                        "--check-cfg", "cfg(lich_value_fixture)"], cwd=root, check=True)
        library = root / "release/liboperations.a"
        binary = root / "check"
        subprocess.run([os.environ.get("CXX", "c++"), "-O2", "-std=c++14", HERE / "dispatch.cpp",
                        library, "-lm", "-ldl", "-pthread", "-o", binary], check=True)
        subprocess.run([binary], check=True)


if __name__ == "__main__":
    main()
