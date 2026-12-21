"""Compare TextureData against Overdone on identical mip and cube maps."""
import hashlib
from pathlib import Path
import subprocess
import sys
import tempfile

from game_trace import HERE, BUILD, reference_cxx

sys.path.insert(0, str(HERE / "game/checks"))
from geometry import SOURCE, game_library


def main():
    cpp = [*reference_cxx(), "-iquote", SOURCE / "Images", "-iquote", SOURCE / "Logging"]
    with tempfile.TemporaryDirectory() as folder:
        work = Path(folder)
        results = []
        for name, inputs in [
                ("control", [SOURCE / "Images/texture_data.cpp", BUILD / "libOvergrowthLogging.a"]),
                ("port", ["-DLICH_TEST_TEXTURE", game_library(work, reference=True)])]:
            binary = work / name
            subprocess.run([*cpp, HERE / "tests/texture_trace.cpp", *inputs,
                            BUILD / "crnlib/libcrnlib.a",
                            "-Wl,--gc-sections", "-ldl", "-lm", "-lpthread", "-o", binary], check=True)
            results.append(subprocess.check_output([binary], cwd=work, timeout=30))
        control, port = results
        if not port or control != port:
            start = next((i for i, (a, b) in enumerate(zip(control, port)) if a != b),
                         min(len(control), len(port)))
            raise SystemExit(f"Texture byte {start} differs (lengths {len(control)} and {len(port)})")
        print(f"Matched {len(port)} bytes for 126 independently copied texture chains, linear and sRGB, {hashlib.sha256(port).hexdigest()}")


if __name__ == "__main__":
    main()
