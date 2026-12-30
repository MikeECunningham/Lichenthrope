"""Compare the shipping Rust loader with the upstream template."""
import os
from pathlib import Path
import subprocess
import tempfile

from fixture import staticlib

HERE = Path(__file__).resolve().parent
SOURCE = Path(os.getenv("OVERDONE_SOURCE", HERE.parents[3] / "overgrowth-online")) / "Source"


def main():
    with tempfile.TemporaryDirectory() as directory:
        library = staticlib(directory, "loader")
        binary = Path(directory) / "check"
        subprocess.run([os.environ.get("CXX", "c++"), "-std=c++14", "-O2", "-I", SOURCE,
                        "-I", SOURCE / "Asset", "-Wno-invalid-offsetof", "-fno-access-control",
                        HERE.parent / "abi/asset_assetloaderbase.cpp",
                        SOURCE / "Asset/assetloaderbase.cpp", HERE / "loader.cpp",
                        library, "-lm", "-ldl", "-pthread", "-o", binary], check=True)
        subprocess.run([binary], check=True)


if __name__ == "__main__":
    main()
