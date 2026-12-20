"""Compare Rust flat maps with the actual engine container and key types."""
import os
from pathlib import Path
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
SOURCE = Path(os.getenv("OVERDONE_SOURCE", ROOT.parent / "overgrowth-online")).resolve()


def main():
    include = SOURCE / "Source"
    with tempfile.TemporaryDirectory() as directory:
        # Keep the game's key types and std::hash specializations. Other
        # headers pull in the entire renderer and are unnecessary here.
        root = Path(directory)
        detail = (include / "Graphics/detailobjectsurface.h").read_text()
        rig = (include / "Asset/Asset/skeletonasset.h").read_text()
        (root / "patch.h").write_text(
            detail[detail.index("struct DetailInstance {"):detail.index("const unsigned batch_size")]
            + rig[rig.index("struct SimpleIKBone {"):rig.index("enum RiggingStage")])
        lib = Path(directory) / "liboperations.a"
        binary = Path(directory) / "check"
        subprocess.run(["rustc", "--edition=2024", "-O", "--crate-type=staticlib",
                        HERE / "flat.rs", "-o", lib], check=True)
        subprocess.run([os.environ.get("CXX", "c++"), "-O2", "-std=c++17", "-isystem", include, "-I", root,
                        HERE / "flat.cpp", lib, "-lm", "-ldl", "-pthread", "-o", binary], check=True)
        subprocess.run([binary], check=True)


if __name__ == "__main__":
    main()
