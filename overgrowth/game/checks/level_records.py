"""Compare nested level descriptors, mod strings and navigation paths to Overdone."""
import os
from pathlib import Path
import subprocess
import tempfile

from geometry import HERE, ROOT, SOURCE


def original(work):
    header = (SOURCE / "Internal/modloading.h").read_text()
    unit = (SOURCE / "Internal/modloading.cpp").read_text()
    begin = unit.index("ModInstance::Parameter::Parameter()")
    end = unit.index("}", begin) + 1
    records = (header[header.index("    struct Attribute {"):header.index("    struct ModDependency {")]
               + header[header.index("    struct Parameter {"):header.index("    struct Pose {")])
    (work / "catalog.inc").write_text(
        "struct ModInstance {\n" + records + "};\n" + unit[begin:end])
    subprocess.run([os.environ.get("CXX", "c++"), "-std=c++17", "-O2", "-fPIC", "-shared",
                    "-Wl,-z,defs", "-I", SOURCE, "-I", work, HERE / "level_records.cpp",
                    "-o", work / "levels.so"], check=True)


def main():
    with tempfile.TemporaryDirectory() as folder:
        work = Path(folder)
        original(work)
        run = subprocess.run(["cargo", "test", "--release", "--locked", "--offline",
                              "-p", "lichenthrope-game", "--lib", "--", "--exact", "--nocapture",
                              "internal::modloading::catalog::tests::levels_and_paths"], cwd=ROOT,
                             env={**os.environ, "LICH_LEVEL_RECORDS": str(work / "levels.so")},
                             capture_output=True, text=True)
        if run.returncode or "1 passed" not in run.stdout:
            raise RuntimeError(run.stderr[-2600:] + run.stdout[-1600:])
        print(next(line for line in run.stdout.splitlines() if line.startswith("Compared ")))


if __name__ == "__main__":
    main()
