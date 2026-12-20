"""Cross the C++/Rust animation boundary in both directions with real asset types."""
import os
from pathlib import Path
import subprocess
import tempfile

from geometry import ROOT, HERE, SOURCE


def original(work):
    source = (SOURCE / "Asset/Asset/animation.h").read_text()
    # Isolate value types so this test never starts the native asset loader.
    keys = source[source.index("struct ShapeKeyBlend {"):source.index("WeapAnimInfo mix(")]
    output = source[source.index("struct AnimOutput {"):source.index("AnimOutput mix(")]
    (work / "values.inc").write_text(keys + output)
    subprocess.run([os.environ.get("CXX", "c++"), "-O2", "-ffp-contract=off", "-fno-fast-math",
                    "-std=c++17", "-fPIC", "-shared", "-ffunction-sections", "-fdata-sections",
                    "-fvisibility=hidden", "-Wl,--gc-sections,-z,defs", "-I", SOURCE, "-I", work,
                    HERE / "animation_output.cpp", SOURCE / "Graphics/bonetransform.cpp",
                    SOURCE / "Math/mat4.cpp", SOURCE / "Math/quaternions.cpp", SOURCE / "Math/vec3math.cpp",
                    "-o", work / "samples.so"], check=True)


def main():
    with tempfile.TemporaryDirectory() as folder:
        work = Path(folder)
        original(work)
        run = subprocess.run(["cargo", "test", "--release", "--locked", "--offline",
                              "-p", "lichenthrope-game", "--lib", "--", "--exact", "--nocapture",
                              "blend::output::tests::reference_samples"], cwd=ROOT,
                             env={**os.environ, "LICH_SAMPLE_REFERENCE": str(work / "samples.so")},
                             capture_output=True, text=True)
        if run.returncode or "1 passed" not in run.stdout:
            raise RuntimeError(run.stderr[-2600:] + run.stdout[-1600:])
        print(next(line for line in run.stdout.splitlines() if line.startswith("Compared ")))


if __name__ == "__main__":
    main()
