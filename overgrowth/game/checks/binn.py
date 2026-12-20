"""Exercise the Rust packet format against the original codec."""
import os
from pathlib import Path
import subprocess
import tempfile

from geometry import HERE, SOURCE

if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as folder:
        work = Path(folder)
        original = SOURCE.parent / "Libraries/binn-3.0/src/binn.c"
        obj = work / "binn.o"
        subprocess.run([os.getenv("CC", "cc"), "-O3", "-DNDEBUG", "-w", "-c", original, "-o", obj], check=True)
        subprocess.run(["rustc", "--edition=2024", "-O", HERE / "binn.rs", "-C",
                        f"link-arg={obj}", "-o", work / "test"], check=True)
        subprocess.run([work / "test"], check=True, timeout=60)
