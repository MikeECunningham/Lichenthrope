"""Compare the client's dispatch against the same AngelScript SDK via C++."""
import os
from pathlib import Path
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
SOURCE = Path(os.getenv("OVERDONE_SOURCE", ROOT.parent / "overgrowth-online")).resolve()
BUILD = Path(os.getenv("OVERDONE_BUILD", ROOT / "target/lich-sdk")).resolve()


def main():
    include = SOURCE / "Projects/angelscript_2_32_0_sdk/angelscript/include"
    vm = next((BUILD / sub / "libangelscript.a"
               for sub in ("angelscript", "angelscript_2_32_0_sdk")
               if (BUILD / sub / "libangelscript.a").is_file()), None)
    if vm is None:
        raise SystemExit("Run python3 overgrowth/sdk.py --reference-scripts or set OVERDONE_BUILD to an SDK build with libangelscript.a")
    with tempfile.TemporaryDirectory() as directory:
        lib = Path(directory) / "liboperations.a"
        binary = Path(directory) / "check"
        subprocess.run(["rustc", "--edition=2024", "-O", "--crate-type=staticlib",
                        HERE / "script.rs", "-o", lib], check=True)
        subprocess.run([os.environ.get("CXX", "c++"), "-O2", "-std=c++17", "-isystem", include,
                        HERE / "script.cpp", lib, vm, "-lm", "-ldl", "-pthread", "-o", binary], check=True)
        subprocess.run([binary], check=True)


if __name__ == "__main__":
    main()
