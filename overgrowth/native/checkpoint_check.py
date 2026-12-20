"""Validate the Rust storage contract against an unlinked Overdone layout probe."""
import os
from pathlib import Path
import subprocess
import tempfile
from game_trace import HERE, BUILD, reference_cxx
from methods import emit_checkpoint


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
        subprocess.run([*reference_cxx(), "-I", work, "-c",
                        HERE / "native/checkpoint_abi.cpp", "-o", probe], cwd=BUILD, check=True)
        source = HERE / "src/chronicle/checkpoint/views.def"
        emit_checkpoint(probe, source, work / "observed.rs")
        members = sum(len(line.split()) - 2 for line in source.read_text().splitlines()
                      if line.strip() and not line.lstrip().startswith("#"))
        print(f"Matched {members} checkpoint members against Overdone.")


if __name__ == "__main__":
    main()
