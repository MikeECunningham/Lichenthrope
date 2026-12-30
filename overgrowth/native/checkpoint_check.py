"""Validate the Rust storage contract against an unlinked Overdone layout probe."""
import hashlib
import os
from pathlib import Path
import subprocess
import tempfile
from game_trace import HERE, BUILD, ROOT, reference_cxx
from methods import emit_checkpoint


# Overdone later stored shared skins and deformations inside each rig.
# The Rust port keeps them outside the checkpoint layout. Only this header
# needs to come from the layout the port targets, including on newer trees.
RIG_COMMIT = "819cdff5dc77daa028f1efb7fa2c69c43d9e10c1"
RIG_HEADER = "Objects/riggedobject.h"
RIG_SHA256 = "4c50bb1d6612de063a5725b7237f5270d456d68295d9aba1e89d515dc6ed27ae"


def reference_headers(work):
    flags = reference_cxx()
    current = (ROOT / "Source" / RIG_HEADER).read_bytes()
    if hashlib.sha256(current).hexdigest() == RIG_SHA256:
        return flags
    revision = RIG_COMMIT + ":Source/" + RIG_HEADER
    source = subprocess.run(["git", "-C", ROOT, "show", revision], capture_output=True)
    if source.returncode or hashlib.sha256(source.stdout).hexdigest() != RIG_SHA256:
        raise SystemExit(f"This probe needs Overdone history containing {RIG_COMMIT} for {RIG_HEADER}")
    pinned = work / RIG_HEADER
    pinned.parent.mkdir()
    pinned.write_bytes(source.stdout)
    print(f"Using {RIG_HEADER} from Overdone {RIG_COMMIT[:8]} for the Rust rig layout")
    # Search the temporary include directory before the live Overdone tree.
    i = next(i for i, arg in enumerate(flags) if arg.startswith(("-I", "-isystem")))
    flags[i:i] = ["-I", work]
    return flags


def main():
    with tempfile.TemporaryDirectory() as directory:
        work = Path(directory)
        driver = work / "schema.rs"
        driver.write_text(f'#[path="{HERE}/checkpoint_build.rs"] mod schema;\n'
                          'fn main() { schema::emit(true) }\n')
        tool = work / "schema"
        subprocess.run(["rustc", "--edition=2024", driver, "-o", tool], check=True)
        subprocess.run([tool], cwd=HERE, check=True, env=dict(os.environ, OUT_DIR=str(work)))
        probe = work / "layout.o"
        subprocess.run([*reference_headers(work), "-I", work, "-c",
                        HERE / "native/checkpoint_abi.cpp", "-o", probe], cwd=BUILD, check=True)
        source = HERE / "src/chronicle/checkpoint/views.def"
        emit_checkpoint(probe, source, work / "observed.rs")
        members = sum(len(line.split()) - 2 for line in source.read_text().splitlines()
                      if line.strip() and not line.lstrip().startswith("#"))
        print(f"Matched {members} checkpoint members against Overdone.")


if __name__ == "__main__":
    main()
