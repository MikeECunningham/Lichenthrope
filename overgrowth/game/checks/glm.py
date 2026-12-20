"""Compare Rust and the shipped GLM version, using identical math functions."""
import json
import os
from pathlib import Path
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
SOURCE = Path(os.getenv("OVERDONE_SOURCE", ROOT.parent / "overgrowth-online")).resolve()


def main():
    cxx = os.getenv("CXX", "c++")
    with tempfile.TemporaryDirectory() as d:
        build = Path(d)
        lib = build / "target/release/libglm_test.a"
        code = build / "glm.o"
        test = build / "check"
        # The standalone harness links the production module verbatim.
        cargo = f"""[package]
name = "glm-test"
version = "0.0.0"
edition = "2024"
[lib]
path = {json.dumps(str(HERE / 'glm.rs'))}
crate-type = ["staticlib"]
[dependencies]
libm = {{ version = "=0.2.16", default-features = false, features = ["force-soft-floats"] }}
"""
        (build / "Cargo.toml").write_text(cargo)
        subprocess.run(["cargo", "build", "--offline", "--release", "--target-dir", build / "target"],
                       cwd=build, check=True)
        subprocess.run([cxx, "-std=c++14", "-O2", "-ffp-contract=off", "-fno-fast-math",
                        "-isystem", SOURCE / "Libraries/glm-0.9.4.2", "-c", HERE / "glm.cpp",
                        "-o", code], check=True)
        # Reference calls use the matching math implementation in each pass.
        for mode in ("original", "portable"):
            flags = [] if mode == "original" else [
                f"-Wl,--wrap={f}f" for f in ("sin", "cos", "tan", "sincos")]
            subprocess.run([cxx, code, lib, *flags, "-lm", "-ldl", "-pthread", "-o", test], check=True)
            print("Testing", mode, "math", flush=True)
            env = dict(os.environ)
            env.pop("LICH_GLM_PINNED", None)
            if mode == "portable":
                env["LICH_GLM_PINNED"] = "1"
            subprocess.run([test], check=True, env=env)


if __name__ == "__main__":
    main()
